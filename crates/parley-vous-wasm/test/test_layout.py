"""The stub host's lifting and lowering against byte images from docs/ARCHITECTURE.md.

Table 1f (layouts) and Table 1g (codes), with no module: each value is lowered into a zeroed
memory through a fake allocator and compared byte for byte, then lifted back
(flyingrobots/parley-vous#249). The allocator starts at 1025, an odd address, so an allocation's
alignment shows in its pointer. The images are only as right as the tables; the Bun test
docs.test.ts holds the tables to the WIT.
"""

from __future__ import annotations

import unittest

import stub_host as h

Z8 = "00 00 00 00 00 00 00 00"


class FakeMemory:
    def __init__(self) -> None:
        self.data = bytearray(65536)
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

    def test_short_write_error_image(self) -> None:
        err = h.Err(h.FsError("short-write", "ab", 0x1122334455667788))
        h._lower_fs(self.mem, 0, err, lambda at, ok: None)
        self.assertEqual(self.fake.hex(0, 32),
                         "01 00 00 00 00 00 00 00 02 00 00 00 00 00 00 00 88 77 66 55 44 33 22 11 01 04 00 00 02 00 00 00")
        self.assertEqual(self.fake.hex(1025, 2), "61 62")
        self.assertEqual(h._lift_fs(self.mem, 0, lambda at: None), err)

    def test_each_fs_error_code(self) -> None:
        for tag, code in (("not-found", "00"), ("already-exists", "01"), ("not-unicode", "03"),
                          ("invalid-path", "04"), ("other", "05")):
            with self.subTest(tag):
                fake = FakeMemory()
                mem = h.GuestMemory(fake.read, fake.write, fake.realloc)
                h._lower_fs(mem, 0, h.Err(h.FsError(tag, "")), lambda at, ok: None)
                self.assertEqual(fake.hex(0, 24), f"01 00 00 00 00 00 00 00 {code} 00 00 00 00 00 00 00 {Z8}")
                self.assertEqual(h._lift_fs(mem, 0, lambda at: None), h.Err(h.FsError(tag, "")))

    def test_ok_bytes_image(self) -> None:
        h._lower_fs(self.mem, 0, h.Ok(b"\x01\x02\x03"), lambda at, ok: self.mem.set_pair(at, self.mem.put_bytes(ok)))
        self.assertEqual(self.fake.hex(0, 16), f"{Z8} 01 04 00 00 03 00 00 00")
        self.assertEqual(h._lift_fs(self.mem, 0, self.mem.bytes_at), h.Ok(b"\x01\x02\x03"))

    def test_metadata_image(self) -> None:
        metadata = h.FileMetadata("directory", 0x0102030405060708, -2)
        h._lower_fs(self.mem, 0, h.Ok(metadata), lambda at, ok: h._lower_metadata(self.mem, at, ok))
        self.assertEqual(self.fake.hex(0, 32),
                         f"{Z8} 01 00 00 00 00 00 00 00 08 07 06 05 04 03 02 01 fe ff ff ff ff ff ff ff")
        self.assertEqual(h._lift_fs(self.mem, 0, lambda at: h._lift_metadata(self.mem, at)), h.Ok(metadata))

    def test_entry_kind_codes(self) -> None:
        for kind, code in (("file", "00"), ("other", "02")):
            with self.subTest(kind):
                h._lower_metadata(self.mem, 8, h.FileMetadata(kind, 0, 0))
                self.assertEqual(self.fake.hex(8, 1), code)
                self.assertEqual(h._lift_metadata(self.mem, 8).kind, kind)

    def test_handle_image(self) -> None:
        h._lower_fs(self.mem, 0, h.Ok(0xF0000001), lambda at, ok: h._lower_handle(self.mem, at, ok))
        self.assertEqual(self.fake.hex(0, 12), f"{Z8} 01 00 00 f0")
        self.assertEqual(h._lift_fs(self.mem, 0, lambda at: h._lift_handle(self.mem, at)), h.Ok(0xF0000001))

    def test_a_handle_that_is_not_a_u32_is_refused_before_it_is_lowered(self) -> None:
        for handle in (1 << 32, -1):
            with self.subTest(handle):
                with self.assertRaisesRegex(ValueError, "not a u32"):
                    h._lower_handle(self.mem, 8, handle)
        self.assertEqual(self.fake.hex(8, 4), "00 00 00 00")

    def test_entry_metadata_entry_image(self) -> None:
        entry = h.Entry(h.FileMetadata("other", 0x0102030405060708, -2))
        h._lower_fs(self.mem, 0, h.Ok(entry), lambda at, ok: h._lower_entry_metadata(self.mem, at, ok))
        self.assertEqual(self.fake.hex(0, 40), f"{Z8} {Z8} 02 00 00 00 00 00 00 00 "
                                               "08 07 06 05 04 03 02 01 fe ff ff ff ff ff ff ff")
        self.assertEqual(h._lift_fs(self.mem, 0, lambda at: h._lift_entry_metadata(self.mem, at)), h.Ok(entry))

    def test_entry_metadata_link_image(self) -> None:
        h._lower_fs(self.mem, 0, h.Ok(h.Link(-7)), lambda at, ok: h._lower_entry_metadata(self.mem, at, ok))
        self.assertEqual(self.fake.hex(0, 24), f"{Z8} 01 00 00 00 00 00 00 00 f9 ff ff ff ff ff ff ff")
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
        self.assertEqual(self.fake.hex(0, 16), f"{Z8} 04 04 00 00 02 00 00 00")
        self.assertEqual(self.fake.hex(1028, 16), "14 04 00 00 01 00 00 00 15 04 00 00 02 00 00 00")
        self.assertEqual(self.fake.hex(1044, 3), "61 c3 a9")
        self.assertEqual(h._lift_fs(self.mem, 0, lambda at: h._lift_string_list(self.mem, at)), h.Ok(["a", "é"]))

    def test_env_error_images(self) -> None:
        for kind, code in (("not-unicode", "00"), ("unavailable", "01")):
            with self.subTest(kind):
                fake = FakeMemory()
                mem = h.GuestMemory(fake.read, fake.write, fake.realloc)
                h._lower_env(mem, 0, h.Err(h.EnvError(kind, "x")), lambda at, ok: None)
                self.assertEqual(fake.hex(0, 16), f"01 00 00 00 {code} 00 00 00 01 04 00 00 01 00 00 00")
                self.assertEqual(h._lift_env(mem, 0, lambda at: None), h.Err(h.EnvError(kind, "x")))

    def test_option_some_and_none_images(self) -> None:
        h._lower_env(self.mem, 0, h.Ok("v"), lambda at, ok: h._lower_option_string(self.mem, at, ok))
        self.assertEqual(self.fake.hex(0, 16), "00 00 00 00 01 00 00 00 01 04 00 00 01 00 00 00")
        self.assertEqual(h._lift_env(self.mem, 0, lambda at: h._lift_option_string(self.mem, at)), h.Ok("v"))
        fake = FakeMemory()
        mem = h.GuestMemory(fake.read, fake.write, fake.realloc)
        h._lower_env(mem, 0, h.Ok(None), lambda at, ok: h._lower_option_string(mem, at, ok))
        self.assertEqual(fake.hex(0, 8), "00 00 00 00 00 00 00 00")

    def test_ok_string_env_image(self) -> None:
        h._lower_env(self.mem, 0, h.Ok("abc"), lambda at, ok: self.mem.set_pair(at, self.mem.put_string(ok)))
        self.assertEqual(self.fake.hex(0, 12), "00 00 00 00 01 04 00 00 03 00 00 00")
        self.assertEqual(h._lift_env(self.mem, 0, self.mem.string_at), h.Ok("abc"))

    def test_refused_write_image(self) -> None:
        h._lower_string_error_result(self.mem, 0, h.Err("no"))
        self.assertEqual(self.fake.hex(0, 12), "01 00 00 00 01 04 00 00 02 00 00 00")

    def test_stream_error_lift(self) -> None:
        for stream, code in (("stdout", "00"), ("stderr", "01")):
            with self.subTest(stream):
                self.fake.put(1025, "6e 6f")
                self.fake.put(0, f"01 00 00 00 {code} 00 00 00 01 04 00 00 02 00 00 00")
                self.assertEqual(h._lift_stream_result(self.mem, 0), h.Err(h.StreamError(stream, "no")))


if __name__ == "__main__":
    unittest.main()
