"""A host that holds directories open, on a real POSIX filesystem, through the module
(flyingrobots/parley-vous#309, and retention's operations, flyingrobots/parley-vous#358).

``posix_host.PosixPorts`` answers ``creates-anchored`` with true, and the core reaches the receipt
and a declared tree through the directory-handle imports. Each test acts through the module's probe,
so what it shows crossed the boundary: the core places the receipt through a held directory and
lets go of it, digests a tree through a handle opened to read, and every refusal the trait names
(a link beneath a handle, a directory others can write, a write through a read-only handle, a
handle that is not open) comes back as the operation's error. Retention's operations keep the
same containment: ``read-at-in`` reads a window and follows no link, ``rename-in`` never replaces
anything and moves a link itself, ``remove-dir-all-in`` removes a link rather than what it leads to
and never deletes outside the held directory; and the core's retention deletes through them, or
does nothing, live or dry, on a host that answers false to either capability query. Skips without
PARLEY_VOUS_WASM_MODULE (see test_boundary.py).
"""

from __future__ import annotations

import hashlib
import inspect
import json
import os
import shutil
import stat
import sys
import tempfile
import threading
import unittest
from typing import Any, Callable, Dict, List, Tuple

from wasmtime import Module

from posix_host import CONTAINED_REMOVAL, NO_REPLACE_RENAME, PosixPorts
from required import module_path
from stub_host import ByteWindow, Entry, Err, FileMetadata, FsError, IfAbsent, Link, Ok, Placed, Probe, engine

MODULE_PATH = module_path()

ENGINE = engine()
MODULE = Module.from_file(ENGINE, MODULE_PATH)


def other(result: Any) -> bool:
    return isinstance(result, Err) and result.error.tag == "other"


def content(path: str) -> bytes:
    with open(path, "rb") as file:
        return file.read()


class HostCase(unittest.TestCase):
    """Each test gets a canonical directory of its own, this user's with no group or other write."""

    def setUp(self) -> None:
        self.root = os.path.realpath(tempfile.mkdtemp(prefix="pv-309-"))
        os.chmod(self.root, 0o700)
        # The root is bound now, so a test that calls setUp again for a fresh one removes each.
        self.addCleanup(self._remove, self.root)

    @staticmethod
    def _remove(root: str) -> None:
        for at, dirs, _ in os.walk(root):
            for name in dirs:
                if not os.path.islink(os.path.join(at, name)):
                    os.chmod(os.path.join(at, name), 0o700)
        shutil.rmtree(root)

    def path(self, *names: str) -> str:
        return os.path.join(self.root, *names)

    def probe(self, **env: Any) -> Tuple[Probe, PosixPorts]:
        ports = env.pop("ports", None) or PosixPorts(env.pop("cwd", self.root), env.pop("env", None),
                                                     env.pop("home", None))
        return Probe(ENGINE, MODULE, ports), ports

    def held(self, probe: Probe, *names: str) -> int:
        result = probe.open_dir(self.path(*names))
        self.assertIsInstance(result, Ok, result)
        return result.value


