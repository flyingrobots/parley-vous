// The known-answer values of docs/ARCHITECTURE.md's Tables 1h, 1i and 1j (flyingrobots/parley-vous#249),
// transcribed once for the Bun conformance test and the docs test, so the test that runs the module
// and the test that holds the tables to a source cannot disagree about a value. They are never
// computed by the stub host; the core builds the same values by Rust variant and field name.

export const WRITTEN = 0x1122334455667788n;

/** The `fs-error-kind` cases in Table 1g's order. */
export const FS_ERROR_NAMES = ["not-found", "already-exists", "short-write", "not-unicode", "invalid-path", "other"] as const;

/** Table 1i, `metadata`. */
export const FIXTURE_METADATA = {
  "/known/file": { kind: "file", len: 0x0102030405060708n, modified: -2n },
  "/known/directory": { kind: "directory", len: 0x1112131415161718n, modified: -3n },
  "/known/other": { kind: "other", len: 7n, modified: 9n },
} as const;

/** Table 1j, `known-metadata`. */
export const KNOWN_METADATA = {
  file: { kind: "file", len: 0x0a0b0c0d0e0f1011n, modified: -4n },
  directory: { kind: "directory", len: 0x2122232425262728n, modified: -5n },
  other: { kind: "other", len: 11n, modified: 13n },
} as const;

/** Table 1j, `known-entry-metadata`. */
export const KNOWN_ENTRY_METADATA = {
  file: { tag: "entry", metadata: { kind: "file", len: 0x4142434445464748n, modified: -8n } },
  link: { tag: "link", modified: -9n },
} as const;

/** Table 1i, the directory-handle rows. */
export const FIXTURE_OPEN_DIR = 0xf0000001;
export const FIXTURE_OPEN_DIR_TO_READ = 0xf0000002;
export const FIXTURE_HELD = 0x80000008;
export const FIXTURE_METADATA_IN = {
  file: { tag: "entry", metadata: { kind: "file", len: 0x3132333435363738n, modified: -6n } },
  link: { tag: "link", modified: -7n },
} as const;

/** Table 1i, `read-at-in`'s window. */
export const FIXTURE_READ_AT_IN = { offset: 0n, maxLen: 4 };

export const FIXTURE_READ_BYTES = [0, 1, 2, 255];
export const FIXTURE_LIST = ["a", "", "é"];
export const FIXTURE_CANONICAL = "/canonical/é";
export const FIXTURE_VAR_SET = "v — é";
export const FIXTURE_CURRENT_DIR = "/cwd/é";
export const FIXTURE_HOME_DIR = "/home/é";
export const FIXTURE_WALL = -9223372036854775807n;
export const FIXTURE_MONOTONIC = 18446744073709551614n;
export const FIXTURE_FILL = [1, 2, 3, 4];
export const KNOWN_VAR_SET = "known — é";
export const WINDOW = { offset: 0x0102030405060708n, maxLen: 0x80000001 };

const utf8 = new TextEncoder();

/** What `send-known` sends, in order (Table 1h), as the recording host sees each call. */
export const SENT: unknown[][] = [
  ["createDirAll", "/known/access/default", "default"],
  ["createDirAll", "/known/access/owner-only", "owner-only"],
  ["createNew", "/known/access/default", utf8.encode("default"), "default"],
  ["createNew", "/known/access/owner-only", utf8.encode("owner-only"), "owner-only"],
  ["append", "/known/if-absent/fail", utf8.encode("fail"), { tag: "fail" }],
  ["append", "/known/if-absent/create-default", utf8.encode("create-default"), { tag: "create", access: "default" }],
  ["append", "/known/if-absent/create-owner-only", utf8.encode("create-owner-only"), { tag: "create", access: "owner-only" }],
  ["hardLink", "/known/link/existing", "/known/link/new"],
  ["removeFile", "/known/remove/file"],
  ["removeDirAll", "/known/remove/dir-all"],
  ["write", "stdout", utf8.encode("stdout")],
  ["write", "stderr", utf8.encode("stderr")],
  ["readAt", "/known/window", WINDOW],
  ["fill", 33],
  ["openDir", "/known/open-dir"],
  ["openDirToRead", "/known/open-dir-to-read"],
  ["closeDir", 0x80000001],
  ["createNewIn", 0x80000002, "access/default", utf8.encode("default"), "default"],
  ["createNewIn", 0x80000002, "access/owner-only", utf8.encode("owner-only"), "owner-only"],
  ["appendIn", 0x80000003, "append-in", utf8.encode("append-in")],
  ["removeIn", 0x80000004, "remove-in"],
  ["metadataIn", 0x80000005, "metadata-in"],
  ["listDirIn", 0x80000006, "list-dir-in"],
  ["readIn", 0x80000007, "read-in"],
  ["readAtIn", 0x80000009, "read-at-in", WINDOW],
  ["renameIn", 0x8000000a, "rename-in/from", "rename-in/to"],
  ["removeDirAllIn", 0x8000000b, "remove-dir-all-in"],
];

