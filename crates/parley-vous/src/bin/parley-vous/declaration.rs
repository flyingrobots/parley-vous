//! What `parley-vous` declares of itself, for the core's discovery (spec §4.1 to §4.3).
//!
//! The `emits` of each command are exactly the lines the core's read writes for it, on stdout
//! and stderr (`docs/topics/parley-read/core-query.md` step 3, `core-digest.md` step 8 and the
//! decline, `core-drilldown.md` step 3): its bootstrap line, the query record, the `lens` of a
//! query read, the `page` lines of a drill-down open, the read's `read.beyond_reader_limit` and
//! `read.source_unreadable` warnings, and `end`. `errors` is left to the
//! writer's own two, `parley-vous.error` (a decline, receipts that cannot be located, a failed
//! sink) and `parley-vous.startup.failed`, which every command can produce.

use parley_vous::bridge::{DeclaredCommand, DeclaredEffects, DeclaredType, ToolDeclaration};

/// The program's name, the `tool` of every line it writes.
pub(crate) const TOOL: &str = "parley-vous";
/// The program's own version, the `v` of every line it writes.
pub(crate) const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The command names, in the order discovery describes them.
pub(crate) const COMMANDS: [&str; 3] = ["query", "open", "doctor"];

/// Evolved messages carry `2.0.0`; unchanged messages remain at `1.0.0`.
fn message_version(name: &str) -> &'static str {
    match name {
        "cache.hit" | "doctor.summary" | "end" | "history.transform" | "lens" | "query"
        | "redaction" => "2.0.0",
        _ => "1.0.0",
    }
}

const QUERY_INTENT: &str = "Answer a question of the working directory's receipts with a digest: query [--human|--humanize] --asker TOOL --view VIEW [--task TASK] [--from MS] [--to MS] [--records N] [--bytes N] [--ms N] [--fold BOOL] [--note TEXT]; VIEW is everything, what-ran, what-failed, how-it-decided or what-changed; the window defaults to the whole history and the budget to the core's 20 records";
const OPEN_INTENT: &str = "Open records in full by the ids a digest names: open [--human|--humanize] RUN:SEQ... --asker TOOL --view VIEW [--task TASK] [--from MS] [--to MS] [--bytes N] [--ms N] [--note TEXT]; each id's outcome is recorded in the drill-down's receipt";
const DOCTOR_INTENT: &str = "Check a captured run against the specification: doctor [--human|--humanize] [--stdout FILE] [--stderr FILE] [--receipt FILE] [--claim CLAIM] [--exit-status N]; CLAIM is run.conformance (default), receipt.conformance, schema.validation or protocol.envelope; CONFORMS is emitted only when every obligation of CLAIM was checked with zero violations; a named receipt that is not there is a finding, not a refusal";

fn message(name: &str) -> DeclaredType {
    DeclaredType {
        id: format!("parley-vous.{name}"),
        version: message_version(name).to_owned(),
        schema: None,
        inexact_numbers: None,
        schema_unreadable: None,
    }
}

/// What a read reads: both receipt locations, with everything beneath them (core-query.md,
/// step 2). It writes nothing of the subject matter; its receipt is bookkeeping.
fn effects() -> DeclaredEffects {
    DeclaredEffects {
        reads: vec![
            "<cwd>/.parley-vous/receipts/**".to_owned(),
            "$XDG_STATE_HOME/parley-vous/<repo-hash>/receipts/**".to_owned(),
        ],
        writes: Vec::new(),
        network: false,
        idempotent: true,
    }
}

/// What `doctor` reads: the capture files its arguments name. It writes nothing of the subject
/// matter; its own receipt is bookkeeping.
fn doctor_effects() -> DeclaredEffects {
    DeclaredEffects {
        reads: vec![
            "the file --stdout names".to_owned(),
            "the file --stderr names".to_owned(),
            "the file --receipt names".to_owned(),
        ],
        writes: Vec::new(),
        network: false,
        idempotent: true,
    }
}

fn command(name: &str, intent: &str, emits: &[&str]) -> DeclaredCommand {
    DeclaredCommand {
        name: name.to_owned(),
        intent: intent.to_owned(),
        effects: if name == "doctor" {
            doctor_effects()
        } else {
            effects()
        },
        secrets: Vec::new(),
        emits: emits.iter().map(|e| message(e)).collect(),
        errors: None,
    }
}

/// The declaration the core describes on `--schema` and `--help`.
pub(crate) fn declaration() -> ToolDeclaration {
    ToolDeclaration {
        tool: TOOL.to_owned(),
        version: VERSION.to_owned(),
        commands: vec![
            command(
                "query",
                QUERY_INTENT,
                &["run.bootstrap", "query", "lens", "warning", "end"],
            ),
            command(
                "open",
                OPEN_INTENT,
                &["run.bootstrap", "query", "page", "warning", "end"],
            ),
            command(
                "doctor",
                DOCTOR_INTENT,
                &[
                    "run.bootstrap",
                    "doctor.violation",
                    "doctor.summary",
                    "warning",
                    "end",
                ],
            ),
        ],
        retention: None,
    }
}
