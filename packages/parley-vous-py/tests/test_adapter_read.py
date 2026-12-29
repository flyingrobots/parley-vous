"""Focused tests for the Parley-vous Python adapter read side (#220).

Covers fail-closed core loading, query/open planning, standalone receipt loading, recorded reads
(ranked query and drill-down open), standalone reader rules (rank, outcomes, fold, decide), exact
JSON transport (arbitrary-precision ints and Decimals), RefusalError handling, reader validator
callback dispatch, and BaseException bridge discard hygiene.
"""

from __future__ import annotations

import io
import os
import sys
import tempfile
import unittest
from decimal import Decimal
from pathlib import Path
from typing import Any, Dict, List, Optional

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from parley_vous import (
    QUERY_SCHEMA,
    READER_OPERATIONS,
    CoreIdentityError,
    RefusalError,
    apply_reader_rule,
    decide_failure_surface,
    decide_implies_change,
    decide_tool_owned,
    decide_view_surface,
    fold_records,
    instantiate_bridge,
    invoke_reader_validator,
    load_reader_bridge,
    load_receipts,
    observe_outcomes,
    open_records,
    plan_open,
    plan_query,
    query_receipts,
    rank_records,
    read,
)
from parley_vous.bridge import Bridge, _TrackedPorts
from parley_vous.ports import Err, Ok
from parley_vous.posix_host import PosixPorts
from parley_vous.write import decode_exact, encode_exact


class StubReadBridge:
    """In-process stub bridge recording exact encoded requests and returning scripted responses."""

    def __init__(self, responses: Optional[Dict[str, bytes]] = None) -> None:
        self.calls: List[str] = []
        self.requests: Dict[str, List[Dict[str, Any]]] = {}
        self._responses = dict(responses or {})

    def _record(self, name: str, raw: bytes) -> bytes:
        self.calls.append(name)
        self.requests.setdefault(name, []).append(decode_exact(raw))
        return self._responses[name]

    def plan_query(self, request: bytes) -> bytes:
        return self._record("plan_query", request)

    def plan_open(self, request: bytes) -> bytes:
        return self._record("plan_open", request)

    def load_receipts(self, request: bytes) -> bytes:
        return self._record("load_receipts", request)

    def read(self, request: bytes) -> bytes:
        return self._record("read", request)

    def rank_standalone(self, request: bytes) -> bytes:
        return self._record("rank_standalone", request)


