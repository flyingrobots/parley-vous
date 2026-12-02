# Conformance data

Language-agnostic cases that every implementation of the specification runs. A topic is a directory,
and a case file holds data only: no code and no language-specific field. A runner is a thin program
in each package that reads the file, applies each case to that package's own code and compares the
verdict; the file is the single source of what is right. flyingrobots/parley-vous#226 adds a Bats
suite that runs the same files from the shell. Until then the Rust and TypeScript tests below read
the files directly.

| Topic | File | What it holds |
| --- | --- | --- |
| `numbers` | [`numbers/cases.jsonl`](numbers/README.md) | JSON numbers and the exact text a writer emits for them |
| `numbers` | `numbers/integers.json` | The spelling of an integer field on a line (spec §1.5), below |

## `numbers/integers.json`: integer spelling

The normative examples of spec §1.5, rule 1: which texts are an integer in an integer field of a
line, and which are not. A JSON array of objects. Every value is a string or a boolean, so reading
the file with an ordinary JSON parser loses nothing.

| Field | Meaning |
| --- | --- |
| `name` | The case's name; unique |
| `field` | `end.t` (an integer from 0 to 2^53-1) or `end.status` (an integer from 0 to 255), a field of the `parley-vous.end` 1.0.0 line |
| `text` | The characters written after the field's colon on a line, exactly. Some are not JSON at all (`01`, `+1`); such a line is invalid |
| `valid` | Whether a line with this text in this field is valid |
| `value` | When valid, the integer as a decimal string |

A text is a valid integer when it is `0` or an optional `-` and digits with no leading zero, with no
fraction and no exponent, and its value is within the field's `minimum` and `maximum`. `-0` is not
valid. To run a case, put `text` in `field` of an `end` line, read the line, and compare.

| Consumer | Where | What it requires |
| --- | --- | --- |
| The Rust core | `crates/parley-vous-core/tests/integer_vectors.rs` | `messages::from_line` of a real `end` line accepts every valid case with its exact value and refuses every wrongly spelt one; the cases it reads although they are out of range only are pinned by name |
| The TypeScript reader | `packages/parley-vous/test/read/integer-vectors.test.ts` | Ajv with the shipped schema, and the spelling rule, agree with `valid`; the cases the reader's validator alone accepts although the spec forbids them are pinned by name |
| Python | none | `parley-emit-py` writes lines and never reads an integer field of a line, so it has nothing to run this file against |

`scripts/integer-vectors.test.ts` checks the file's form and that every consumer names it.