class AnchoredPlacementTest(HostCase):
    def test_bridge_head_and_history_segment_record_the_same_declared_append(self) -> None:
        history = self.path("history")
        probe, ports = self.probe(env={"PARLEY_VOUS_HISTORY": history})
        declaration = {
            "tool": "count", "version": "1", "retention": {"count": 2},
            "commands": [{"name": "count", "intent": "count",
                          "effects": {"reads": [], "writes": [], "network": False, "idempotent": True},
                          "emits": [], "secrets": []}],
        }
        start = json.loads(probe.bridge_start(json.dumps(declaration).encode(), b'{"argv":["count"]}'))
        self.assertEqual(start["outcome"]["code"], "run.started", start)
        receipt, segment = (start["line"]["paths"][key] for key in ("receipt", "history"))
        end = json.loads(probe.bridge_end(start["run"], 0))
        self.assertEqual(end["status"], 0)
        lines = [json.loads(line) for line in content(receipt).splitlines()]
        effects = lines[0]["effects"]["bookkeeping"]
        self.assertTrue(segment.startswith(history + "/"), segment)
        self.assertIn({"op": "append", "scope": history + "/"}, effects)
        self.assertIn({"op": "delete", "scope": history + "/"}, effects)
        self.assertEqual(content(segment), content(receipt))
        self.assertEqual(ports.open_handles(), 0)

    def test_history_callback_changes_only_the_history_copy_and_scrubs_refusals(self) -> None:
        probe, ports = self.probe(env={"PARLEY_VOUS_HISTORY": self.path("history")})
        declaration = {
            "tool": "count", "version": "1",
            "commands": [{"name": "count", "intent": "count",
                          "effects": {"reads": [], "writes": [], "network": False, "idempotent": True},
                          "emits": [{"id": "count.result", "version": "1.0.0", "schema": {"type": "object"}}],
                          "secrets": ["--token"]}],
        }

        def project(slot: int, data: bytes) -> bytes:
            request = json.loads(data)
            self.assertEqual((slot, request["contract"]), (13, "history_v1"))
            record = request["record"]
            if record.get("note") == "refuse":
                return b'{"contract":"history_v1","action":"refuse","diagnostic":{"code":"tool.refused","problem":"bad hunter2","remedy":"rotate hunter2"}}'
            if record.get("note") == "original":
                record.update(note="projected", seq=999)
            return json.dumps({"contract": "history_v1", "action": "project", "record": record}).encode()

        ports.invoke_callback = project
        config = {"argv": ["count", "--token", "hunter2"],
                  "historyProjection": {"kind": "host", "slot": 13, "name": "project", "source": "source"}}
        start = json.loads(probe.bridge_start(json.dumps(declaration).encode(), json.dumps(config).encode()))
        self.assertEqual(start["outcome"]["code"], "run.started", start)
        for note in ("original", "refuse"):
            record = {"event": "count.result", "note": note, "_schema": {"id": "count.result", "version": "1.0.0"}}
            out = json.loads(probe.bridge_emit(start["run"], json.dumps({"route": "stdout", "record": record}).encode()))
            self.assertEqual(out["line"]["note"], note)
        self.assertEqual(json.loads(probe.bridge_end(start["run"], 0))["status"], 0)
        records = {}
        for copy in ("receipt", "history"):
            data = content(start["line"]["paths"][copy])
            self.assertNotIn(b"hunter2", data)
            records[copy] = [json.loads(line) for line in data.splitlines()]
            warning = next(r for r in records[copy] if r.get("code") == "tool.refused")
            self.assertEqual((warning["problem"], warning["remedy"]), ("bad [redacted]", "rotate [redacted]"))
        original, refused = [r for r in records["receipt"] if r["event"] == "count.result"]
        projected, = [r for r in records["history"] if r["event"] == "count.result"]
        self.assertEqual((original["note"], refused["note"]), ("original", "refuse"))
        self.assertEqual((projected["seq"], projected["note"]), (original["seq"], "projected"))

    def test_it_answers_creates_anchored_with_true(self) -> None:
        probe, _ = self.probe()
        self.assertTrue(probe.creates_anchored())

    def test_place_receipt_creates_the_receipt_through_a_held_directory_and_lets_it_go(self) -> None:
        probe, ports = self.probe(home=self.path("home"))
        receipt = self.path(".parley-vous", "receipts", "01KBX300000000000000000309.jsonl")
        self.assertEqual(probe.place_receipt("01KBX300000000000000000309"), Ok(Placed(receipt, True)))
        self.assertEqual(os.stat(receipt).st_size, 0)
        self.assertEqual(len(ports.issued), 1)
        self.assertEqual(ports.open_handles(), 0)
        self.assertEqual([n for n in os.listdir(self.path(".parley-vous", "receipts")) if n.startswith(".staging-")], [])

    def test_a_receipts_directory_others_can_write_retires_the_given_run_id(self) -> None:
        # The receipts directory fails open_dir, which shows nothing about what it holds, so the
        # core retires the run id there and places it nowhere else (#362): a given id is refused,
        # and nothing of it is made in either location.
        os.makedirs(self.path("work", ".parley-vous", "receipts"))
        os.chmod(self.path("work", ".parley-vous", "receipts"), 0o777)
        probe, ports = self.probe(cwd=self.path("work"), env={"XDG_STATE_HOME": self.path("state")})
        placed = probe.place_receipt("01KBX300000000000000000309")
        self.assertNotIsInstance(placed, Ok, placed)
        self.assertFalse(os.path.exists(self.path("work", ".parley-vous", "receipts", "01KBX300000000000000000309.jsonl")))
        for at, _, names in os.walk(self.path("state")) if os.path.exists(self.path("state")) else []:
            self.assertNotIn("01KBX300000000000000000309.jsonl", names, at)
        self.assertEqual(ports.open_handles(), 0)


class OpenDirTest(HostCase):
    def test_handles_count_from_1_and_are_never_reused(self) -> None:
        probe, _ = self.probe()
        first = self.held(probe)
        probe.close_dir(first)
        second = self.held(probe)
        self.assertEqual((first, second), (1, 2))

    def test_a_closed_handle_is_refused_and_closing_it_again_is_ignored(self) -> None:
        probe, _ = self.probe()
        dir_ = self.held(probe)
        probe.close_dir(dir_)
        probe.close_dir(dir_)
        self.assertTrue(other(probe.create_new_in(dir_, "x", b"x", "default")))
        self.assertTrue(other(probe.list_dir_in(dir_, "")))
        self.assertFalse(os.path.exists(self.path("x")))

    def test_a_directory_others_can_write_fails_open_dir(self) -> None:
        os.mkdir(self.path("shared"))
        os.chmod(self.path("shared"), 0o777)
        probe, _ = self.probe()
        self.assertTrue(other(probe.open_dir(self.path("shared"))))

    def test_a_directory_below_one_others_can_write_fails_open_dir(self) -> None:
        os.makedirs(self.path("shared", "mine"))
        os.chmod(self.path("shared"), 0o777)
        probe, _ = self.probe()
        self.assertTrue(other(probe.open_dir(self.path("shared", "mine"))))

    def test_open_dir_of_a_missing_directory_is_not_found_and_of_a_file_other(self) -> None:
        open(self.path("file"), "wb").close()
        probe, _ = self.probe()
        self.assertEqual(probe.open_dir(self.path("none")).error.tag, "not-found")
        self.assertTrue(other(probe.open_dir(self.path("file"))))