class ReadAdapterTests(unittest.TestCase):
    def test_load_reader_bridge_fails_closed_when_core_missing(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            ports = PosixPorts(cwd=tmp, env={}, home=tmp)
            with self.assertRaises(CoreIdentityError) as ctx:
                load_reader_bridge(ports, core_dir=Path(tmp))
            self.assertEqual(ctx.exception.code, "bridge.core_digest_mismatch")

    def test_plan_query_accepts_planned_and_refused_and_raises_on_bridge_refusal(self) -> None:
        planned = {"outcome": {"code": "query.planned"}, "query": {"view": "recent"}}
        stub = StubReadBridge({"plan_query": encode_exact(planned)})
        res = plan_query(stub, {"asker": {"tool": "t"}, "view": "recent"})  # type: ignore[arg-type]
        self.assertEqual(res, planned)
        self.assertEqual(stub.requests["plan_query"][0], {"request": {"asker": {"tool": "t"}, "view": "recent"}})

        refused = {
            "outcome": {"code": "query.refused"},
            "refusals": [{"code": "bad", "field": "view", "problem": "p", "remedy": "r", "section": "§8"}],
        }
        stub_refused = StubReadBridge({"plan_query": encode_exact(refused)})
        self.assertEqual(plan_query(stub_refused, {"view": "nope"}), refused)  # type: ignore[arg-type]

        bad = {"outcome": {"code": "bridge.payload_invalid", "pointers": ["/request"]}}
        stub_bad = StubReadBridge({"plan_query": encode_exact(bad)})
        with self.assertRaises(RefusalError) as ctx:
            plan_query(stub_bad, {})  # type: ignore[arg-type]
        self.assertEqual(ctx.exception.code, "bridge.payload_invalid")

    def test_plan_open_accepts_planned_and_refused_and_raises_on_bridge_refusal(self) -> None:
        planned = {
            "outcome": {"code": "open.planned"},
            "query": {"view": "recent"},
            "records": [{"run": "01JRUN", "seq": 1}],
        }
        stub = StubReadBridge({"plan_open": encode_exact(planned)})
        res = plan_open(stub, {"records": [{"run": "01JRUN", "seq": 1}]})  # type: ignore[arg-type]
        self.assertEqual(res, planned)

        refused = {"outcome": {"code": "open.refused"}, "refusals": []}
        stub_refused = StubReadBridge({"plan_open": encode_exact(refused)})
        self.assertEqual(plan_open(stub_refused, {}), refused)  # type: ignore[arg-type]

        bad = {"outcome": {"code": "bridge.payload_unreadable"}}
        stub_bad = StubReadBridge({"plan_open": encode_exact(bad)})
        with self.assertRaises(RefusalError) as ctx:
            plan_open(stub_bad, {})  # type: ignore[arg-type]
        self.assertEqual(ctx.exception.code, "bridge.payload_unreadable")

    def test_load_receipts_sends_options_and_preserves_exact_numbers(self) -> None:
        big = 9007199254740993123
        expected = {
            "outcome": {"code": "read.loaded"},
            "load": {"bundles": [], "big": big, "dec": Decimal("0.10000000000000000001")},
        }
        stub = StubReadBridge({"load_receipts": encode_exact(expected)})
        res = load_receipts(
            stub,  # type: ignore[arg-type]
            file="/tmp/r.jsonl",
            where="repo",
            options={"sidecars": True, "validate": False, "validatorSlot": 1},
        )
        self.assertEqual(res["load"]["big"], big)
        self.assertEqual(res["load"]["dec"], Decimal("0.10000000000000000001"))
        self.assertEqual(
            stub.requests["load_receipts"][0],
            {
                "file": "/tmp/r.jsonl",
                "where": "repo",
                "load": {"sidecars": True, "validate": False, "validatorSlot": 1},
            },
        )

        fail = {"outcome": {"code": "read.load_failed"}}
        stub_fail = StubReadBridge({"load_receipts": encode_exact(fail)})
        with self.assertRaises(RefusalError) as ctx:
            load_receipts(stub_fail)  # type: ignore[arg-type]
        self.assertEqual(ctx.exception.code, "read.load_failed")
        self.assertEqual(ctx.exception.refusals, [])

        auth_fail = {
            "outcome": {"code": "authority.policy_required", "pointers": ["/authority"]},
            "refusals": [
                {
                    "code": "authority.policy_required",
                    "field": "authority",
                    "problem": "no authority policy was selected",
                    "remedy": "select a policy such as local-user@1.0.0",
                    "section": "RFC 0001 C4, U2",
                }
            ],
        }
        stub_auth = StubReadBridge({"load_receipts": encode_exact(auth_fail)})
        with self.assertRaises(RefusalError) as ctx:
            load_receipts(stub_auth)  # type: ignore[arg-type]
        self.assertEqual(ctx.exception.code, "authority.policy_required")
        self.assertEqual(ctx.exception.outcome.get("pointers"), ["/authority"])
        self.assertEqual(len(ctx.exception.refusals), 1)
        self.assertIn("no authority policy was selected", str(ctx.exception))
        self.assertIn("select a policy such as local-user@1.0.0", str(ctx.exception))

    def test_read_query_and_open_inject_defaults_without_overwriting_caller_schema(self) -> None:
        answer = {"outcome": {"code": "read.answered"}, "answer": {"event": "lens", "big": 2**80}}
        stub = StubReadBridge({"read": encode_exact(answer)})

        res = query_receipts(
            stub,  # type: ignore[arg-type]
            {"view": "recent"},
            reader={"name": "py-tool", "version": "1.0.0"},
            load={"sidecars": True},
            complete=True,
        )
        self.assertEqual(res["answer"]["big"], 2**80)
        sent = stub.requests["read"][0]
        self.assertEqual(sent["query"]["event"], "query")
        self.assertEqual(sent["query"]["_schema"], QUERY_SCHEMA)
        self.assertEqual(sent["query"]["view"], "recent")
        self.assertEqual(sent["reader"], {"name": "py-tool", "version": "1.0.0"})
        self.assertEqual(sent["load"], {"sidecars": True})
        self.assertIs(sent["complete"], True)

        custom_schema = {"id": "custom.query", "version": "9.9.9"}
        open_records(stub, {"_schema": custom_schema, "records": [{"run": "01J", "seq": 0}]})  # type: ignore[arg-type]
        self.assertEqual(stub.requests["read"][1]["query"]["_schema"], custom_schema)

        stub_missing_outcome = StubReadBridge({"read": encode_exact({"answer": {}})})
        with self.assertRaises(TypeError):
            read(stub_missing_outcome, {})  # type: ignore[arg-type]

    def test_standalone_reader_rule_helpers_dispatch_all_seven_operations(self) -> None:
        records = [{"run": "01J", "seq": 1, "event": "result", "record": {"n": 2**70}}]
        ok_reply = encode_exact({"outcome": {"code": "read.rule_applied"}, "matches": True})
        stub = StubReadBridge({"rank_standalone": ok_reply})

        rank_records(stub, records, view="recent", outcomes={"01J": "ok"}, held_back=["01H"])  # type: ignore[arg-type]
        observe_outcomes(stub, records, held_back=["01H"])  # type: ignore[arg-type]
        fold_records(stub, records, outcomes={"01J": "ok"}, held_back=["01H"])  # type: ignore[arg-type]
        decide_tool_owned(stub, records)  # type: ignore[arg-type]
        decide_failure_surface(stub, records)  # type: ignore[arg-type]
        decide_view_surface(stub, records, view="recent")  # type: ignore[arg-type]
        decide_implies_change(stub, records, view="recent")  # type: ignore[arg-type]

        sent_ops = [req["operation"] for req in stub.requests["rank_standalone"]]
        self.assertEqual(sent_ops, list(READER_OPERATIONS))
        self.assertEqual(stub.requests["rank_standalone"][-1]["view"], "recent")
        self.assertEqual(stub.requests["rank_standalone"][0]["records"][0]["record"]["n"], 2**70)
        self.assertEqual(stub.requests["rank_standalone"][0]["heldBack"], ["01H"])

        with self.assertRaises(ValueError):
            apply_reader_rule(stub, "not-a-rule", records)  # type: ignore[arg-type]

        bad = StubReadBridge({"rank_standalone": encode_exact({"outcome": {"code": "bridge.payload_invalid"}})})
        with self.assertRaises(RefusalError) as ctx:
            rank_records(bad, records)  # type: ignore[arg-type]
        self.assertEqual(ctx.exception.code, "bridge.payload_invalid")

    def test_fold_records_forwards_optional_view(self) -> None:
        records = [{"run": "01J", "seq": 1, "event": "result", "record": {"n": 1}}]
        ok_reply = encode_exact({"outcome": {"code": "read.rule_applied"}, "matches": True})
        stub = StubReadBridge({"rank_standalone": ok_reply})

        fold_records(stub, records)  # type: ignore[arg-type]
        fold_records(stub, records, view=None)  # type: ignore[arg-type]
        fold_records(stub, records, view="how-it-decided")  # type: ignore[arg-type]
        fold_records(stub, records, view="everything")  # type: ignore[arg-type]
        fold_records(stub, records, view="what-ran")  # type: ignore[arg-type]

        sent = stub.requests["rank_standalone"]
        self.assertEqual([req["operation"] for req in sent], ["fold"] * 5)
        self.assertNotIn("view", sent[0])
        self.assertNotIn("view", sent[1])
        self.assertEqual(sent[2]["view"], "how-it-decided")
        self.assertEqual(sent[3]["view"], "everything")
        self.assertEqual(sent[4]["view"], "what-ran")

    def test_invoke_reader_validator_contracts_and_error_handling(self) -> None:
        self.assertEqual(invoke_reader_validator(2, b"{}"), b"")

        val_req = encode_exact({"contract": "validate_v1", "record": {"n": 2**65}})
        seen: List[int] = []
        val_reply = decode_exact(
            invoke_reader_validator(
                1,
                val_req,
                validate=lambda rec: (seen.append(rec["n"]), {"state": "valid"})[1],
            )
        )
        self.assertEqual(seen, [2**65])
        self.assertEqual(val_reply, {"contract": "validate_v1", "validation": {"state": "valid"}})

        places_req = encode_exact({
            "contract": "integer_places_v1",
            "source": '{"a":[1.0]}',
            "places": [{"steps": [{"member": "a"}, {"index": 0}]}],
        })
        places_reply = decode_exact(
            invoke_reader_validator(
                1,
                places_req,
                integer_places=lambda src, paths: paths,
            )
        )
        self.assertEqual(
            places_reply,
            {
                "contract": "integer_places_v1",
                "places": [{"steps": [{"member": "a"}, {"index": 0}]}],
            },
        )

        def noisy_validator(rec: Dict[str, Any]) -> Dict[str, Any]:
            print("hello stdout")
            print("hello stderr", file=os.sys.stderr)
            raise RuntimeError("validator failed")

        err_reply = decode_exact(
            invoke_reader_validator(
                1,
                val_req,
                validate=noisy_validator,
            )
        )
        self.assertEqual(err_reply["contract"], "validate_v1")
        self.assertEqual(err_reply["problem"], "validator failed")
        self.assertEqual(
            err_reply["captured"],
            [
                {"contract": "stdout_v1", "text": "hello stdout\n"},
                {"contract": "stderr_v1", "text": "hello stderr\n"},
            ],
        )
        self.assertIn("stack", err_reply)

        with self.assertRaises(KeyboardInterrupt):
            invoke_reader_validator(
                1,
                val_req,
                validate=lambda rec: (_ for _ in ()).throw(KeyboardInterrupt("stop")),
            )

    def test_bridge_read_discards_instance_and_releases_handles_on_base_exception(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            real_tmp = os.path.realpath(tmp)
            ports = PosixPorts(cwd=real_tmp, env={}, home=real_tmp)
            tracked = _TrackedPorts(ports)
            opened = tracked.open_dir_to_read(real_tmp)
            self.assertIsInstance(opened, Ok)

            def boom(*args: Any, **kwargs: Any) -> int:
                raise KeyboardInterrupt("host interrupted")

            bridge = object.__new__(Bridge)
            bridge._store = None
            bridge._exports = {"parley-vous:core/bridge#plan-query": boom}
            bridge._discarded = False
            bridge._active = False
            bridge._tracked_ports = tracked
            bridge._mem = type("_M", (), {"put_bytes": lambda self, b: (0, len(b))})()

            with self.assertRaises(KeyboardInterrupt):
                plan_query(bridge, {"view": "recent"})
            self.assertTrue(bridge._discarded)
            self.assertIsNone(bridge._exports)
            self.assertFalse(bridge._active)
            self.assertIsInstance(ports.list_dir_in(opened.value, ""), Err)

    @unittest.skipUnless(os.environ.get("PARLEY_VOUS_WASM_MODULE"), "PARLEY_VOUS_WASM_MODULE not set")
    def test_real_wasm_core_plan_query_and_plan_open(self) -> None:
        wasm_bytes = Path(os.environ["PARLEY_VOUS_WASM_MODULE"]).read_bytes()
        with tempfile.TemporaryDirectory() as tmp:
            ports = PosixPorts(cwd=tmp, env={}, home=tmp, stdout=io.BytesIO(), stderr=io.BytesIO())
            bridge = instantiate_bridge(wasm_bytes, ports)
            q_plan = plan_query(bridge, {"asker": {"tool": "py-test", "cwd": tmp}, "view": "recent"})
            self.assertIn(q_plan["outcome"]["code"], ("query.planned", "query.refused"))
            o_plan = plan_open(bridge, {"asker": {"tool": "py-test", "cwd": tmp}, "records": []})
            self.assertIn(o_plan["outcome"]["code"], ("open.planned", "open.refused"))


if __name__ == "__main__":
    unittest.main()
