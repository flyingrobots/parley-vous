"""The bridge exports (flyingrobots/parley-vous#311, ADR 0001), seen from wasmtime-py.

A stub host runs the call script ``crates/parley-vous-core/tests/fixtures/bridge/calls.jsonl``
through the module (start, emit, end, abort, close and read among them) and gets, byte for byte,
the results, streams and files the core's native test ``bridge_api.rs`` gets running the same
script on the same host natively. The fixtures are that test's; nothing here computes an expected
value. Skips without PARLEY_VOUS_WASM_MODULE (see test_boundary.py).
"""

from __future__ import annotations

import json
import unittest
from pathlib import Path
from typing import Any, Dict, List

from wasmtime import Module

from memory_host import MemoryHost
from required import module_path
from stub_host import Probe, engine

MODULE_PATH = module_path()

ENGINE = engine()
MODULE = Module.from_file(ENGINE, MODULE_PATH)
ROOT = Path(__file__).resolve().parents[3]
FIXTURES = ROOT / "crates" / "parley-vous-core" / "tests" / "fixtures" / "bridge"


def fixture(name: str) -> str:
    return (FIXTURES / name).read_text(encoding="utf-8")


def payload(value: Any) -> bytes:
    """A call's argument: the exact text, or ``{"hex": ...}`` for bytes that are not UTF-8."""
    if isinstance(value, str):
        return value.encode("utf-8")
    return bytes.fromhex(value["hex"])


def make(core: Probe, call: Dict[str, Any]) -> str:
    """Makes one call of the script; the result is the bytes the module returned, decoded strictly."""
    op = call["op"]
    if op == "identity":
        result = core.bridge_identity()
    elif op == "start":
        result = core.bridge_start(payload(call["declaration"]), payload(call["configuration"]))
    elif op == "uncaught":
        result = core.bridge_uncaught(call["run"], payload(call["request"]))
    elif op == "input":
        result = core.bridge_input(call["run"], payload(call["request"]))
    elif op == "emit":
        result = core.bridge_emit(call["run"], payload(call["request"]))
    elif op == "end":
        result = core.bridge_end(call["run"], call["status"])
    elif op == "abort":
        result = core.bridge_abort(call["run"])
    elif op == "close":
        result = core.bridge_close(call["run"])
    elif op == "read":
        result = core.bridge_read(payload(call["request"]))
    else:
        raise AssertionError(f"no op {op}")
    return result.decode("utf-8")


# The script's arguments are strings and small integers, which json reads exactly. A result is
# never parsed here, only compared as text.
CALLS: List[Dict[str, Any]] = [json.loads(line) for line in fixture("calls.jsonl").splitlines()]


class TheCallScript(unittest.TestCase):
    """The call script through the module gives the core's native bytes."""

    @classmethod
    def setUpClass(cls) -> None:
        cls.host = MemoryHost()
        def render(slot: int, request: bytes) -> bytes:
            if slot != 17:
                raise AssertionError(slot)
            if b'"event":"count.result"' in request:
                if b'"n":9007199254740993123' not in request:
                    raise AssertionError("the callback changed the exact integer")
                return b'{"contract":"human_v1","action":"render","text":"answer hunter2"}'
            return b'{"contract":"human_v1","action":"default_prose"}'

        cls.host.invoke_callback = render
        core = Probe(ENGINE, MODULE, cls.host)
        cls.results = [make(core, call) for call in CALLS]

    def test_each_result_byte_for_byte(self) -> None:
        self.assertEqual(len(self.results), 61)
        self.assertEqual("".join(r + "\n" for r in self.results), fixture("results.jsonl"))

    def test_stdout_and_stderr(self) -> None:
        self.assertEqual(bytes(self.host.streams["stdout"]).decode("utf-8"), fixture("stdout.jsonl"))
        self.assertEqual(bytes(self.host.streams["stderr"]).decode("utf-8"), fixture("stderr.jsonl"))

    def test_every_file_the_host_holds(self) -> None:
        expected = [(o["path"], o["text"]) for o in map(json.loads, fixture("files.jsonl").splitlines())]
        self.assertEqual(self.host.files(), expected)


