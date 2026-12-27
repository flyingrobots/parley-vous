"""The stub host's lifting and lowering against byte images from docs/ARCHITECTURE.md.

Table 1f (layouts) and Table 1g (codes), with no module: each value is lowered into memory
filled with a nonzero sentinel (0xa5) through a fake allocator and compared byte for byte
(with ``xx`` wildcards for padding), then lifted back (flyingrobots/parley-vous#249, #471).
Filling with 0xa5 makes an omitted zero write (discriminant 0, code 0, non-short-write written)
fail instead of reading zeroed memory. The allocator starts at 1025, an odd address, so an
allocation's alignment shows in its pointer. The images are only as right as the tables; the Bun
test docs.test.ts holds the tables to the WIT.
"""

from __future__ import annotations

import unittest

import stub_host as h

SENTINEL = b"\xa5"
P3 = "xx xx xx"
P7 = "xx xx xx xx xx xx xx"
Z8 = "00 00 00 00 00 00 00 00"


class FakeMemory:
    def __init__(self) -> None:
        self.data = bytearray(SENTINEL * 65536)
        self.next = 1025

    def read(self, at: int, length: int) -> bytes:
        return bytes(self.data[at:at + length])

    def write(self, at: int, data: bytes) -> None:
        self.data[at:at + len(data)] = data

    def realloc(self, align: int, size: int) -> int:
        ptr = -(-self.next // align) * align
        self.next = ptr + size
        return ptr

    def hex(self, at: int, length: int) -> str:
        return " ".join(f"{b:02x}" for b in self.data[at:at + length])

    def put(self, at: int, image: str) -> None:
        self.write(at, bytes(int(b, 16) for b in image.split()))


class LayoutTest(unittest.TestCase):
    def setUp(self) -> None:
        self.fake = FakeMemory()
        self.mem = h.GuestMemory(self.fake.read, self.fake.write, self.fake.realloc)

    def test_code_tables_list_cases_in_wit_order(self) -> None:
        self.assertEqual(h.STREAM_NAMES, ("stdout", "stderr"))
        self.assertEqual(h.ACCESSES, ("default", "owner-only"))
        self.assertEqual(h.ENTRY_KINDS, ("file", "directory", "other"))
        self.assertEqual(h.FS_ERROR_TAGS, ("not-found", "already-exists", "short-write", "not-unicode", "invalid-path", "other"))
        self.assertEqual(h.ENV_ERROR_KINDS, ("not-unicode", "unavailable"))
        self.assertEqual(h.ENTRY_METADATA_TAGS, ("entry", "link"))

    def test_if_absent_codes(self) -> None:
        self.assertEqual(h._if_absent(0, 0), h.IfAbsent("fail"))
        self.assertEqual(h._if_absent(1, 0), h.IfAbsent("create", "default"))
        self.assertEqual(h._if_absent(1, 1), h.IfAbsent("create", "owner-only"))

    def test_if_absent_rejects_out_of_range_access_codes(self) -> None:
        for payload in (-2, -1, 2, 255, True, False):
            with self.subTest(payload=payload):
                with self.assertRaisesRegex(ValueError, "not an access code"):
                    h._if_absent(1, payload)

    def test_case_accepts_every_valid_code_and_rejects_out_of_range(self) -> None:
        tables = (
            ("stream", h.STREAM_NAMES),
            ("access", h.ACCESSES),
            ("entry-kind", h.ENTRY_KINDS),
            ("fs-error", h.FS_ERROR_TAGS),
            ("env-error", h.ENV_ERROR_KINDS),
            ("entry-metadata", h.ENTRY_METADATA_TAGS),
        )
        for what, table in tables:
            for index, expected in enumerate(table):
                with self.subTest(what=what, index=index):
                    self.assertEqual(h._case(table, index, what), expected)
            for bad in (-len(table), -1, len(table), len(table) + 1, True, False):
                with self.subTest(what=what, bad=bad):
                    with self.assertRaisesRegex(ValueError, f"not an? {what} code"):
                        h._case(table, bad, what)

    def test_lift_decoders_reject_out_of_range_enum_codes(self) -> None:
        self.fake.put(0, "01 00 00 00 00 00 00 00 06 00 00 00")
        with self.assertRaisesRegex(ValueError, "not a fs-error code"):
            h._lift_fs(self.mem, 0, lambda at: None)

        self.fake.put(0, "01 00 00 00 02 00 00 00")
        with self.assertRaisesRegex(ValueError, "not an env-error code"):
            h._lift_env(self.mem, 0, lambda at: None)

        self.fake.put(8, "02")
        with self.assertRaisesRegex(ValueError, "not an entry-metadata code"):
            h._lift_entry_metadata(self.mem, 8)

        self.fake.put(0, "01 00 00 00 02 00 00 00")
        with self.assertRaisesRegex(ValueError, "not a stream code"):
            h._lift_stream_result(self.mem, 0)

        self.fake.put(8, "03" + " 00" * 23)
        with self.assertRaisesRegex(ValueError, "not an entry-kind code"):
            h._lift_metadata(self.mem, 8)

    def test_import_callbacks_reject_out_of_range_enum_codes_and_map_valid_ones(self) -> None:
        class FakeLinker:
            def __init__(self) -> None:
                self.funcs = {}

            def define_func(self, module: str, name: str, _func_type: object, fn: object) -> None:
                self.funcs[(module, name)] = fn

        class RecordingPorts:
            def __init__(self) -> None:
                self.calls = []

            def write(self, stream: str, data: bytes) -> h.Ok:
                self.calls.append(("write", stream))
                return h.Ok(None)

            def create_dir_all(self, path: str, access: str) -> h.Ok:
                self.calls.append(("create_dir_all", access))
                return h.Ok(None)

            def create_new(self, path: str, data: bytes, access: str) -> h.Ok:
                self.calls.append(("create_new", access))
                return h.Ok(None)

            def append(self, path: str, data: bytes, if_absent: h.IfAbsent) -> h.Ok:
                self.calls.append(("append", if_absent))
                return h.Ok(None)

            def create_new_in(self, dir_: int, path: str, data: bytes, access: str) -> h.Ok:
                self.calls.append(("create_new_in", access))
                return h.Ok(None)

        linker = FakeLinker()
        ports = RecordingPorts()
        h._define_imports(linker, self.mem, ports)
        fs = h.PREFIX + "filesystem"
        streams = h.PREFIX + "streams"

        # Valid enum codes map identically.
        linker.funcs[(streams, "write")](0, 0, 0, 0)
        linker.funcs[(streams, "write")](1, 0, 0, 0)
        linker.funcs[(fs, "create-dir-all")](0, 0, 0, 0)
        linker.funcs[(fs, "create-dir-all")](0, 0, 1, 0)
        linker.funcs[(fs, "create-new")](0, 0, 0, 0, 0, 0)
        linker.funcs[(fs, "create-new")](0, 0, 0, 0, 1, 0)
        linker.funcs[(fs, "append")](0, 0, 0, 0, 1, 0, 0)
        linker.funcs[(fs, "append")](0, 0, 0, 0, 1, 1, 0)
        linker.funcs[(fs, "create-new-in")](1, 0, 0, 0, 0, 0, 0)
        linker.funcs[(fs, "create-new-in")](1, 0, 0, 0, 0, 1, 0)
        self.assertEqual(ports.calls, [
            ("write", "stdout"),
            ("write", "stderr"),
            ("create_dir_all", "default"),
            ("create_dir_all", "owner-only"),
            ("create_new", "default"),
            ("create_new", "owner-only"),
            ("append", h.IfAbsent("create", "default")),
            ("append", h.IfAbsent("create", "owner-only")),
            ("create_new_in", "default"),
            ("create_new_in", "owner-only"),
        ])

        ports.calls.clear()
        for bad in (-2, -1, 2):
            with self.subTest(bad=bad):
                with self.assertRaisesRegex(ValueError, "not a stream code"):
                    linker.funcs[(streams, "write")](bad, 0, 0, 0)
                with self.assertRaisesRegex(ValueError, "not an access code"):
                    linker.funcs[(fs, "create-dir-all")](0, 0, bad, 0)
                with self.assertRaisesRegex(ValueError, "not an access code"):
                    linker.funcs[(fs, "create-new")](0, 0, 0, 0, bad, 0)
                with self.assertRaisesRegex(ValueError, "not an access code"):
                    linker.funcs[(fs, "append")](0, 0, 0, 0, 1, bad, 0)
                with self.assertRaisesRegex(ValueError, "not an access code"):
                    linker.funcs[(fs, "create-new-in")](1, 0, 0, 0, 0, bad, 0)
        self.assertEqual(ports.calls, [])

    def assert_image(self, fake: FakeMemory, at: int, expected: str) -> None:
        wanted = expected.split()
        actual = fake.hex(at, len(wanted)).split()
        masked = ["xx" if w == "xx" else a for a, w in zip(actual, wanted)]
        self.assertEqual(" ".join(masked), expected)

    def test_short_write_error_image(self) -> None:
        err = h.Err(h.FsError("short-write", "ab", 0x1122334455667788))
        h._lower_fs(self.mem, 0, err, lambda at, ok: None)
        self.assert_image(self.fake, 0,
                          f"01 {P7} 02 {P7} 88 77 66 55 44 33 22 11 01 04 00 00 02 00 00 00")
        self.assert_image(self.fake, 1025, "61 62")
        self.assertEqual(h._lift_fs(self.mem, 0, lambda at: None), err)

    def test_each_fs_error_code(self) -> None:
        for tag, code in (("not-found", "00"), ("already-exists", "01"), ("not-unicode", "03"),
                          ("invalid-path", "04"), ("other", "05")):
            with self.subTest(tag):
                fake = FakeMemory()
                mem = h.GuestMemory(fake.read, fake.write, fake.realloc)
                h._lower_fs(mem, 0, h.Err(h.FsError(tag, "")), lambda at, ok: None)
                self.assert_image(fake, 0, f"01 {P7} {code} {P7} {Z8}")
                self.assertEqual(h._lift_fs(mem, 0, lambda at: None), h.Err(h.FsError(tag, "")))

    def test_ok_bytes_image(self) -> None:
        h._lower_fs(self.mem, 0, h.Ok(b"\x01\x02\x03"), lambda at, ok: self.mem.set_pair(at, self.mem.put_bytes(ok)))
        self.assert_image(self.fake, 0, f"00 {P7} 01 04 00 00 03 00 00 00")
        self.assert_image(self.fake, 1025, "01 02 03")
        self.assertEqual(h._lift_fs(self.mem, 0, self.mem.bytes_at), h.Ok(b"\x01\x02\x03"))

    def test_metadata_image(self) -> None:
        metadata = h.FileMetadata("directory", 0x0102030405060708, -2)
        h._lower_fs(self.mem, 0, h.Ok(metadata), lambda at, ok: h._lower_metadata(self.mem, at, ok))
        self.assert_image(self.fake, 0,
                          f"00 {P7} 01 {P7} 08 07 06 05 04 03 02 01 fe ff ff ff ff ff ff ff")
        self.assertEqual(h._lift_fs(self.mem, 0, lambda at: h._lift_metadata(self.mem, at)), h.Ok(metadata))

    def test_entry_kind_codes(self) -> None:
        for kind, code in (("file", "00"), ("other", "02")):
            with self.subTest(kind):
                h._lower_metadata(self.mem, 8, h.FileMetadata(kind, 0, 0))
                self.assert_image(self.fake, 8, code)
                self.assertEqual(h._lift_metadata(self.mem, 8).kind, kind)

    def test_handle_image(self) -> None:
        h._lower_fs(self.mem, 0, h.Ok(0xF0000001), lambda at, ok: h._lower_handle(self.mem, at, ok))
        self.assert_image(self.fake, 0, f"00 {P7} 01 00 00 f0")
        self.assertEqual(h._lift_fs(self.mem, 0, lambda at: h._lift_handle(self.mem, at)), h.Ok(0xF0000001))

    def test_a_handle_that_is_not_a_u32_is_refused_before_it_is_lowered(self) -> None:
        for handle in (1 << 32, -1):
            with self.subTest(handle):
                with self.assertRaisesRegex(ValueError, "not a u32"):
                    h._lower_handle(self.mem, 8, handle)
        self.assert_image(self.fake, 8, "a5 a5 a5 a5")

    def test_entry_metadata_entry_image(self) -> None:
        entry = h.Entry(h.FileMetadata("other", 0x0102030405060708, -2))
        h._lower_fs(self.mem, 0, h.Ok(entry), lambda at, ok: h._lower_entry_metadata(self.mem, at, ok))
        self.assert_image(self.fake, 0, f"00 {P7} 00 {P7} 02 {P7} "
                                        "08 07 06 05 04 03 02 01 fe ff ff ff ff ff ff ff")
        self.assertEqual(h._lift_fs(self.mem, 0, lambda at: h._lift_entry_metadata(self.mem, at)), h.Ok(entry))

    def test_entry_metadata_link_image(self) -> None:
        h._lower_fs(self.mem, 0, h.Ok(h.Link(-7)), lambda at, ok: h._lower_entry_metadata(self.mem, at, ok))
        self.assert_image(self.fake, 0, f"00 {P7} 01 {P7} f9 ff ff ff ff ff ff ff")
        self.assertEqual(h._lift_fs(self.mem, 0, lambda at: h._lift_entry_metadata(self.mem, at)), h.Ok(h.Link(-7)))

    def test_placed_result_lift(self) -> None:
        self.fake.put(1025, "2f 72")
        self.fake.put(0, "00 00 00 00 01 04 00 00 02 00 00 00 01 00 00 00")
        self.assertEqual(h._lift_placed_result(self.mem, 0), h.Ok(h.Placed("/r", True)))
        self.fake.put(12, "00")
        self.assertEqual(h._lift_placed_result(self.mem, 0), h.Ok(h.Placed("/r", False)))
        self.fake.put(0, "01 00 00 00 01 04 00 00 02 00 00 00")
        self.assertEqual(h._lift_placed_result(self.mem, 0), h.Err("/r"))

    def test_string_result_lift(self) -> None:
        # result<string, string>, 12 bytes, align 4: the ok string and the err string both at 4.
        self.fake.put(1025, "6f 6b")
        self.fake.put(0, "00 00 00 00 01 04 00 00 02 00 00 00")
        self.assertEqual(h._lift_string_result(self.mem, 0), h.Ok("ok"))
        self.fake.put(0, "01")
        self.assertEqual(h._lift_string_result(self.mem, 0), h.Err("ok"))

    def test_string_list_image(self) -> None:
        h._lower_fs(self.mem, 0, h.Ok(["a", "é"]), lambda at, ok: self.mem.set_pair(at, self.mem.put_string_list(ok)))
        self.assert_image(self.fake, 0, f"00 {P7} 04 04 00 00 02 00 00 00")
        self.assert_image(self.fake, 1028, "14 04 00 00 01 00 00 00 15 04 00 00 02 00 00 00")
        self.assert_image(self.fake, 1044, "61 c3 a9")
        self.assertEqual(h._lift_fs(self.mem, 0, lambda at: h._lift_string_list(self.mem, at)), h.Ok(["a", "é"]))

    def test_env_error_images(self) -> None:
        for kind, code in (("not-unicode", "00"), ("unavailable", "01")):
            with self.subTest(kind):
                fake = FakeMemory()
                mem = h.GuestMemory(fake.read, fake.write, fake.realloc)
                h._lower_env(mem, 0, h.Err(h.EnvError(kind, "x")), lambda at, ok: None)
                self.assert_image(fake, 0, f"01 {P3} {code} {P3} 01 04 00 00 01 00 00 00")
                self.assertEqual(h._lift_env(mem, 0, lambda at: None), h.Err(h.EnvError(kind, "x")))

    def test_option_some_and_none_images(self) -> None:
        h._lower_env(self.mem, 0, h.Ok("v"), lambda at, ok: h._lower_option_string(self.mem, at, ok))
        self.assert_image(self.fake, 0, f"00 {P3} 01 {P3} 01 04 00 00 01 00 00 00")
        self.assertEqual(h._lift_env(self.mem, 0, lambda at: h._lift_option_string(self.mem, at)), h.Ok("v"))
        fake = FakeMemory()
        mem = h.GuestMemory(fake.read, fake.write, fake.realloc)
        h._lower_env(mem, 0, h.Ok(None), lambda at, ok: h._lower_option_string(mem, at, ok))
        self.assert_image(fake, 0, f"00 {P3} 00 {P3}")

    def test_ok_string_env_image(self) -> None:
        h._lower_env(self.mem, 0, h.Ok("abc"), lambda at, ok: self.mem.set_pair(at, self.mem.put_string(ok)))
        self.assert_image(self.fake, 0, f"00 {P3} 01 04 00 00 03 00 00 00")
        self.assertEqual(h._lift_env(self.mem, 0, self.mem.string_at), h.Ok("abc"))

    def test_refused_write_image(self) -> None:
        h._lower_string_error_result(self.mem, 0, h.Err("no"))
        self.assert_image(self.fake, 0, f"01 {P3} 01 04 00 00 02 00 00 00")

    def test_ok_write_image(self) -> None:
        h._lower_string_error_result(self.mem, 0, h.Ok(None))
        self.assert_image(self.fake, 0, "00")

    def test_omitted_zero_writes_are_caught_by_the_nonzero_sentinel(self) -> None:
        with self.assertRaises(AssertionError):
            self.assert_image(self.fake, 0, "00")
        self.fake.put(0, "00")
        self.assert_image(self.fake, 0, f"00 {P3}")

    def test_stream_error_lift(self) -> None:
        for stream, code in (("stdout", "00"), ("stderr", "01")):
            with self.subTest(stream):
                self.fake.put(1025, "6e 6f")
                self.fake.put(0, f"01 00 00 00 {code} 00 00 00 01 04 00 00 02 00 00 00")
                self.assertEqual(h._lift_stream_result(self.mem, 0), h.Err(h.StreamError(stream, "no")))


if __name__ == "__main__":
    unittest.main()
