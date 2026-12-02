"""The state-key vectors, conformance/locations/state-keys.jsonl (spec section 5), against this writer.

Each case is a canonical repository root and the key a writer derives for it. The roots do not
exist, so each is its own canonical path and `state_receipt_dir` must give `<state>/parley-vous/<key>/receipts`.

Run from the package directory with `python3 -m unittest discover -s tests`.
"""
import json
import os
import sys
import unittest

PACKAGE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ROOT = os.path.dirname(os.path.dirname(PACKAGE))
sys.path.insert(0, PACKAGE)

import parley_emit as pe  # noqa: E402

CASES = os.path.join(ROOT, "conformance", "locations", "state-keys.jsonl")


class StateKeyVectors(unittest.TestCase):
    def test_every_root_has_the_key_the_file_gives_it(self):
        with open(CASES, encoding="utf-8") as f:
            cases = [json.loads(line) for line in f if line.strip()]
        self.assertGreaterEqual(len(cases), 15)
        for case in cases:
            want = "/state/parley-vous/%s/receipts" % case["key"]
            got = pe.state_receipt_dir(case["root"], {"XDG_STATE_HOME": "/state"}, "/home/u")
            self.assertEqual(got, want, case["name"])


if __name__ == "__main__":
    unittest.main()