class WriteBeneathTest(HostCase):
    def test_create_new_in_makes_missing_directories_owner_only_and_writes_the_file_whole(self) -> None:
        probe, _ = self.probe()
        dir_ = self.held(probe)
        self.assertEqual(probe.create_new_in(dir_, "run/1.json", b"abc", "owner-only"), Ok(None))
        self.assertEqual(content(self.path("run", "1.json")), b"abc")
        self.assertEqual(stat.S_IMODE(os.stat(self.path("run")).st_mode), 0o700)
        self.assertEqual(stat.S_IMODE(os.stat(self.path("run", "1.json")).st_mode), 0o600)
        self.assertEqual([n for n in os.listdir(self.path("run")) if n.startswith(".staging-")], [])

    def test_create_new_in_never_replaces_what_is_there(self) -> None:
        with open(self.path("f"), "wb") as file:
            file.write(b"theirs")
        os.symlink(self.path("nowhere"), self.path("dangling"))
        probe, _ = self.probe()
        dir_ = self.held(probe)
        for name in ("f", "dangling"):
            with self.subTest(name):
                self.assertEqual(probe.create_new_in(dir_, name, b"mine", "default").error.tag, "already-exists")
        self.assertEqual(content(self.path("f")), b"theirs")
        self.assertFalse(os.path.exists(self.path("nowhere")))

    def test_a_link_beneath_the_handle_is_never_followed_by_a_write(self) -> None:
        os.mkdir(self.path("elsewhere"))
        os.symlink(self.path("elsewhere"), self.path("link"))
        open(self.path("elsewhere", "f"), "wb").close()
        probe, _ = self.probe()
        dir_ = self.held(probe)
        self.assertTrue(other(probe.create_new_in(dir_, "link/x", b"x", "default")))
        self.assertTrue(other(probe.append_in(dir_, "link/f", b"x")))
        self.assertTrue(other(probe.remove_in(dir_, "link/f")))
        self.assertEqual(os.listdir(self.path("elsewhere")), ["f"])
        self.assertEqual(os.path.getsize(self.path("elsewhere", "f")), 0)

    def test_remove_in_removes_a_link_itself_not_what_it_leads_to(self) -> None:
        open(self.path("target"), "wb").close()
        os.symlink(self.path("target"), self.path("link"))
        probe, _ = self.probe()
        dir_ = self.held(probe)
        self.assertEqual(probe.remove_in(dir_, "link"), Ok(None))
        self.assertFalse(os.path.lexists(self.path("link")))
        self.assertTrue(os.path.exists(self.path("target")))

    def test_a_directory_beneath_the_handle_others_can_write_refuses_every_write_through_it(self) -> None:
        os.mkdir(self.path("shared"))
        open(self.path("shared", "f"), "wb").close()
        os.chmod(self.path("shared"), 0o777)
        probe, _ = self.probe()
        dir_ = self.held(probe)
        self.assertTrue(other(probe.create_new_in(dir_, "shared/x", b"x", "default")))
        self.assertTrue(other(probe.append_in(dir_, "shared/f", b"x")))
        self.assertTrue(other(probe.remove_in(dir_, "shared/f")))
        self.assertEqual(sorted(os.listdir(self.path("shared"))), ["f"])
        self.assertEqual(os.path.getsize(self.path("shared", "f")), 0)

    def test_append_in_appends_to_a_file_and_never_creates_one(self) -> None:
        with open(self.path("r.jsonl"), "wb") as file:
            file.write(b"a\n")
        probe, _ = self.probe()
        dir_ = self.held(probe)
        self.assertEqual(probe.append_in(dir_, "r.jsonl", b"b\n"), Ok(None))
        self.assertEqual(content(self.path("r.jsonl")), b"a\nb\n")
        self.assertEqual(probe.append_in(dir_, "gone.jsonl", b"x").error.tag, "not-found")
        self.assertFalse(os.path.exists(self.path("gone.jsonl")))

    def test_a_relative_that_is_not_names_is_an_invalid_path(self) -> None:
        probe, _ = self.probe()
        dir_ = self.held(probe)
        for relative in ("", "../x", "a//b", "a/", "/a", "./a"):
            with self.subTest(relative):
                self.assertEqual(probe.create_new_in(dir_, relative, b"x", "default").error.tag, "invalid-path")
        self.assertEqual(os.listdir(self.root), [])


