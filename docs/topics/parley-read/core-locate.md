# The core's reader: locating receipts

The Rust core works out where a working directory's receipts are, lists them, and reads them, through the filesystem and environment ports and without creating anything. This page is the reference for slice 2 of flyingrobots/parley-vous#223 (`crates/parley-vous-core/src/read/locate.rs`), and the ledger of how it matches the TypeScript reader's rows. The rules are spec §5 and §5.2; lines and quarantine are in [core-lines.md](core-lines.md).

## Where receipts are

A writer puts a receipt at `<cwd>/.parley-vous/receipts/<run>.jsonl`, or, when hygiene cannot be established there, at `<state base>/parley-vous/<key>/receipts/<run>.jsonl`, so a reader looks in both (spec §5). Table 1 says how the core derives each part.

| Part | Rule | Function |
| --- | --- | --- |
| Working directory | The stated `cwd` when there is one, else the environment's; relative and `..` are resolved by name before any port call. An absolute stated `cwd` asks nothing of the environment | `resolve_cwd` |
| Repo location | `<cwd>/.parley-vous/receipts` | `repo_receipt_dir` |
| State base | `XDG_STATE_HOME` when set, non-empty and absolute, else `<home>/.local/state`; none when neither is to be had | `state_receipt_dir` |
| Key | First 16 hex digits of the SHA-256 of the canonical path of the git worktree root (the nearest ancestor holding a `.git`, file or directory), or of the working directory outside git | `state_receipt_dir`, `digest::sha256_hex` |
| Files | The regular files named `*.jsonl` in each present directory, sorted by name, repo first; then the history segments the caller named, in the order named, each resolved against the stated `cwd` | `locate_receipt_files` |
| Reading | Each file through `read_receipt_file`; a file that cannot be read is in `unreadable`, and the others are still read | `read_located` |

_Table 1. How the core locates and reads receipts. It holds only the ports' read operations, so it cannot create or change anything, and the tests compare the in-memory filesystem before and after._

A location is `Present` when it is a directory, `Absent` when nothing is there or what is there is not a directory (the writer never needed it, which is not an error), and `Unknown` when the port could not say. A directory that cannot be listed, or a file that cannot be inspected, is a defect in `Located::problems` (`receipt.location_unreadable`, or `receipt.unreadable` for a file) and does not hide the other location, so an empty list is never mistaken for an empty directory. A path through something that is not a directory is refused by the port as `Other`, so it is `Unknown`, not `Absent`.

## Where the core is not the TypeScript reader

The core gives the TypeScript reader's result for every row of Table 3 except in the cases of Table 2, each with its reason.

| Case | TypeScript reader | Core | Whose |
| --- | --- | --- | --- |
| A named history segment with a stated cwd | Resolved against the process's working directory (`load.ts`) | Against the stated cwd | The TypeScript reader's; repaired in the same pull request |
| A directory that cannot be listed | Throws out of `loadReceipts` | A `receipt.location_unreadable` problem; the other location is still read | The TypeScript reader's: a throw loses every other bundle |
| A location whose directory cannot be inspected (permission) | `present: false` | `Presence::Unknown` and a problem | A difference of design: failed is not absent |
| No home directory and no usable `XDG_STATE_HOME` | `os.homedir()` always answers | No state location | The port can answer "none" |
| `XDG_STATE_HOME` or the home directory not UTF-8 | Cannot happen: strings | `LocateError::Env` | The ports' |
| File names sorted | By UTF-16 code unit | By byte (UTF-8), which is code point order | Differs only for names with characters above U+FFFF beside characters from U+E000 to U+FFFF; the core's order is the same on every host |

_Table 2. Where the core differs from the TypeScript reader's locating, each with whose defect or choice it is._

An error probing for `.git`, or canonicalizing the root, is treated as the TypeScript writer treats it (no `.git` there; the root keeps its own text), so reader and writer key alike. Whether the core writer (flyingrobots/parley-vous#222) does the same is that slice's to say; the key must be one.

## Test plan rows and the core's tests

Table 3 maps each row of this rule area to the core test. The tests are in `crates/parley-vous-core/tests/read_locate.rs` and `digest.rs`, and read through `MemoryFilesystem` and `MemoryEnvironment`, with failure injection.

| Row or case | Core test |
| --- | --- |
| RD-1a | `rd_1a_…`: two absent locations, repo first, nothing created |
| RD-1b | `rd_1b_…` and the XDG, git-root and symlink tests: the state key as the TypeScript writer's `stateReceiptDir` gives it, with golden values |
| RD-1c | `rd_1c_…`, and `a_location_the_port_cannot_inspect_is_unknown_not_absent` |
| RD-2a, RD-2c, RD-2d | `rd_2a_…` (three receipts, repo then state, sorted though the port lists them in descending order), `rd_2c_…` (a `notes.txt`, a `.bak`, a directory, a pipe and a dangling link are ignored, a link to a file is not), `rd_2d_…` |
| RD-2e | `rd_2e_…`: one receipt that cannot be read beside a good one |
| RD-15f | `rd_15f_…`: the working directory a read is made against is reported (`Located::cwd`) |
| RD-23i, RD-23k | `rd_23i_…`, `rd_23k_…`: named segments read after the receipts, one that cannot be opened is `history.unreadable` |
| `locate.ts:40` `repoReceiptDir(cwd)`, `load.ts` history path, normalised paths | `the_repo_dir_is_under_…`, `the_history_file_a_caller_names_is_resolved_against_the_stated_cwd_…`, and every read through the in-memory filesystem, which refuses a path that is not normalised; `digest.rs` for SHA-256 |

_Table 3. The rows this slice covers and the core tests behind them. RD-2b and the per-bundle location are slice 3's._
