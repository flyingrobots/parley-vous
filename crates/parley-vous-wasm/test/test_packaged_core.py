"""The installed Python loader must reject a changed core before handing bytes to wasmtime."""

import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

from wasmtime import Module

from memory_host import MemoryHost
from required import module_path
from stub_host import Probe, engine


MODULE = module_path()
ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "packages/parley-emit-py"))
from parley_vous.core_loader import CoreIdentityError, load_bundled_core


class LoadedCore(Probe):
    def identity(self):
        return self.bridge_identity()


class PackagedCoreTests(unittest.TestCase):
    def test_loads_the_staged_bytes_and_checks_the_exported_identity_before_use(self):
        with tempfile.TemporaryDirectory() as temp:
            directory = Path(temp)
            subprocess.run(["bun", "scripts/pack-core.ts", MODULE, temp], cwd=ROOT, check=True)
            runtime = engine()

            def host(module):
                return LoadedCore(runtime, Module(runtime, module), MemoryHost())

            pins_file = directory / "identity.json"
            pins = json.loads(pins_file.read_text())
            identity = json.loads(load_bundled_core(directory, host).identity())
            self.assertEqual(identity["bridgeSetDigest"], pins["bridgeSetDigest"])
            self.assertEqual(identity["schemaSetDigest"], pins["schemaSetDigest"])
            for field in ("schemaSetDigest", "bridgeSetDigest"):
                pins_file.write_text(json.dumps(dict(pins, **{field: "a" * 64})))
                with self.assertRaises(CoreIdentityError) as refusal:
                    load_bundled_core(directory, host)
                self.assertEqual(refusal.exception.code, "bridge.schema_set_mismatch")
            pins_file.write_text(json.dumps(pins))
            (directory / "parley-vous.wasm").write_bytes(b"other build")
            with self.assertRaises(CoreIdentityError) as refusal:
                load_bundled_core(directory, lambda _: self.fail("instantiated unverified bytes"))
            self.assertEqual(refusal.exception.code, "bridge.core_digest_mismatch")