class AppendByPathTest(HostCase):
    def test_append_create_starts_again_once_when_the_file_is_removed_before_it_is_opened(self) -> None:
        with open(self.path("h"), "wb") as file:
            file.write(b"theirs")
        removals: List[str] = []

        def remove_once(path: str) -> None:
            if not removals:
                os.unlink(path)
            removals.append(path)

        probe, ports = self.probe()
        ports.before_reopen = remove_once
        self.assertEqual(probe.append(self.path("h"), b"mine", IfAbsent("create", "owner-only")), Ok(None))
        self.assertEqual(content(self.path("h")), b"mine")
        self.assertEqual(removals, [self.path("h")])


    def test_append_create_stops_with_other_after_two_attempts_when_the_file_vanishes_each_time(self) -> None:
        # Another writer makes the file before each create and removes it before each reopen. A
        # retry past the second attempt would make a third file; the guard fails it, not hangs it.
        created: List[str] = []
        removed: List[str] = []

        def make(path: str) -> None:
            if len(created) == 2:
                raise AssertionError("a third attempt")
            created.append(path)
            with open(path, "wb") as file:
                file.write(b"theirs")

        def remove(path: str) -> None:
            removed.append(path)
            os.unlink(path)

        probe, ports = self.probe()
        ports.before_create = make
        ports.before_reopen = remove
        result = probe.append(self.path("h"), b"mine", IfAbsent("create", "owner-only"))
        self.assertTrue(other(result), result)
        self.assertEqual((len(created), len(removed)), (2, 2))
        self.assertFalse(os.path.exists(self.path("h")))


class ReadOnlyHandleTest(HostCase):
    def test_a_handle_opened_to_read_refuses_every_write(self) -> None:
        with open(self.path("f"), "wb") as file:
            file.write(b"kept")
        probe, _ = self.probe()
        result = probe.open_dir_to_read(self.root)
        self.assertIsInstance(result, Ok, result)
        dir_ = result.value
        self.assertTrue(other(probe.create_new_in(dir_, "x", b"x", "default")))
        self.assertTrue(other(probe.append_in(dir_, "f", b"x")))
        self.assertTrue(other(probe.remove_in(dir_, "f")))
        self.assertEqual(sorted(os.listdir(self.root)), ["f"])
        self.assertEqual(content(self.path("f")), b"kept")

    def test_it_reads_a_tree_others_can_write_and_follows_a_link_to_its_root(self) -> None:
        os.makedirs(self.path("tree", "sub"))
        with open(self.path("tree", "sub", "f"), "wb") as file:
            file.write(b"abc")
        os.chmod(self.path("tree", "sub"), 0o777)
        os.symlink(self.path("tree"), self.path("declared"))
        probe, _ = self.probe()
        dir_ = probe.open_dir_to_read(self.path("declared")).value
        self.assertEqual(probe.list_dir_in(dir_, ""), Ok(["sub"]))
        self.assertEqual(probe.list_dir_in(dir_, "sub"), Ok(["f"]))
        self.assertEqual(probe.read_in(dir_, "sub/f"), Ok(b"abc"))
        found = probe.metadata_in(dir_, "sub/f")
        self.assertIsInstance(found.value, Entry)
        self.assertEqual((found.value.metadata.kind, found.value.metadata.len), ("file", 3))

    def test_beneath_it_a_link_is_reported_as_itself_and_never_followed(self) -> None:
        os.mkdir(self.path("tree"))
        os.mkdir(self.path("secret"))
        with open(self.path("secret", "key"), "wb") as file:
            file.write(b"credential")
        os.symlink(self.path("secret", "key"), self.path("tree", "key"))
        os.symlink(self.path("secret"), self.path("tree", "dir"))
        probe, _ = self.probe()
        dir_ = probe.open_dir_to_read(self.path("tree")).value
        modified = os.lstat(self.path("tree", "key")).st_mtime_ns
        self.assertEqual(probe.metadata_in(dir_, "key"), Ok(Link(modified)))
        self.assertTrue(other(probe.read_in(dir_, "key")))
        self.assertTrue(other(probe.read_in(dir_, "dir/key")))
        self.assertTrue(other(probe.list_dir_in(dir_, "dir")))


def tree(root: str, files: Dict[str, bytes]) -> None:
    """Makes each file of ``files`` beneath ``root``, with its directories."""
    for name, data in files.items():
        os.makedirs(os.path.dirname(os.path.join(root, name)), exist_ok=True)
        with open(os.path.join(root, name), "wb") as file:
            file.write(data)


def listing(root: str) -> List[str]:
    """Every name beneath ``root``, links as themselves, sorted."""
    found = []
    for at, dirs, files in os.walk(root):
        found.extend(os.path.relpath(os.path.join(at, name), root) for name in dirs + files)
    return sorted(found)


