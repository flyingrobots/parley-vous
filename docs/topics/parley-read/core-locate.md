# The core's reader: locating receipts

The Rust core works out where a working directory's receipts are, lists them, and reads them, through the filesystem and environment ports and without creating anything. This page is the reference for slice 2 of flyingrobots/parley-vous#223 (`crates/parley-vous-core/src/read/locate.rs`, with the state key, the two locations and path normalisation in `crates/parley-vous-core/src/location`, which the writer shares and `read` re-exports), and the ledger of how it matches the TypeScript reader's rows. The rules are spec §5 and §5.2; lines and quarantine are in [core-lines.md](core-lines.md).

## Where receipts are

A writer puts a receipt at `<cwd>/.parley-vous/receipts/<run>.jsonl`, or, when hygiene cannot be established there, at `<state base>/parley-vous/<key>/receipts/<run>.jsonl`, so a reader looks in both (spec §5). Table 1 says how the core derives each part.

| Part | Rule | Function |
| --- | --- | --- |
| Working directory | The stated `cwd` when there is one, else the environment's; relative and `..` are resolved by name before any port call. An absolute stated `cwd` asks nothing of the environment | `resolve_cwd` |
| Repo location | `<cwd>/.parley-vous/receipts` | `repo_receipt_dir` |
| State base | `XDG_STATE_HOME` when set, non-empty and absolute, else `<home>/.local/state`; when neither is to be had, or the environment cannot give one, no state location and a `receipt.state_base_unavailable` problem. When there is no home directory, that problem says `XDG_STATE_HOME` is not set, empty or not absolute | `state_receipt_dir` |
| Key | As spec §5 states it, step by step: the first 16 hex digits of the SHA-256 of the UTF-8 canonical path of the git worktree root (the nearest ancestor, by name, holding a `.git`, file or directory), or of the working directory outside git. The vectors are `conformance/locations/state-keys.jsonl` | `state_receipt_dir`, `digest::sha256_hex` |
| Files | The regular files named `*.jsonl` in each present directory, sorted by name, repo first; then the history segments the caller named, in the order named, each resolved against the stated `cwd` | `locate_receipt_files` |
| Reading | Each file through `read_receipt_file`; a file that cannot be read is in `unreadable` with where it was found, and the others are still read | `read_located` |

_Table 1. How the core locates and reads receipts. It holds only the ports' read operations, so it cannot create or change anything, and the tests compare the in-memory filesystem before and after._

A drill-down lists each location the same way, but inspects and reads only the entries named `<run>.jsonl` for the runs it names, matched against the listing and never joined from a run id ([core-drilldown.md](core-drilldown.md), "Resolving the runs named").