class NumericCorpus(unittest.TestCase):
    def test_exact_encodings_and_refused_tokens(self) -> None:
        # The corpus stores input, expected output, and refused tokens as strings. Neither
        # the wire value nor its expected rendering passes through Python's numeric types.
        def rows(name: str) -> List[Dict[str, Any]]:
            texts = (ROOT / "conformance" / "numbers" / (name + ".jsonl")).read_text(encoding="utf-8")
            return [json.loads(row) for row in texts.splitlines()]

        cases, ties = rows("cases"), rows("ties")
        self.assertEqual((len(cases), len(ties)), (50, 14))
        request, written, refused = fixture("number-templates.jsonl").splitlines()
        started = fixture("results.jsonl").splitlines()[1]
        for case in cases + ties:
            with self.subTest(case=case["id"]):
                host = MemoryHost()
                core = Probe(ENGINE, MODULE, host)
                self.assertEqual(make(core, CALLS[1]), started)  # run handle 1
                before = bytes(host.streams["stdout"])
                actual = core.bridge_emit(1, request.replace('"<value>"', case["text"]).encode("utf-8"))
                if case["outcome"] == "exact":
                    line = written.replace('"<value>"', case["emit"])
                    expected = '{"outcome":{"code":"write.written"},"line":' + line + '}'
                    self.assertEqual(actual, expected.encode("utf-8"))
                    self.assertEqual(bytes(host.streams["stdout"]), before + (line + "\n").encode("utf-8"))
                else:
                    self.assertEqual(case["outcome"], "unrepresentable")
                    tokens = json.dumps(case["tokens"], separators=(",", ":"))
                    self.assertEqual(actual, refused.replace('"<tokens>"', tokens).encode("utf-8"))
                    self.assertEqual(bytes(host.streams["stdout"]), before)


class Identity(unittest.TestCase):
    def test_is_the_cores_version_and_the_two_digests_of_the_manifest(self) -> None:
        # Oracle: the manifest the generation pipeline wrote, read here.
        manifest = json.loads((ROOT / "generated" / "manifest.json").read_text(encoding="utf-8"))
        identity = Probe(ENGINE, MODULE, MemoryHost()).bridge_identity().decode("utf-8")
        self.assertEqual(
            identity,
            '{"core":"0.0.0","schemaSetDigest":"%s","bridgeSetDigest":"%s"}'
            % (manifest["bundle"]["schemaSetDigest"], manifest["bridge"]["bridgeSetDigest"]),
        )


class OutcomesAndTraps(unittest.TestCase):
    def test_a_handle_the_module_does_not_hold_is_an_outcome(self) -> None:
        core = Probe(ENGINE, MODULE, MemoryHost())
        self.assertEqual(core.bridge_close(0xFFFF_FFFF), b'{"outcome":{"code":"bridge.unknown_handle"}}')

    def test_a_complete_schema_pair_names_the_type_expected_and_the_pair_given(self) -> None:
        # Oracle: ADR 0001 Table 7, schema identity.
        core = Probe(ENGINE, MODULE, MemoryHost())
        configuration = b'{"argv":[],"_schema":{"id":"x.config","version":"1.0.0"}}'
        self.assertEqual(
            core.bridge_start(payload(CALLS[1]["declaration"]), configuration),
            b'{"outcome":{"code":"bridge.unknown_schema","pointers":["/_schema"],"expected":"StartConfiguration","given":{"id":"x.config","version":"1.0.0"}}}',
        )

    def test_a_clock_that_throws_during_start_traps_the_call(self) -> None:
        class BrokenClock(MemoryHost):
            def wall(self) -> int:
                raise RuntimeError("the clock failed")

        core = Probe(ENGINE, MODULE, BrokenClock())
        with self.assertRaises(Exception) as raised:
            core.bridge_start(payload(CALLS[1]["declaration"]), b'{"argv":["count"]}')
        self.assertIn("the clock failed", str(raised.exception))

    def test_a_handle_or_a_status_that_does_not_fit_is_refused_before_it_is_lowered(self) -> None:
        core = Probe(ENGINE, MODULE, MemoryHost())
        with self.assertRaisesRegex(ValueError, "not a u32 run handle"):
            core.bridge_close(-1)
        with self.assertRaisesRegex(ValueError, "not a u8 exit status"):
            core.bridge_end(1, 256)


if __name__ == "__main__":
    unittest.main()
