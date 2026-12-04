# The core's reader: validating records and exact numbers

The Rust core validates each record a bundle holds against the schema for the exact `(id, version)` the record names, and decides every number by its exact value, whatever its size or spelling. This page is the reference for slice 4 of flyingrobots/parley-vous#223 (`crates/parley-vous-core/src/read/validate.rs`, the evaluator in `src/schema/`, `src/number.rs`), and the ledger of how it matches the TypeScript reader's rows. The rules are spec §4.5, §4.6 and §1.5; bundles are in [core-bundles.md](core-bundles.md).

## What a record's validation says

`Validator::validate` gives each merged record one of four states, as spec §4.5 and §4.6 ask, and `load_receipts` puts it on `LoadedRecord::validation` and counts it in `Load::counts`. Table 1 lists them.

| State | When | Defect of the bundle |
| --- | --- | --- |
| `Validated` | A `parley-vous.*` pair the core ships, and its schema holds the record | none |
| `Invalid` | The schema refuses the record, or `t` or `seq` is outside 0 to 2^53-1 on any pair (§1.5) | `record.invalid` (§4.5), on the record's first line, with the errors |
| `Partial` | A `parley-vous.*` pair the core ships no schema for (only the envelope is checked), or a schema keyword the evaluator cannot decide and no constraint found to fail | `record.unknown_pair`, or `record.number_undecided` |
| `Unvalidated` | A tool's own pair (§4.6), or a line with no `_schema` | none |

_Table 1. The four states. An invalid or partial record is still a record: its run is still foldable. That is a verdict on the record's contract, not a line missing from the run._

Validation is against the **exact** pair (§4.5): another version's schema is not validation, even the latest of the same major. The shipped schemas are the repository's own top-level `schemas/*.schema.json`, embedded as they are; `rd_10a_…` compares the set with the directory, and a test fails when a schema uses a keyword the evaluator does not know, or any `pattern`. The records validated are the merged ones, so a field a later copy added is validated, and a record restored from a sidecar is validated as its own pair.

## The evaluator

It decides the keywords the shipped schemas use (`type`, `const`, `enum`, `properties`, `required`, `additionalProperties`, `items`, `minItems`, `minLength`, `minimum`, `maximum`, `format`, `not`, `anyOf`, `if`/`then`/`else`, `minProperties`), and the common ones beside them for a caller's schema (`exclusiveMinimum`, `exclusiveMaximum`, `multipleOf`, `maxLength`, `maxItems`, `uniqueItems`, `maxProperties`, `dependentRequired`, `oneOf`, `allOf`). An unknown keyword is an annotation, as JSON Schema says; `$ref`, `$dynamicRef`, `contains`, `patternProperties`, `propertyNames`, `dependentSchemas`, `unevaluated*` and an array `items` are **undecided**, never guessed. A conclusive failure always wins over an undecided keyword, and `anyOf`, `oneOf`, `not`, `if` and `allOf` carry the third value as the TypeScript reader's do (RD-121e).