class CapabilityTest(HostCase):
    def test_it_answers_each_capability_query_with_what_this_platform_has(self) -> None:
        # True on Linux with renameat2 and on macOS; a C library without either answers false.
        probe, _ = self.probe()
        self.assertEqual((probe.supports_rename_in(), probe.supports_remove_dir_all_in()),
                         (NO_REPLACE_RENAME is not None, CONTAINED_REMOVAL))

    def test_without_a_no_replace_rename_it_answers_false_and_refuses_rename_in(self) -> None:
        open(self.path("a"), "wb").close()
        probe, _ = self.probe(ports=PosixPorts(self.root, rename=None))
        self.assertFalse(probe.supports_rename_in())
        self.assertTrue(other(probe.rename_in(self.held(probe), "a", "b")))
        self.assertEqual(os.listdir(self.root), ["a"])

    def test_without_contained_removal_it_answers_false_and_refuses_remove_dir_all_in(self) -> None:
        os.mkdir(self.path("d"))
        probe, _ = self.probe(ports=PosixPorts(self.root, contained_removal=False))
        self.assertFalse(probe.supports_remove_dir_all_in())
        self.assertTrue(other(probe.remove_dir_all_in(self.held(probe), "d")))
        self.assertTrue(os.path.isdir(self.path("d")))


class ReadAtInTest(HostCase):
    def test_it_reads_the_window_and_no_further(self) -> None:
        tree(self.root, {"d/r.jsonl": b"0123456789"})
        probe, _ = self.probe()
        dir_ = self.held(probe)
        self.assertEqual(probe.read_at_in(dir_, "d/r.jsonl", ByteWindow(2, 3)), Ok(b"234"))
        self.assertEqual(probe.read_at_in(dir_, "d/r.jsonl", ByteWindow(8, 0xFFFF_FFFF)), Ok(b"89"))
        self.assertEqual(probe.read_at_in(dir_, "d/r.jsonl", ByteWindow((1 << 64) - 1, 4)), Ok(b""))

    def test_it_never_follows_a_link_at_the_name_or_on_the_way(self) -> None:
        tree(self.root, {"outside/key": b"credential"})
        os.mkdir(self.path("held"))
        os.symlink(self.path("outside", "key"), self.path("held", "key"))
        os.symlink(self.path("outside"), self.path("held", "dir"))
        probe, _ = self.probe()
        dir_ = self.held(probe, "held")
        self.assertTrue(other(probe.read_at_in(dir_, "key", ByteWindow(0, 64))))
        self.assertTrue(other(probe.read_at_in(dir_, "dir/key", ByteWindow(0, 64))))

    def test_a_missing_file_is_not_found(self) -> None:
        probe, _ = self.probe()
        self.assertEqual(probe.read_at_in(self.held(probe), "none", ByteWindow(0, 1)).error.tag, "not-found")


