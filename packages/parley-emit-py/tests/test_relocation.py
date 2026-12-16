"""Every fallback from the repository receipt directory to the state directory says why (spec
section 5, "Say why", draft; the owner's ruling of 2026-12-02): a `receipt.relocated` warning with
the problem, the remedy and the path the remedy applies to. The causes and their words are the
core's (crates/parley-vous-core/src/write/place.rs); each is planted here and read from
`_choose_location`, with a fixed run id so a file can be put at the receipt's own name.

Run from the package directory with `python3 -m unittest discover -s tests`.
"""
import os
import stat
import sys
import shutil
import tempfile
import unittest

PACKAGE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, PACKAGE)

import parley_emit as pe  # noqa: E402

RUN = "01M81NYC9E28S33150VJB00001"
AS_ROOT = hasattr(os, "getuid") and os.getuid() == 0


class World:
    def __init__(self, tc):
        self.base = tempfile.mkdtemp(prefix="parley-py-reloc-")
        tc.addCleanup(self.restore)
        self.cwd, self.state = os.path.join(self.base, "work"), os.path.join(self.base, "state")
        os.mkdir(self.cwd)
        os.mkdir(self.state)
        self.env = {"XDG_STATE_HOME": self.state}
        self.pv = os.path.join(self.cwd, ".parley-vous")
        self.file = os.path.join(self.pv, ".gitignore")
        self.dir = os.path.join(self.pv, "receipts")
        self.locked = []

    def restore(self):
        for p in self.locked:
            try:
                os.chmod(p, 0o755)
            except OSError:
                pass
        # The world is this test's alone: removed once its locks are undone (#245). A failure to
        # remove it is reported by unittest, not hidden.
        shutil.rmtree(self.base)

    def lock(self, p):
        os.chmod(p, 0o555)
        self.locked.append(p)

    def write(self, p, text):
        with open(p, "w", newline="") as f:
            f.write(text)

    def placed(self, tc, secrets=()):
        loc = pe._choose_location(self.cwd, RUN, self.env, None, set(secrets))
        tc.assertIsInstance(loc, pe._Location, loc)
        tc.assertEqual(loc.where, "state")
        w = loc.warning
        tc.assertEqual(w["code"], "receipt.relocated")
        tc.assertTrue(w["problem"].endswith("so the receipt went to the state directory"), w)
        tc.assertTrue(w["remedy"].endswith(", or leave the receipt where it went"), w)
        os.close(loc.fd)
        return w


class EveryFallbackIsExplained(unittest.TestCase):
    def test_a_declared_secret_in_a_name_the_writer_would_create(self):
        w = World(self)
        warning = w.placed(self, ["gitignore"])
        self.assertIn("carrying a declared secret value", warning["problem"])
        self.assertNotIn("remedy_target", warning)
        self.assertFalse(os.path.exists(w.pv))

    def test_the_ignore_file_rule(self):
        for content, words in (("*.log\n", "exists without a line consisting of *"), ("*\n!rec*\n", "its negation !rec*"), ("*\nx\x00y\n", "NUL byte")):
            with self.subTest(content=content):
                w = World(self)
                os.mkdir(w.pv)
                w.write(w.file, content)
                warning = w.placed(self)
                self.assertIn(words, warning["problem"])
                self.assertIn("a user's file and was left alone", warning["problem"])
                self.assertEqual(warning["remedy_target"], w.file)

    def test_a_gitignore_that_is_a_symbolic_link(self):
        w = World(self)
        os.mkdir(w.pv)
        w.write(os.path.join(w.cwd, "shared"), "*\n")
        os.symlink(os.path.join(w.cwd, "shared"), w.file)
        warning = w.placed(self)
        self.assertIn("is a symbolic link, which git does not read as a .gitignore", warning["problem"])
        self.assertEqual(warning["remedy_target"], w.file)

    def test_a_gitignore_that_cannot_be_read(self):
        for plant in (lambda w: os.mkdir(w.file), lambda w: os.symlink(os.path.join(w.base, "elsewhere"), w.file)):
            w = World(self)
            os.mkdir(w.pv)
            plant(w)
            warning = w.placed(self)
            self.assertIn("could not be read", warning["problem"])
            self.assertEqual(warning["remedy_target"], w.file)
            self.assertFalse(os.path.exists(os.path.join(w.base, "elsewhere")))

    def test_a_gitignore_that_cannot_be_created(self):
        w = World(self)
        os.mkdir(w.pv)
        w.write(os.path.join(w.pv, f".gitignore.{RUN}.tmp"), "theirs\n")
        warning = w.placed(self)
        self.assertIn("could not be created", warning["problem"])
        self.assertIn("already there and is not this run's", warning["problem"])
        self.assertEqual(warning["remedy_target"], w.file)
        self.assertTrue(os.path.exists(os.path.join(w.pv, f".gitignore.{RUN}.tmp")), "not ours, so not removed")
        if AS_ROOT:
            return
        r = World(self)
        os.mkdir(r.pv)
        r.lock(r.pv)
        warning = r.placed(self)
        self.assertIn("could not be created", warning["problem"])
        self.assertEqual(warning["remedy_target"], r.file)

    def test_parley_vous_is_a_file_or_cannot_be_used_as_a_directory(self):
        f = World(self)
        f.write(f.pv, "x")
        warning = f.placed(self)
        self.assertIn("is not a directory", warning["problem"])
        self.assertEqual(warning["remedy_target"], f.pv)
        link = World(self)
        os.symlink(os.path.join(link.base, "elsewhere"), link.pv)
        warning = link.placed(self)
        self.assertIn("could not be used as a directory", warning["problem"])
        self.assertEqual(warning["remedy_target"], link.pv)
        self.assertFalse(os.path.exists(os.path.join(link.base, "elsewhere")))
        if AS_ROOT:
            return
        r = World(self)
        r.lock(r.cwd)
        self.assertEqual(r.placed(self)["remedy_target"], r.pv)

    def test_receipts_cannot_be_used_as_a_directory_or_the_receipt_cannot_be_created_in_it(self):
        d = World(self)
        os.mkdir(d.pv)
        d.write(d.file, "*\n")
        os.symlink(os.path.join(d.base, "elsewhere"), d.dir)
        warning = d.placed(self)
        self.assertIn("could not be used as a directory", warning["problem"])
        self.assertEqual(warning["remedy_target"], d.dir)
        self.assertFalse(os.path.exists(os.path.join(d.base, "elsewhere")))
        r = World(self)
        os.makedirs(r.dir)
        r.write(r.file, "*\n")
        os.symlink(os.path.join(r.base, "elsewhere"), os.path.join(r.dir, f"{RUN}.jsonl"))
        warning = r.placed(self)
        self.assertIn("could not be created (the name is taken", warning["problem"])
        self.assertEqual(warning["remedy_target"], os.path.join(r.dir, f"{RUN}.jsonl"))
        self.assertFalse(os.path.exists(os.path.join(r.base, "elsewhere")))

    def test_a_placement_in_the_repository_says_nothing(self):
        w = World(self)
        loc = pe._choose_location(w.cwd, RUN, w.env, None, set())
        self.assertEqual(loc.where, "repo")
        self.assertIsNone(loc.warning)
        os.close(loc.fd)


if __name__ == "__main__":
    unittest.main()
