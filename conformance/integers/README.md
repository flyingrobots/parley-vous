# The integer spelling vectors

`cases.jsonl` holds the normative examples of spec §1.5, rule 1: which texts are an integer in an
integer field of a line, and which are not. Every consumer runs the same file, so the languages
cannot drift apart on spelling, range or `-0`.

One JSON object per line. Every value is a string or a boolean, so reading the file with an ordinary
JSON parser loses nothing.

| Field | Meaning |
| --- | --- |
| `name` | The case's name; unique |
| `field` | `end.t` (an integer from 0 to 2^53-1) or `end.status` (an integer from 0 to 255), a field of the `parley-vous.end` 1.0.0 line |
| `text` | The characters written after the field's colon on a line, exactly. Some are not JSON at all (`01`, `+1`); such a line is invalid |
| `valid` | Whether a line with this text in this field is valid |
| `value` | When valid, the integer as a decimal string |

A text is a valid integer when it is `0` or an optional `-` and digits with no leading zero, with no
fraction and no exponent, and its value is within the field's `minimum` and `maximum`. `-0` is not
valid.

## Who runs it

| Consumer | Where | What it requires |
| --- | --- | --- |
| The Rust core | `crates/parley-vous-core/tests/integer_vectors.rs` | `messages::from_line` of a real `end` line accepts exactly the valid cases and reads the exact value; where it accepts a case the spec rejects for range only, the test names it |
| The TypeScript reader | `packages/parley-vous/test/read/integer-vectors.test.ts` | Ajv with the shipped schema, and the spelling rule, agree with `valid`; the cases the reader's validator alone accepts although the spec forbids them are pinned by name |
| Python | none | `parley-emit-py` writes lines and never reads an integer field of a line, so it has nothing to run this file against |

`scripts/integer-vectors.test.ts` checks the file's form and that every consumer above names it.