@unittest.skipIf(NO_REPLACE_RENAME is None, "this C library has no no-replace rename")
class RenameInTest(HostCase):
    def test_it_moves_a_file_and_a_directory_beneath_the_handle(self) -> None:
        tree(self.root, {"r.jsonl": b"r", "r/1.json": b"s"})
        probe, _ = self.probe()
        dir_ = self.held(probe)
        self.assertEqual(probe.rename_in(dir_, "r.jsonl", ".r.held"), Ok(None))
        self.assertEqual(probe.rename_in(dir_, "r", ".r.sidecars"), Ok(None))
        self.assertEqual(listing(self.root), [".r.held", ".r.sidecars", ".r.sidecars/1.json"])
        self.assertEqual(content(self.path(".r.sidecars", "1.json")), b"s")

    def test_it_never_replaces_a_file_or_a_dangling_link(self) -> None:
        tree(self.root, {"mine": b"mine", "theirs": b"theirs"})
        os.symlink(self.path("nowhere"), self.path("dangling"))
        probe, _ = self.probe()
        dir_ = self.held(probe)
        for to in ("theirs", "dangling"):
            with self.subTest(to):
                self.assertEqual(probe.rename_in(dir_, "mine", to).error.tag, "already-exists")
        self.assertEqual((content(self.path("mine")), content(self.path("theirs"))), (b"mine", b"theirs"))
        self.assertTrue(os.path.islink(self.path("dangling")))
        self.assertFalse(os.path.lexists(self.path("nowhere")))

    def test_it_moves_a_link_itself_never_what_it_points_to(self) -> None:
        tree(self.root, {"outside/f": b"kept"})
        os.mkdir(self.path("held"))
        os.symlink(self.path("outside", "f"), self.path("held", "link"))
        probe, _ = self.probe()
        self.assertEqual(probe.rename_in(self.held(probe, "held"), "link", "moved"), Ok(None))
        self.assertTrue(os.path.islink(self.path("held", "moved")))
        self.assertEqual(listing(self.path("outside")), ["f"])
        self.assertEqual(content(self.path("outside", "f")), b"kept")

    def test_a_link_on_the_way_to_either_name_is_refused_and_nothing_moves(self) -> None:
        tree(self.root, {"outside/f": b"x", "held/f": b"y"})
        os.symlink(self.path("outside"), self.path("held", "via"))
        probe, _ = self.probe()
        dir_ = self.held(probe, "held")
        self.assertTrue(other(probe.rename_in(dir_, "via/f", "g")))
        self.assertTrue(other(probe.rename_in(dir_, "f", "via/g")))
        self.assertEqual(listing(self.path("outside")), ["f"])
        self.assertEqual(sorted(os.listdir(self.path("held"))), ["f", "via"])

    def test_a_directory_never_moves_beneath_itself(self) -> None:
        os.makedirs(self.path("d", "e"))
        probe, _ = self.probe()
        dir_ = self.held(probe)
        self.assertTrue(other(probe.rename_in(dir_, "d", "d/e/d")))
        self.assertTrue(other(probe.rename_in(dir_, "d", "d")))
        self.assertEqual(listing(self.root), ["d", "d/e"])

    def test_nothing_at_from_is_not_found_and_a_name_that_is_not_names_is_invalid(self) -> None:
        probe, _ = self.probe()
        dir_ = self.held(probe)
        self.assertEqual(probe.rename_in(dir_, "none", "b").error.tag, "not-found")
        self.assertEqual(probe.rename_in(dir_, "../a", "b").error.tag, "invalid-path")
        self.assertEqual(probe.rename_in(dir_, "a", "b/../c").error.tag, "invalid-path")

    def test_a_missing_parent_at_to_is_other_never_not_found(self) -> None:
        # Retention reads not-found from rename_in as "nothing at from", the receipt lost, so a
        # missing directory at `to` must not answer it: the receipt is still there.
        open(self.path("a"), "wb").close()
        probe, _ = self.probe()
        dir_ = self.held(probe)
        self.assertTrue(other(probe.rename_in(dir_, "a", "missing/b")))
        self.assertEqual(os.listdir(self.root), ["a"])

    def test_a_handle_opened_to_read_refuses_it(self) -> None:
        open(self.path("a"), "wb").close()
        probe, _ = self.probe()
        dir_ = probe.open_dir_to_read(self.root).value
        self.assertTrue(other(probe.rename_in(dir_, "a", "b")))
        self.assertEqual(os.listdir(self.root), ["a"])


class RemoveDirAllInTest(HostCase):
    def test_it_removes_a_directory_and_everything_under_it(self) -> None:
        tree(self.root, {"r/1.json": b"1", "r/sub/2.json": b"2", "kept": b"k"})
        probe, _ = self.probe()
        self.assertEqual(probe.remove_dir_all_in(self.held(probe), "r"), Ok(None))
        self.assertEqual(listing(self.root), ["kept"])

    def test_a_link_at_the_name_is_removed_and_what_it_points_to_is_not(self) -> None:
        tree(self.root, {"outside/f": b"kept"})
        os.mkdir(self.path("held"))
        os.symlink(self.path("outside"), self.path("held", "r"))
        probe, _ = self.probe()
        self.assertEqual(probe.remove_dir_all_in(self.held(probe, "held"), "r"), Ok(None))
        self.assertEqual(os.listdir(self.path("held")), [])
        self.assertEqual(content(self.path("outside", "f")), b"kept")

    def test_a_link_inside_is_removed_and_never_followed_out_of_the_held_directory(self) -> None:
        tree(self.root, {"outside/f": b"kept", "outside/sub/g": b"kept", "held/r/1.json": b"1"})
        os.symlink(self.path("outside"), self.path("held", "r", "dir"))
        os.symlink(self.path("outside", "f"), self.path("held", "r", "file"))
        probe, _ = self.probe()
        self.assertEqual(probe.remove_dir_all_in(self.held(probe, "held"), "r"), Ok(None))
        self.assertEqual(os.listdir(self.path("held")), [])
        self.assertEqual(listing(self.path("outside")), ["f", "sub", "sub/g"])

    def test_a_link_on_the_way_is_refused_and_nothing_is_removed(self) -> None:
        tree(self.root, {"outside/r/f": b"kept"})
        os.mkdir(self.path("held"))
        os.symlink(self.path("outside"), self.path("held", "via"))
        probe, _ = self.probe()
        self.assertTrue(other(probe.remove_dir_all_in(self.held(probe, "held"), "via/r")))
        self.assertEqual(listing(self.path("outside")), ["r", "r/f"])

    def test_a_directory_inside_that_others_can_write_is_refused(self) -> None:
        tree(self.root, {"r/shared/f": b"theirs"})
        os.chmod(self.path("r", "shared"), 0o777)
        probe, _ = self.probe()
        self.assertTrue(other(probe.remove_dir_all_in(self.held(probe), "r")))
        self.assertEqual(content(self.path("r", "shared", "f")), b"theirs")

    def test_a_tree_deeper_than_the_walk_can_follow_is_other_not_an_exception(self) -> None:
        # CodeRabbit on #419: the walk recurses per level, so too deep a tree must come back as
        # an fs-error. Called on the host itself, with a low recursion limit, never the module.
        os.makedirs(self.path(*["d"] * 120))
        ports = PosixPorts(self.root)
        dir_ = ports.open_dir(self.root)
        self.assertIsInstance(dir_, Ok, dir_)
        limit = sys.getrecursionlimit()
        sys.setrecursionlimit(len(inspect.stack()) + 60)
        try:
            result = ports.remove_dir_all_in(dir_.value, "d")
        finally:
            sys.setrecursionlimit(limit)
        self.assertTrue(other(result), result)
        self.assertEqual(ports.open_handles(), 1)
        ports.close_dir(dir_.value)

    def test_a_file_is_other_and_nothing_there_is_not_found(self) -> None:
        open(self.path("f"), "wb").close()
        probe, _ = self.probe()
        dir_ = self.held(probe)
        self.assertTrue(other(probe.remove_dir_all_in(dir_, "f")))
        self.assertEqual(probe.remove_dir_all_in(dir_, "none").error.tag, "not-found")
        self.assertEqual(os.listdir(self.root), ["f"])

    def test_a_handle_opened_to_read_refuses_it(self) -> None:
        tree(self.root, {"r/f": b"kept"})
        probe, _ = self.probe()
        dir_ = probe.open_dir_to_read(self.root).value
        self.assertTrue(other(probe.remove_dir_all_in(dir_, "r")))
        self.assertEqual(listing(self.root), ["r", "r/f"])


