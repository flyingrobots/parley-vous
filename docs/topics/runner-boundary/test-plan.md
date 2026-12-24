# Wrapper-to-recorder boundary — test plan

Evidence lives in `crates/parley-vous-core/tests/wrapper_recorder.rs`. The harness in `crates/parley-vous-core/tests/wrapper_recorder/harness.rs` drives `parley_vous_core::bridge::Bridge` over in-memory ports. The outer wrapper is simulated: no child process and no PTY. The [reference](README.md) records the behaviour these tests observed.

| ID | Requirement | Source |
| --- | --- | --- |
| WR-1 | Recorder bootstrap, tool records, warnings, errors and `end` never enter simulated child stdout or stderr | RFC 0002 §3, §8 |
| WR-2 | A healthy simulated child exit 0 ends with protocol status 0, and the outer wrapper returns 0 | RFC 0002 §4 |
| WR-3 | A simulated child exit 3 records child code 3, a structured `parley-vous.error`, and `end.status` 2, while the outer wrapper returns 3. Protocol `end` status is never 3 | RFC 0002 §4; spec §3.2, §3.4 |
| WR-4 | Discovery is a run on dedicated recorder sinks | spec §4.1, §4.2; RFC 0002 §8 |
| WR-5 | Valid runner records that carry a declared secret are written without that secret, including args and metadata, independently of any artifact byte filter | RFC 0002 §5; spec §5.3 |
| WR-6 | `end.redacted` matches the core receipt rules | spec §3.3 |
| WR-7 | An invalid tool record whose schema the run holds triggers `output.record_invalid` after redaction, and a warning alone does not change status | spec §5.3; flyingrobots/parley-vous#328 |
| WR-8 | A receipt failure before bootstrap uses the startup path, status 3, and never writes `end` | spec §3.2, §3.4; RFC 0002 §4 |
| WR-9 | A required recorder sink failure after bootstrap closes with status 4, and status 4 takes precedence | spec §3.4, §5.4 |
| WR-10 | A close failure after `end` has begun leaves the written `end` unamended; nothing follows `end` | spec §3.3 |

_Table 1. Requirements the wrapper-to-recorder fixture suite holds. Source citations name the design and the protocol text the oracle uses._

| ID | Case | Oracle | Evidence | Status |
| --- | --- | --- | --- | --- |
| WR-1a | Start, emit a runner record, write a warning and an error, then `end`, while the simulated child writes its markers | Child stdout and stderr equal the markers and contain no `parley-vous.` or `parley_runner.` bytes; dedicated stdout holds `run`, `runner.started` and `end`; dedicated stderr holds `warning` and `error` | `recorder_bytes_never_enter_child_stdout_or_stderr_across_the_lifecycle` | implemented |
| WR-2a | Simulated child exit 0 after valid `runner.started` and `runner.completed` | Outer exit 0, recorder status 0, `end.status` 0 | `healthy_child_exit_0_ends_with_status_0_and_outer_wrapper_returns_0` | implemented |
| WR-3a | Simulated child exit 3 | `parley_runner.completed` has `termination.code` 3; a `parley-vous.error` is present; `end.status` is 2; outer exit is 3 | `child_exit_3_records_child_code_3_a_structured_error_and_end_status_2` | implemented |
| WR-3b | Ask the writer to close a healthy run with status 3 | `write.reserved_status`; every written `end.status` is not 3 | `protocol_end_status_is_never_3` | implemented |
| WR-4a | `--schema` discovery | Start code `run.discovered`; stdout events begin with `run`, include `command` and `schema`, and end with `end`; child buffers stay empty | `discovery_run_writes_protocol_lines_to_dedicated_sinks_only` | implemented |
| WR-5a | Declared secret in `runner.started` args and in metadata | Receipt holds valid `parley_runner.started` and `parley_runner.completed`; the secret appears in no recorder stream; `[redacted]` does | `valid_redacted_runner_records_are_written_without_the_declared_secret` | implemented |
| WR-5b | The same secret in args and metadata, with no artifact filter | `request.args` and the metadata field contain `[redacted]` and not the secret | `declared_secret_in_runner_args_and_metadata_is_redacted_independently_of_any_artifact_filter` | implemented |
| WR-6a | A redacted runner record, and a healthy run with no redaction | When the head carries `redacted` or a `redaction` event is in the receipt, `end.redacted` is true; a healthy run with neither leaves `end.redacted` false | `end_redacted_matches_core_receipt_rules` | implemented |
| WR-7a | `parley_runner.started` missing required `request` after the schema is held | `output.record_invalid` names `parley_runner.started`; recorder status stays 0 | `invalid_tool_record_triggers_output_record_invalid_after_redaction` | implemented |
| WR-8a | Working directory and state location both unwritable | Status 3, start code `startup.receipt_unwritable`, empty stdout, one `startup.failed` line, no receipt, no `end` | `pre_bootstrap_receipt_failure_uses_the_startup_path_and_never_writes_end` | implemented |
| WR-9a | Dedicated protocol stdout refused after bootstrap | Recorder status 4, `end.status` 4, an error line in the receipt | `mid_run_required_sink_failure_ends_with_status_4` | implemented |
| WR-10a | Receipt append of `end` fails after the bytes land | Written `end.status` stays 0; recorder status is 4; a later emit is `write.after_end` | `post_end_close_failure_leaves_end_unamended` | implemented |

_Table 2. The twelve cases, their oracles, the test names, and that each is implemented. `cargo test -p parley-vous-core --test wrapper_recorder --locked --offline` is the focused run._

The suite does not cover a real child, a PTY, artifact byte filtering, or the native adapter's stream binding. The adapter gap is recorded on the [reference](README.md#the-native-adapter-cannot-bind-dedicated-non-stdio-sinks): the fixture uses the core `Streams` port, because `Adapter` currently always writes protocol lines to process stdout and stderr.