A number is compared by `number::compare`, of any size and exponent, with no float: `9007199254740993` is greater than `9007199254740992`, `1e400` is an integer, `9007199254740993` is a multiple of `0.5` and not of `2`. `integer` is about the value (`5.0` and `1e3` are integers; spec §1.5 makes `5.0` invalid *on a line* in an integer field, which the line scan decides, not the schema). A name every object inherits in some languages (`toString`, `constructor`, `__proto__`) is a present member only when the object has it (#200). Two subschemas with one relative `$id` are not a problem: `$id` is not resolved (#204). A string field's `format` is one of the seven names of spec §4.7 and is decided by `format::check`, plain code with no regular expression, which `conformance/formats/cases.jsonl` pins. **A schema's own faults are found first**, in a pass before any value is evaluated, so no `not`, `anyOf` or `if` can invert or hide them: a `pattern` anywhere in the schema is refused as unsupported (the protocol has no regular expressions, owner's ruling of 2026-12-02), and so is a `format` name outside the seven (`uses the unknown format "x"`), whatever the value is. The evaluator lives in `src/schema/`, shared with the writer, which holds a tool's declared schema to the same rules after a subset check (`schema::evaluate_declared`: the TypeScript writer's keywords, `pattern` always "cannot evaluate", and no gap quotes a value). One table (`POSITIONS` in `schema/mod.rs`, public as `read::positions`) lists every keyword whose value holds subschemas, how it holds them, and what the evaluator does with them. The evaluator dispatches each keyword of a schema through it, and the pass that finds a schema's faults searches exactly those positions, so they cannot drift. Table 2 gives each position.

| Treatment | Keywords | What the evaluator does |
| --- | --- | --- |
| Descends | `properties`, `additionalProperties`, `prefixItems`, `items`, `allOf`, `anyOf`, `oneOf`, `not`, `if`, `then`, `else` | Evaluates the subschemas against the value. `prefixItems` is evaluated element by element, and `items` applies only after the prefix (2020-12). `then` and `else` are evaluated with the `if` that selects them and ignored without one; `items` as a list (a tuple) is undecided; `additionalProperties` beside `patternProperties` is undecided only for `false` or a subschema, when a member is not named in `properties` (with `true` the extra member is accepted, and only `patternProperties` is reported undecided) |
| Undecided | `patternProperties`, `dependentSchemas`, `additionalItems`, `contains`, `propertyNames`, `unevaluatedProperties`, `unevaluatedItems` | Does not evaluate them and says so: the verdict is undecided unless a conclusive failure is found. A fault in them (a `pattern`, an unknown `format`) is still found, by the fault pass |
| Definitions only | `$defs`, `definitions` | Never evaluates them: they are for a `$ref` to name, and a `$ref` is undecided. A fault in them is still found by the fault pass |

_Table 2. What the evaluator does at each subschema position. Anything else (an annotation, `default`, `examples`, `const`, an unknown keyword) is data: a `format` or `pattern` inside one is not the keyword, and neither is a property named `pattern`._

Tests hold the table to the evaluator: a `pattern` at every position is refused through `validate_against`, a failing subschema at every position that descends makes the value invalid, an undecided position makes it undecided, and a definition is never evaluated.

**Shapes.** Each position of the table holds the shape the table declares: a schema (an object or a boolean), an array of schemas, a schema or an array of schemas (`items`), or an object whose members are schemas. The schema pass checks it once, from the table, for every position: `prefixItems: [null]`, `prefixItems: "x"`, `allOf: [1]` and `properties: {"a": 1}` are faults of the schema, found before any instance is evaluated, so no combinator can hide one.

**Size bounds.** `minLength`, `maxLength`, `minItems`, `maxItems`, `minProperties` and `maxProperties` are compared by their exact value, whatever the spelling: `1.0`, `1e0` and `10e-1` are the bound 1. A whole number beyond any size an instance can have (`18446744073709551616`, `1e30`) is decided too: a `min*` bound that large fails every instance, a `max*` bound that large always holds. A bound that is not a non-negative whole number (`-1`, `1.5`, `"3"`, `null`) is a fault of the schema, found before any instance is evaluated, so no combinator can hide it; it is never ignored.

**What is undecided.** `multipleOf` is decided exactly except in these cases, where it is `Undecided`, never guessed: the divisor has more than 38 significant digits, or is zero; or the value's power of ten exceeds the divisor's by more than a million places (a *positive* shift: the value would need that many zeros appended to be divided, so `1e1000001` against `multipleOf: 3` is undecided, and `1e1000000` is decided); or the two exponents differ by more than 36 digits of exponent (the shift itself no longer fits). A *negative* shift is decided whatever its size up to those 36 digits, because a number with a fraction can be no multiple of a coarser divisor: `1e-1000001` against `multipleOf: 1` is `Invalid`, and so is `1e-1000000000`; `0e-1000001` is `Valid`. The remainder is computed with additions that stay below the divisor, so nothing overflows or wraps. A `$ref`, `contains` and the other keywords of the list above are undecided; so is `additionalProperties` (`false` or a subschema, not `true`) beside `patternProperties`, when a member is not named in `properties`: which members `patternProperties` covers is not decided here, so neither is which are additional.

## Where the core is not the TypeScript reader

| Case | TypeScript reader | Core | Whose |
| --- | --- | --- | --- |
| A record holding an integer beyond 2^53-1 | Decided by `decide.ts`; `partial` with `number_undecided` when a constraint cannot be decided exactly (#172) | Always decided: `integer`, the bounds, `const`, `enum` and `multipleOf` are exact; `partial` only for a keyword in the list above | The TypeScript reader's #172 is repaired by design: the core holds numbers as text |
| A number a double cannot hold (RD-122, RD-126; the rule is in [core-lines.md](core-lines.md#the-rule-on-a-non-integral-number)) | The line is held back, its run never folded | A record whose number keeps its digits; two such numbers are compared by value | Slice 3's Table 3; the fold's rule is slice 7b's |
| A `format` | Ajv-formats | The seven names of §4.7 only; any other name is a named error; `pattern` is refused as unsupported | The owner's ruling: no regular expression in the protocol (the TypeScript reader's own schemas move with the SDL) |
| `t` or `seq` below 0 on a pair the core ships no schema for, or none | Only above 2^53-1 is refused | Also below 0 (§1.3, §1.5: an integer from 0) | The core's reading of the spec |
| The order and wording of the errors of a record with several | Ajv's, keyword by keyword as it visits them | The same wording for the keywords here (`must be <= 255`, `must be integer`, `must have required property 'x'`), in the order the evaluator visits: type, const, enum, the value's kind, then the combinators | A difference of order only |
| A repeated member name or `1.0` in an integer field | Quarantined by the line scan | The same (slice 1) | none |

_Table 3. Where the core differs from the TypeScript reader's validation._

## Test plan rows and the core's tests

Table 4 maps each row of this rule area to its test, in `crates/parley-vous-core/tests/read_validate.rs` and `number_key.rs`.

| Rows | Core test |
| --- | --- |
| RD-7a to RD-7e | `rd_7a_…` to `rd_7e_…` |
| RD-10a, RD-10b | `rd_10a_…`, `rd_10b_…`, and the keyword drift test (no `pattern` in any schema) |
| `format` (§4.7) | every case of `conformance/formats/cases.jsonl` through the validation of a real record field of a shipped pair (`every_conformance_format_case_…`), and the unknown-format and `pattern` refusals |
| RD-12a, RD-12b | `rd_12a_…` (every line of the writer's fixtures validates), `rd_12b_…`. RD-12c (replay) is slice 5's |
| RD-120e to RD-120i | `rd_120h_…` (the digits that went in come out), `rd_120i_…` (a number of any size is judged in bounded time), and the property tests of `number::value_key` and `compare` in `number_key.rs`; RD-120a to RD-120d (folding, copies, sidecars) are slices 7b and 3 |
| RD-121a to RD-121g | `rd_121a_…` to `rd_121g_…` and `the_exact_value_of_an_integer_…` |
| RD-122a to RD-122d | not applicable to the core, which holds such numbers (Table 3); a `seq` past 2^53-1 and a `t` past it are slice 1's and RD-121c's |
| RD-123 (part, finished by 7b) | the exact digits of a value are kept (`rd_120h_…`); the byte bounds and the sections that measure them are slice 7b's |
| RD-124a to RD-124c | `rd_124_…`: the 50 cases, 39 exact (the loaded value states the corpus's `emit`) and 11 unrepresentable (held as written) |
| RD-125a, RD-125b | real writer processes of a TypeScript tool; the core writer's own slice's, once it runs one |
| #172, #200, #204 | the tests named for them |
| The four `null` line vectors | `line_vectors.rs`: refused by the reader alone, no pin |

_Table 4. The rows this slice covers and the core tests behind them._