class Recording(PosixPorts):
    """``PosixPorts`` that records each call of retention's three operations."""

    def __init__(self, cwd: str, **options: Any) -> None:
        super().__init__(cwd, home=os.path.join(cwd, "home"), **options)
        self.asked: List[str] = []

    def read_at_in(self, dir_: int, relative: str, window: Any) -> Any:
        self.asked.append("read_at_in")
        return super().read_at_in(dir_, relative, window)

    def rename_in(self, dir_: int, from_: str, to: str) -> Any:
        self.asked.append("rename_in")
        return super().rename_in(dir_, from_, to)

    def remove_dir_all_in(self, dir_: int, relative: str) -> Any:
        self.asked.append("remove_dir_all_in")
        return super().remove_dir_all_in(dir_, relative)


class RetentionTest(HostCase):
    """The core's retention through the module, on a real filesystem: a first run keeps
    everything, then a second keeps one."""

    def receipts(self) -> List[str]:
        return sorted(n for n in os.listdir(self.path(".parley-vous", "receipts")) if n.endswith(".jsonl"))

    def first_run(self, ports: Recording) -> Tuple[Probe, str]:
        probe, _ = self.probe(ports=ports)
        # The core checks both capabilities before it counts, so a host without one says so here.
        capable = ports.supports_rename_in() and ports.supports_remove_dir_all_in()
        seeded = "WithinCount { counted: 1 }" if capable else "NotPerformed(Unsupported)"
        self.assertEqual(probe.retain("tool", 100, False), Ok(seeded))
        [first] = self.receipts()
        ports.asked.clear()
        return probe, first

    @unittest.skipIf(NO_REPLACE_RENAME is None, "no-replace rename is needed: this C library has no no-replace rename")
    def test_a_live_run_deletes_the_older_receipt(self) -> None:
        ports = Recording(self.root)
        probe, first = self.first_run(ports)
        outcome = probe.retain("tool", 1, False)
        self.assertTrue(outcome.value.startswith("Deleted {"), outcome)
        self.assertNotIn(first, self.receipts())
        self.assertEqual(len(self.receipts()), 1)
        self.assertIn("rename_in", ports.asked)
        self.assertEqual([n for n in os.listdir(self.path(".parley-vous", "receipts")) if n.startswith(".retention")], [])
        self.assertEqual(ports.open_handles(), 0)

    @unittest.skipIf(NO_REPLACE_RENAME is None, "no-replace rename is needed: this C library has no no-replace rename")
    def test_a_dry_run_says_it_would_delete_it_and_leaves_it(self) -> None:
        ports = Recording(self.root)
        probe, first = self.first_run(ports)
        outcome = probe.retain("tool", 1, True)
        self.assertTrue(outcome.value.startswith("WouldDelete {"), outcome)
        self.assertIn(first, self.receipts())
        self.assertEqual(len(self.receipts()), 2)
        self.assertNotIn("rename_in", ports.asked)
        self.assertNotIn("remove_dir_all_in", ports.asked)

    def test_a_host_that_answers_false_to_either_query_has_no_retention_live_or_dry(self) -> None:
        for label, options in (("no rename", {"rename": None}), ("no contained removal", {"contained_removal": False})):
            for dry_run in (False, True):
                with self.subTest(label, dry_run=dry_run):
                    self.setUp()
                    ports = Recording(self.root, **options)
                    probe, first = self.first_run(ports)
                    self.assertEqual(probe.retain("tool", 1, dry_run), Ok("NotPerformed(Unsupported)"))
                    self.assertIn(first, self.receipts())
                    self.assertEqual(len(self.receipts()), 2)
                    self.assertEqual(ports.asked, [])
                    self.assertEqual(ports.open_handles(), 0)