The repo location is under the *initial working directory*, as spec §5 says, not under the git root: a read made from a subdirectory of a repository looks in that subdirectory's `.parley-vous`, and in the state directory of the repository's root. Every function that takes a working directory takes an optional one (`None` is the environment's).

A location is `Present` when it is a directory, `Absent` when nothing is there or any component of its path is not a directory (the core asks the port about each component in turn, so a file named `.parley-vous` means nothing is there, as it does for the writer), and `Unknown` when the port could not say. An `Unknown` location also has an entry in the problems, so `Located::problems` is never empty when a location could not be read.

## Reading the faults

Faults are data, in four places, and a caller that wants every fault looks in all four. Table 2 lists them. A file that is missing from the reads because it failed is in `unreadable`, and its run is in that defect, so a bundle builder that groups by run must take the runs of `unreadable` into account and not only those of `reads`.

| Where | What it holds |
| --- | --- |
| `Placed::problems` and `Located::problems` | A state base that cannot be had (`receipt.state_base_unavailable`), a directory that cannot be listed or inspected (`receipt.location_unreadable`), a file that cannot be inspected (`receipt.unreadable`), a history name that cannot be resolved (`history.unreadable`). Not empty means `files` may be incomplete |
| `ReceiptLocation::presence` | `Unknown(FsError)`, which repeats a problem of the location |
| `Loaded::unreadable` | `(Where, ReadError::Unreadable)` for each file the port could not read: the defect, with the run its name names, and the port's own error. `ReadError::Path` and `NoCurrentDir` cannot come from `read_located`, whose paths are already normalised |
| `Loaded::reads[..].1.defects` | The quarantined and held-back lines of each file read (core-lines.md) |

_Table 2. Where a fault is. Nothing is thrown for a fault of one location, file or name; only a working directory that cannot be had ends a call, because nothing can be located without it._

The port's error message may name a path, so it is not in a defect's text, and the `FsError` in `Presence::Unknown` and in `Unreadable` has to be redacted (spec §5.3) before it is shown.

## What the ports must do

An adapter's filesystem has to give the core what the tests' in-memory one gives: `metadata`, `list_dir` and `read_at` follow symbolic links (a link to a file is read as a receipt); `metadata` of a component that does not exist is `NotFound`, and the core never asks through a file; `list_dir` names every entry and fails as a whole when a name is not UTF-8; `canonicalize` resolves every link, and when it fails the root keeps its text; every path the core passes is normalised. The environment gives `XDG_STATE_HOME` by name, the home directory, and the working directory when a relative path needs it.

## The trust boundary

A link in a receipts directory named `x.jsonl` is read through, as the port says paths are, and a line of its target that is not a record is a defect that holds its bytes (`Defect::raw`). A repository can therefore make the reader read a file the user can read. The core does not refuse links, and it reads only the two locations and the segments a caller names; a later slice or an adapter that shows `Defect::raw` shows the bytes of that file, so it must not print raw bytes without deciding to. The TypeScript reader follows links the same way.

## What a list can hold

A named history segment may name a file that is also in a receipt directory: it then appears twice, once as a receipt and once as a history file, and deduplicating `(run, seq)` is the bundles' (slice 3). A file named exactly `.jsonl` is a receipt with no run in its name, as in the TypeScript reader. A history name is not checked to exist: reading it reports `history.unreadable`.

## Where the core is not the TypeScript reader

The core gives the TypeScript reader's result for every row of Table 4 except in the cases of Table 3, each with its reason.

| Case | TypeScript reader | Core | Whose |
| --- | --- | --- | --- |
| A named history segment with a stated cwd | Resolved against the process's working directory (`load.ts`) | Against the stated cwd | The TypeScript reader's; repaired in the same pull request |
| A directory that cannot be listed | Throws out of `loadReceipts` | A `receipt.location_unreadable` problem; the other location is still read | The TypeScript reader's: a throw loses every other bundle |
| A location whose directory cannot be inspected (permission) | `present: false` | `Presence::Unknown` and a problem | A difference of design: failed is not absent |
| A symbolic link loop named `x.jsonl`, or a `.jsonl` entry in a directory that can be listed but not searched | Skipped without a word | A `receipt.unreadable` problem naming the file | A difference of design: a file that cannot be inspected is not a file that is not a receipt |
| No home directory and no usable `XDG_STATE_HOME`, or a state base the environment cannot give | Cannot happen | No state location and a `receipt.state_base_unavailable` problem; the repo location is still read | The ports' and the owner's ruling: never silently no location |
| File names sorted | By UTF-16 code unit | By byte (UTF-8), which is code point order | Differs only for names with characters above U+FFFF beside characters from U+E000 to U+FFFF; the core's order is the same on every host |

_Table 3. Where the core differs from the TypeScript reader's locating, each with whose defect or choice it is._

An error probing for `.git`, or canonicalizing the root, is treated as the TypeScript writer treats it (no `.git` there; the root keeps its own text), so reader and writer key alike. Whether the core writer (flyingrobots/parley-vous#222) does the same is that slice's to say; the key must be one.

## Test plan rows and the core's tests

Table 4 maps each row of this rule area to the core test. The tests are in `crates/parley-vous-core/tests/read_locate.rs` and `digest.rs`, and read through `MemoryFilesystem` and `MemoryEnvironment`, with failure injection.

| Row or case | Core test |
| --- | --- |
| RD-1a | `rd_1a_…`: two absent locations, repo first, nothing created |
| RD-1b | `rd_1b_…` and the XDG, git-root and symlink tests: the state key as the TypeScript writer's `stateReceiptDir` gives it, with golden values |
| RD-1c | `rd_1c_…`, and `a_location_the_port_cannot_inspect_is_unknown_not_absent` |
| RD-2a, RD-2c, RD-2d | `rd_2a_…` (three receipts, repo then state, sorted though the port lists them in descending order), `rd_2c_…` (a `notes.txt`, a `.bak`, a directory, a pipe and a dangling link are ignored, a link to a file is not), `rd_2d_…` |
| RD-2e | `rd_2e_…`: one receipt that cannot be read beside a good one |
| RD-15f (part, finished by 6) | `rd_15f_…`: the working directory a read is made against is reported (`Located::cwd`). The recorded query that carries it and validates is slice 6's |
| RD-23i (part, finished by 3), RD-23k (part, finished by 3 and 6) | `rd_23i_…`, `rd_23k_…`: named segments are located and read after the receipts, in the order named, and one that cannot be opened is `history.unreadable`. The opening line marked `projected` and the load's projection note are slice 3's |
| `locate.ts:40` `repoReceiptDir(cwd)`, `load.ts` history path, normalised paths | `the_repo_dir_is_under_…`, `the_history_file_a_caller_names_is_resolved_against_the_stated_cwd_…`, and every read through the in-memory filesystem, which refuses a path that is not normalised; `digest.rs` for SHA-256 (ten lengths of one byte around the padding boundaries and two lengths of an input that does not repeat, against `hashlib`) and `location_vectors.rs` for the key vectors |

_Table 4. The rows this slice covers and the core tests behind them. RD-2b and the per-bundle location are slice 3's._
