"""Verify receipt byte fidelity through wasmtime-py with the native bridge's fixture."""
import json
import unittest
from typing import Any

from memory_host import MemoryHost
from stub_host import Err, FsError, IfAbsent, Probe
from test_bridge import ENGINE, FIXTURES, MODULE

RUN = "01M8TBWYSD0000000000000000"
DIRECTORY = "/work/.parley-vous/receipts"
PATH = DIRECTORY + "/" + RUN + ".jsonl"
QUERY = (FIXTURES / "boundary-query.json").read_bytes()


class ReceiptBytes(unittest.TestCase):
    def test_read_classifies_the_original_receipt_bytes(self) -> None:
        for malformed in (False, True):
            with self.subTest(malformed=malformed):
                source = bytearray((FIXTURES / "boundary-receipt.jsonl").read_bytes())
                if malformed:
                    source[source.index("é".encode())] = 0xFF
                host = MemoryHost()
                host.create_dir_all(DIRECTORY, "default")
                host.create_new(PATH, bytes(source), "default")
                response = Probe(ENGINE, MODULE, host).bridge_read(QUERY)
                expected = "read-malformed.json" if malformed else "read-valid.json"
                self.assertEqual(response, (FIXTURES / expected).read_bytes())
                answer = json.loads(response)
                self.assertEqual((answer["outcome"]["code"], answer["status"], answer["recorded"]),
                                 ("read.recorded", 0, True))
                events = [r["event"] for r in answer["answer"]["records"] if r["run"] == RUN]
                self.assertIn("receipt.head", events)
                self.assertIn("end", events)
                self.assertEqual("result" in events, not malformed)
                self.assertEqual(host.nodes[PATH], source)

    def test_unconfirmed_query_append(self) -> None:
        class FailQueryAppend(MemoryHost):
            def append(self, path: str, data: bytes, if_absent: IfAbsent) -> Any:
                if b'"event":"query"' in data:
                    return Err(FsError("other", "fixture append failure"))
                return super().append(path, data, if_absent)

        response = Probe(ENGINE, MODULE, FailQueryAppend()).bridge_read(QUERY)
        self.assertEqual(response, (FIXTURES / "read-append-fault.json").read_bytes())
        answer = json.loads(response)
        self.assertEqual((answer["outcome"]["code"], answer["status"], answer["recorded"]),
                         ("read.unrecorded", 4, False))