DEADLINE_SECONDS = 5


class FifoTest(HostCase):
    """A FIFO swapped in where a file was looked at must be refused, never waited on: an open that
    blocks would hang the core's tree read until another process opened the other end."""

    def within_deadline(self, call: Callable[[], Any], release: Callable[[], None]) -> Any:
        """``call``'s result, or a failure when it has not returned by the deadline, after which
        ``release`` opens the FIFO's other end so the blocked call can end."""
        outcome: List[Any] = []
        worker = threading.Thread(target=lambda: outcome.append(call()), daemon=True)
        worker.start()
        worker.join(DEADLINE_SECONDS)
        if worker.is_alive():
            release()
            worker.join(DEADLINE_SECONDS)
            self.fail(f"the call was still blocked after {DEADLINE_SECONDS} s")
        return outcome[0]

    def release(self, flags: int) -> Callable[[], None]:
        def open_other_end() -> None:
            os.close(os.open(self.path("tree", "fifo"), flags | os.O_NONBLOCK))
        return open_other_end

    def setUp(self) -> None:
        super().setUp()
        os.mkdir(self.path("tree"))
        os.mkfifo(self.path("tree", "fifo"))

    def test_read_in_refuses_a_fifo_without_waiting_for_a_writer(self) -> None:
        probe, _ = self.probe()
        dir_ = probe.open_dir_to_read(self.path("tree")).value
        result = self.within_deadline(lambda: probe.read_in(dir_, "fifo"), self.release(os.O_RDWR))
        self.assertTrue(other(result), result)

    def test_append_in_refuses_a_fifo_without_waiting_for_a_reader(self) -> None:
        probe, _ = self.probe()
        dir_ = self.held(probe, "tree")
        result = self.within_deadline(lambda: probe.append_in(dir_, "fifo", b"x"), self.release(os.O_RDONLY))
        self.assertTrue(other(result), result)


def tree_digest(files: List[Tuple[str, bytes]]) -> str:
    """The tree digest by its definition in ``write::digest_tree``, for names with no secret and
    of ASCII only: SHA-256 over ``name NUL sha256(content) LF``, in the order of the names' components."""
    lines = b"".join(f"{name}\0{hashlib.sha256(content).hexdigest()}\n".encode()
                     for name, content in sorted(files, key=lambda f: f[0].split("/")))
    return hashlib.sha256(lines).hexdigest()


class DigestTreeTest(HostCase):
    def test_the_core_digests_a_tree_through_a_handle_and_closes_it(self) -> None:
        files = [("a.txt", b"one"), ("a/x", b"two"), ("b/c/d", b""), (".parley-vous", b"a file of that name")]
        for name, content in files:
            os.makedirs(os.path.dirname(self.path("tree", name)), exist_ok=True)
            with open(self.path("tree", name), "wb") as file:
                file.write(content)
        os.makedirs(self.path("tree", "b", ".parley-vous"))
        with open(self.path("tree", "b", ".parley-vous", "skipped"), "wb") as file:
            file.write(b"state")
        probe, ports = self.probe()
        self.assertEqual(probe.digest_tree(self.path("tree")), Ok(tree_digest(files)))
        self.assertEqual(len(ports.issued), 1)
        self.assertEqual(ports.open_handles(), 0)

    def test_a_link_inside_the_tree_leaves_it_without_a_digest(self) -> None:
        os.mkdir(self.path("tree"))
        with open(self.path("outside"), "wb") as file:
            file.write(b"credential")
        os.symlink(self.path("outside"), self.path("tree", "key"))
        probe, ports = self.probe()
        self.assertEqual(probe.digest_tree(self.path("tree")),
                         Err(FsError("other", "a symbolic link inside a tree")))
        self.assertEqual(ports.open_handles(), 0)

    def test_a_missing_tree_is_not_found(self) -> None:
        probe, _ = self.probe()
        self.assertEqual(probe.digest_tree(self.path("none")).error.tag, "not-found")

    def test_metadata_in_reports_a_directory_and_a_file(self) -> None:
        os.mkdir(self.path("d"))
        probe, _ = self.probe()
        dir_ = probe.open_dir_to_read(self.root).value
        found = probe.metadata_in(dir_, "d")
        self.assertEqual(found.value.metadata.kind, "directory")
        self.assertIsInstance(found.value.metadata, FileMetadata)


if __name__ == "__main__":
    unittest.main()
