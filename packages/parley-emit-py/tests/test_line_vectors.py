"""The line vectors, conformance/lines/cases.jsonl (spec section 1.5), against this writer.

This package writes lines and never reads one, so what it can be held to is what it is willing
to emit: `validate_line` is its check of a line before it is written. Each case is parsed the way
a Python program would get a dict from a line (`json.loads`, here with hooks that refuse a
repeated name, a `-0`, and `NaN`, which Python's loader would otherwise take), and `validate_line`
must give the case's verdict. A case on a pair this package ships no schema for is not applicable:
`validate_line` reports a pair with no schema as unsupported. Rule 2 cannot be asked of a dict
(it holds one value per name), so for it the test asks what can make `_dumps` write a repeated
name, which is two keys that stringify alike.

Run from the package directory with `python3 -m unittest discover -s tests`. With
PARLEY_VECTORS_REPORT set to a file name, each case it ran is appended there as
`python<TAB>name<TAB>verdict<TAB>pinned`, for scripts/line-vectors.test.ts.
"""
import enum
import json
import os
import sys
import unittest

PACKAGE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ROOT = os.path.dirname(os.path.dirname(PACKAGE))
sys.path.insert(0, PACKAGE)

import parley_emit as pe  # noqa: E402

CASES = os.path.join(ROOT, "conformance", "lines", "cases.jsonl")


def _no_repeat(pairs):
    names = [k for k, _ in pairs]
    if len(set(names)) != len(names):
        raise ValueError("a repeated member name")
    return dict(pairs)


def _int(text):
    if text == "-0":
        raise ValueError("-0 is not an integer on a line")
    return int(text)


def _constant(text):
    raise ValueError(text + " is not JSON")


def load(line):
    return json.loads(line, object_pairs_hook=_no_repeat, parse_int=_int, parse_constant=_constant)


class LineVectors(unittest.TestCase):
    def test_every_case_that_applies_gets_its_verdict(self):
        with open(CASES, encoding="utf-8") as f:
            cases = [json.loads(l) for l in f if l.strip()]
        self.assertGreaterEqual(len(cases), 90)
        report = os.environ.get("PARLEY_VECTORS_REPORT")
        ran = 0
        for c in cases:
            if c.get("pair") == "unknown" or c["rule"] == "2":
                verdict = "n/a"
            else:
                try:
                    obj = load(c["line"])
                except (ValueError, RecursionError):
                    verdict = False
                else:
                    r = pe.validate_line(obj)
                    verdict = bool(r.ok)
                    if verdict:
                        try:
                            pe._dumps(obj)  # what the writer would write: it refuses a line nested too deep
                        except ValueError:
                            verdict = False
                    if verdict and "value" in c:
                        self.assertEqual(str(obj[c["field"]]), c["value"], c["name"])
                self.assertEqual(verdict, c["valid"], c["name"])
            ran += 1
            if report:
                with open(report, "a", encoding="utf-8") as out:
                    out.write("python\t%s\t%s\tfalse\n" % (c["name"], verdict if verdict == "n/a" else str(verdict).lower()))
        self.assertEqual(ran, len(cases))

    def test_a_float_is_no_integer_on_a_line_but_is_to_json_schema(self):
        for v in (1.0, -0.0, 100.0, 9007199254740991.0):
            self.assertFalse(pe.check_line_value(v, {"type": "integer"}).ok, v)
            self.assertTrue(pe.check_record(v, {"type": "integer"}).ok, v)
        self.assertTrue(pe.check_line_value(5, {"type": "integer"}).ok)
        self.assertTrue(pe.check_line_value(5.0, {"type": "number"}).ok)

    def test_keys_are_compared_as_json_dumps_writes_them(self):
        # `json.dumps` writes an int subclass key with `int.__repr__`, so an IntEnum member whose
        # `repr` is `<A.x: 1>` is still the name `1`, and a float subclass the same.
        class Code(enum.IntEnum):
            A = 1

        class Ratio(float):
            def __repr__(self):
                return "ratio"

        for obj in ({Code.A: 1, "1": 2}, {Ratio(1.5): 1, "1.5": 2}, {"x": [{Code.A: 1, "1": 2}]}):
            with self.assertRaises(ValueError, msg=repr(obj)):
                pe._dumps(obj)
        self.assertEqual(pe._dumps({Code.A: 1, "2": 2}), '{"1":1,"2":2}')

    def test_nesting_is_no_rule_of_the_line_but_the_writer_has_a_limit_it_reports(self):
        def nest(n):
            v = []
            for _ in range(n - 1):
                v = [v]
            return v

        # Not invalid: 64 levels (what every reader must read), and well past 127, are written.
        for n in (63, 126, 127, 500):
            self.assertEqual(pe._dumps({"x": nest(n)}).count("["), n)
        # Its own limit is the interpreter's: a ValueError that names it, never a RecursionError.
        with self.assertRaises(ValueError) as caught:
            pe._dumps({"x": nest(100000)})
        self.assertIn("limit", str(caught.exception))

    def test_the_writer_cannot_write_a_repeated_name(self):
        # Rule 2 for a writer: two keys that stringify alike are one name twice.
        for obj in ({1: "a", "1": "b"}, {True: 1, "true": 2}, {None: 1, "null": 2}, {"x": [{"k": 1, 1.5: 2, "1.5": 3}]}):
            with self.assertRaises(ValueError, msg=repr(obj)):
                pe._dumps(obj)
        self.assertEqual(pe._dumps({"a": {"a": 1}, "b": [{"a": 1}]}), '{"a":{"a":1},"b":[{"a":1}]}')


if __name__ == "__main__":
    unittest.main()
