"""Build the native consumer against real cores with incompatible generated manifests."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]


class NativeIdentity(unittest.TestCase):
    def test_mixed_build_is_refused_before_startup(self) -> None:
        with tempfile.TemporaryDirectory() as temporary:
            workspace = Path(temporary) / "workspace"
            workspace.mkdir()
            for file in ("Cargo.toml", "Cargo.lock", "rust-toolchain.toml"):
                shutil.copy2(ROOT / file, workspace / file)
            # The root manifest names crates/* and examples/hello/rust. Cargo refuses
            # to load the workspace when a named member is missing from this copy.
            for directory in ("crates", "generated", "schemas", "examples/hello/rust"):
                destination = workspace / directory
                destination.parent.mkdir(parents=True, exist_ok=True)
                shutil.copytree(ROOT / directory, destination)
            example = workspace / "crates/parley-vous/examples/native_tool.rs"
            source = example.read_text(encoding="utf-8")
            constructor = "Adapter::new()"
            self.assertIn(constructor, source)
            example.write_text(source.replace(constructor,
                '(if std::env::var_os("TEST_CALLBACK_IDENTITY").is_some() { '
                'Adapter::with_callbacks(|_, _| Err(())) } else { Adapter::new() })'), encoding="utf-8")
            manifest_path = workspace / "crates/parley-vous-core/schema-data/generated/manifest.json"
            original = manifest_path.read_text(encoding="utf-8")
            target = Path(temporary) / "target"
            build_env = {**os.environ, "CARGO_TARGET_DIR": str(target), "CARGO_INCREMENTAL": "0"}

            def build_and_run(run: Path, callbacks: bool = False) -> subprocess.CompletedProcess[bytes]:
                subprocess.run(["cargo", "build", "--locked", "--example", "native_tool",
                                "-p", "parley-vous"], cwd=workspace, env=build_env, check=True)
                run.mkdir()
                run_env = {**os.environ, "HOME": str(run), "XDG_STATE_HOME": str(run / "state"),
                           "PARLEY_VOUS_HISTORY": "off"}
                if callbacks:
                    run_env["TEST_CALLBACK_IDENTITY"] = "1"
                program = target / "debug/examples/native_tool"
                return subprocess.run([program, "count"], cwd=run, env=run_env, capture_output=True)

            control = build_and_run(Path(temporary) / "control")
            self.assertEqual(control.returncode, 0, control.stderr)
            records = [json.loads(line) for line in control.stdout.splitlines()]
            self.assertEqual(records[1]["value"], 9007199254740993)

            for section, field in (("bundle", "schemaSetDigest"), ("bridge", "bridgeSetDigest")):
                with self.subTest(field=field):
                    manifest = json.loads(original)
                    manifest[section][field] = "0" * 64
                    manifest_path.write_text(json.dumps(manifest), encoding="utf-8")
                    for callbacks in (False, True):
                        run = Path(temporary) / f"{section}-{callbacks}"
                        outcome = build_and_run(run, callbacks)
                        self.assertNotEqual(outcome.returncode, 0)
                        self.assertIn(b"bridge.schema_set_mismatch", outcome.stderr)
                        self.assertEqual(outcome.stdout, b"")
                        self.assertEqual(list(run.iterdir()), [])


if __name__ == "__main__":
    unittest.main()
