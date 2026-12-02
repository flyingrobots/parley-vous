"""The state-key vectors, conformance/locations/state-keys.jsonl (spec section 5), against this writer.

Each case is a canonical repository root and the key a writer derives for it. The roots do not
exist, so each is its own canonical path and `state_receipt_dir` must give `<state>/parley-vous/<key>/receipts`.

Run from the package directory with `python3 -m unittest discover -s tests`.
"""
import hashlib
import json
import os
import sys
import tempfile
import unittest
from unittest import mock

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


def key_of(path: str) -> str:
    return hashlib.sha256(path.encode("utf-8")).hexdigest()[:16]


def key_in(directory: str) -> str:
    return os.path.basename(os.path.dirname(directory))


class StateKeyOnARealFilesystem(unittest.TestCase):
    """Spec section 5 step 3: the root is canonicalised as the host's `realpath(3)` does, and a root it
    cannot canonicalise keeps its text. Python's `os.path.realpath` is neither: it never fails on a
    missing path and it keeps the case that was typed on a case-insensitive volume."""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.base = os.path.realpath(self.tmp.name)

    def key(self, cwd: str) -> str:
        return key_in(pe.state_receipt_dir(cwd, {"XDG_STATE_HOME": "/state"}, "/home/u"))

    def test_a_missing_root_under_a_symlinked_prefix_keeps_its_text(self):
        os.mkdir(os.path.join(self.base, "real"))
        os.symlink(os.path.join(self.base, "real"), os.path.join(self.base, "link"))
        missing = os.path.join(self.base, "link", "missing")
        self.assertEqual(self.key(missing), key_of(missing))

    def test_an_existing_root_is_canonical_through_a_symlink(self):
        os.mkdir(os.path.join(self.base, "real"))
        os.symlink(os.path.join(self.base, "real"), os.path.join(self.base, "link"))
        self.assertEqual(self.key(os.path.join(self.base, "link")), key_of(os.path.join(self.base, "real")))

    def test_the_case_the_volume_stores_is_the_case_that_is_kept(self):
        os.mkdir(os.path.join(self.base, "CaseRepo"))
        typed = os.path.join(self.base, "caserepo")
        if os.path.exists(typed):
            # A case-insensitive volume: the wrong-case spelling names the directory, and the key is
            # of the case the volume stores.
            self.assertEqual(self.key(typed), key_of(os.path.join(self.base, "CaseRepo")))
        else:
            # A case-sensitive volume: the wrong-case spelling names nothing, so it keeps its text.
            self.assertEqual(self.key(typed), key_of(typed))


class StateKeyWithoutTheHostsRealpath(unittest.TestCase):
    """Where libc's `realpath` cannot be had (Windows, a Python without `ctypes`, a libc that cannot be
    loaded or lacks the symbol, a call that fails), the key falls back to `os.path.realpath` for a path
    that exists and to the text for one that does not, and never raises."""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.base = os.path.realpath(self.tmp.name)
        os.mkdir(os.path.join(self.base, "real"))
        os.symlink(os.path.join(self.base, "real"), os.path.join(self.base, "link"))
        self.exists = os.path.join(self.base, "link")
        self.missing = os.path.join(self.base, "link", "missing")

    def keys(self):
        def key(cwd):
            return key_in(pe.state_receipt_dir(cwd, {"XDG_STATE_HOME": "/state"}, "/home/u"))

        return key(self.exists), key(self.missing)

    def expect_fallback(self):
        exists, missing = self.keys()
        self.assertEqual(exists, key_of(os.path.join(self.base, "real")))
        self.assertEqual(missing, key_of(self.missing))

    def test_a_python_without_ctypes(self):
        with mock.patch.dict(sys.modules, {"ctypes": None}):
            self.expect_fallback()

    def test_windows_never_asks_libc(self):
        import ctypes

        with mock.patch.object(os, "name", "nt"), mock.patch.object(ctypes, "CDLL") as cdll:
            self.expect_fallback()
        cdll.assert_not_called()

    def test_a_cdll_that_raises(self):
        import ctypes

        for error in (TypeError("CDLL(None) on Windows"), OSError("cannot load"), RuntimeError("x")):
            with mock.patch.object(ctypes, "CDLL", side_effect=error):
                self.expect_fallback()

    def test_a_libc_without_realpath(self):
        import ctypes

        with mock.patch.object(ctypes, "CDLL", return_value=object()):
            self.expect_fallback()

    def test_a_call_that_fails(self):
        import ctypes

        class Libc:
            class realpath:  # noqa: N801 - stands in for the foreign function
                restype = None
                argtypes = None

                def __new__(cls, *args):
                    raise ctypes.ArgumentError("bad argument")

        with mock.patch.object(ctypes, "CDLL", return_value=Libc()):
            self.expect_fallback()


if __name__ == "__main__":
    unittest.main()


class StateKeyOfAPathHoldingANul(unittest.TestCase):
    """libc reads a path only up to its first NUL, so passing such a path would canonicalise a
    different, shorter path and give that path's key silently. No path holding a NUL exists, so it is
    a failed canonicalisation and the text is kept whole (spec section 5, step 3)."""

    def test_the_text_is_kept_whole_not_cut_at_the_nul(self):
        with tempfile.TemporaryDirectory() as tmp:
            base = os.path.realpath(tmp)
            cut = pe._realpath_safe(base + "\0/tail")
            self.assertEqual(cut, base + "\0/tail")
            self.assertNotEqual(cut, base)