const ERR = "/known/err/";

/**
 * What `expect-known` calls, in order, as the first two elements of each recorded call (Table 1i):
 * the operation and its first argument, and for a `-in` operation its `relative` as well. A core
 * that dropped a check, or asked a different question, changes this list.
 */
export const EXPECTED: unknown[][] = [
  ["metadata", "/known/file"],
  ["metadata", "/known/directory"],
  ["metadata", "/known/other"],
  ["read", "/known/bytes"],
  ...FS_ERROR_NAMES.map((name) => ["read", `${ERR}${name}`]),
  ["listDir", "/known/names"],
  ["canonicalize", "/known/canonical"],
  ...["createDirAll", "createNew", "append", "hardLink", "removeFile", "removeDirAll"].map((op) => [op, "/known/ok"]),
  ...["readAt", "metadata", "listDir", "canonicalize", "createDirAll", "createNew", "append", "hardLink", "removeDirAll"].map((op) => [op, `${ERR}short-write`]),
  ...FS_ERROR_NAMES.map((name) => ["removeFile", `${ERR}${name}`]),
  ["createsAnchored"],
  ["createsAnchored"],
  ["supportsRenameIn"],
  ["supportsRemoveDirAllIn"],
  ["openDir", "/known/handle"],
  ["openDirToRead", "/known/handle"],
  ["metadataIn", FIXTURE_HELD, "file"],
  ["metadataIn", FIXTURE_HELD, "link"],
  ["listDirIn", FIXTURE_HELD, "names"],
  ["readIn", FIXTURE_HELD, "bytes"],
  ["readAtIn", FIXTURE_HELD, "bytes"],
  ...["createNewIn", "appendIn", "removeIn", "removeDirAllIn"].map((op) => [op, FIXTURE_HELD, "ok"]),
  ["renameIn", FIXTURE_HELD, "ok"],
  ["openDir", `${ERR}short-write`],
  ["openDirToRead", `${ERR}short-write`],
  ...["metadataIn", "listDirIn", "readIn", "createNewIn", "appendIn", "removeIn", "readAtIn", "removeDirAllIn", "renameIn"].map((op) => [
    op,
    FIXTURE_HELD,
    "err/short-write",
  ]),
  ["var", "UNSET"],
  ["var", "SET"],
  ["var", "NOT-UNICODE"],
  ["var", "UNAVAILABLE"],
  ["currentDir"],
  ["currentDir"],
  ["currentDir"],
  ["homeDir"],
  ["homeDir"],
  ["homeDir"],
  ["homeDir"],
  ["write", "stdout"],
  ["write", "stderr"],
  ["wall"],
  ["monotonic"],
  ["fill", 4],
];

/**
 * The part of a recorded call EXPECTED lists: two elements, three for a `-in` operation (its
 * handle and its first name; `rename-in`'s first is its `from`).
 */
export function asked(call: unknown[]): unknown[] {
  return call.slice(0, String(call[0]).endsWith("In") ? 3 : 2);
}
