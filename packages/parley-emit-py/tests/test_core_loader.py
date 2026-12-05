"""A packaged Wasm core must prove its bytes and schema identity before any other call."""

import hashlib
import json
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from parley_vous.core_loader import CoreIdentityError, load_verified_core


WASM = b"\0asm\x01\0\0\0"
IDENTITY = {"core": "0.1.0", "schemaSetDigest": "1" * 64, "bridgeSetDigest": "2" * 64}
PINS = dict(IDENTITY, coreSha256=hashlib.sha256(WASM).hexdigest())


class Core:
    def __init__(self, record):
        self.record = record

    def identity(self):
        return json.dumps(self.record).encode()


class CoreLoaderTests(unittest.TestCase):
    def test_wrong_bytes_never_reach_the_instance(self):
        with self.assertRaises(CoreIdentityError) as refusal:
            load_verified_core(WASM + b"x", PINS, lambda _: self.fail("instantiated"))
        self.assertEqual(refusal.exception.code, "bridge.core_digest_mismatch")

    def test_refuses_disagreement_before_returning_a_core(self):
        for field in IDENTITY:
            with self.subTest(field=field):
                with self.assertRaises(CoreIdentityError) as refusal:
                    load_verified_core(WASM, PINS, lambda _: Core(dict(IDENTITY, **{field: "wrong"})))
                self.assertEqual(refusal.exception.code, "bridge.schema_set_mismatch")
        good = Core(IDENTITY)
        self.assertIs(load_verified_core(WASM, PINS, lambda _: good), good)


    def test_invalid_bytes_and_repeated_members_cannot_select_an_identity(self):
        valid = json.dumps(IDENTITY).encode()
        for raw in (b"\xff", valid.replace(b"{", b'{"core":"other",'), valid.replace(b"{", b'{"extra":"x",')):
            with self.subTest(raw=raw):
                class Bridge:
                    def identity(self):
                        return raw

                with self.assertRaises(CoreIdentityError) as refusal:
                    load_verified_core(WASM, PINS, lambda _: Bridge())
                self.assertEqual(refusal.exception.code, "bridge.schema_set_mismatch")
