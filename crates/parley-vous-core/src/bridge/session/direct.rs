//! Attach a low-level writer to the receipt and output callbacks supplied by its adapter.

use alloc::vec::Vec;
use serde_json::{Map, Value};

use super::{Bridge, Host, OpenRun};
use crate::bridge::callbacks::Hooks;
use crate::bridge::generated::{
    DirectRunRequest, HistorySinkKind, HistorySinkSelection, StartOutcome,
};
use crate::bridge::{
    outcome::{self, Outcome},
    payload,
};
use crate::port::{Clock, Environment, Filesystem, Randomness, Streams};
use crate::write::{
    DeclaredInput, DirectBootstrap, Inputs, Question, Run, RunId, Started, Supplied,
};

impl Bridge {
    /// Open a writer on an existing receipt. The host delivers appends to the descriptor
    /// already owned by its caller. This does not reserve a location or emit any lines.
    pub fn direct_run<F: Filesystem, E: Environment, C: Clock, R: Randomness, S: Streams>(
        &mut self,
        host: &mut Host<'_, F, E, C, R, S>,
        request: &[u8],
    ) -> Vec<u8> {
        match self.attach_direct_run(host, request) {
            Ok(start) => payload::write(&start, &[]),
            Err(outcome) => payload::write(
                &StartOutcome {
                    outcome: *outcome,
                    run: None,
                    run_id: None,
                    receipt_path: None,
                    status: None,
                    line: None,
                    stderr_refused: None,
                    left: None,
                },
                &[],
            ),
        }
    }

    #[allow(
        clippy::too_many_lines,
        reason = "direct-run attachment validates and constructs all hooks in one place"
    )]
    fn attach_direct_run<F: Filesystem, E: Environment, C: Clock, R: Randomness, S: Streams>(
        &mut self,
        host: &mut Host<'_, F, E, C, R, S>,
        request: &[u8],
    ) -> Result<StartOutcome, alloc::boxed::Box<Outcome>> {
        fn invalid(field: &str) -> Outcome {
            outcome::pointing(outcome::PAYLOAD_INVALID, alloc::vec![field.into()])
        }

        let request: DirectRunRequest =
            payload::read(request, &payload::DIRECT_RUN_REQUEST).map_err(alloc::boxed::Box::new)?;
        let id = RunId::parse(&request.run_id).ok_or_else(|| invalid("/runId"))?;
        let handle = self
            .allocate()
            .ok_or_else(|| alloc::boxed::Box::new(outcome::code(outcome::HANDLES_EXHAUSTED)))?;
        let fields = request.resolved_json.as_ref().map_or_else(
            || Ok(Map::<alloc::string::String, Value>::new()),
            |json| {
                crate::messages::from_ordered_line(json)
                    .map_err(|_| alloc::boxed::Box::new(invalid("/resolvedJson")))
            },
        )?;
        let inputs = request
            .inputs
            .into_iter()
            .map(|input| DeclaredInput {
                path: input.path,
                role: input.role,
                exclude: input.exclude.unwrap_or_default(),
                digest_at_end: input.digest_at_end.unwrap_or(false),
            })
            .collect();
        let supplied = Supplied::default().with_credentials(
            request
                .secret_values
                .iter()
                .map(|value| ("", value.as_str())),
        );
        let inputs = Inputs::new(&request.cwd, inputs, supplied.values().clone())
            .map_err(|_| invalid("/inputs"))?;
        let off = HistorySinkSelection {
            kind: HistorySinkKind::Off,
            slot: None,
            dir: None,
            path: None,
        };
        let hooks = Hooks::from_parts(
            request.human_renderer.as_ref(),
            request.history_projection.as_ref(),
            request.history_sink.as_ref().or(Some(&off)),
            self.callbacks.as_ref(),
        )?;
        let metadata = DirectBootstrap {
            tool: request.tool,
            version: request.version,
            hostname: request
                .hostname
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| alloc::string::String::from("unknown")),
            pid: request
                .pid
                .filter(|&p| (0..=crate::read::MAX_INTEGER).contains(&p)),
            instance: request.instance,
            session: request.session,
            dry_run: request.dry_run,
        };
        let started = Started::attach(
            host.fs,
            host.env,
            host.clock,
            id,
            request.receipt_dir,
            request.receipt_path.clone(),
            supplied.values().clone(),
            hooks.human.unwrap_or_default(),
            hooks.history_sink,
            &metadata,
        )
        .map_err(|refused| alloc::boxed::Box::new(outcome::refusal(&refused, "")))?;
        let question_tool = metadata.tool.clone();
        let question_version = metadata.version.clone();
        let mut run = Run::attached(started, metadata, supplied, request.head_redacted);
        hold_direct_schemas(&mut run, request.schemas);
        if let Some((identity, transform)) = hooks.projection {
            run.project_history(identity, transform)
                .map_err(|refused| {
                    alloc::boxed::Box::new(outcome::refusal(&refused, "/historyProjection"))
                })?;
        }
        self.runs.insert(
            handle,
            OpenRun::direct(
                run,
                inputs,
                Question {
                    tool: &question_tool,
                    version: &question_version,
                    command: &request.command,
                    resolved: &fields,
                },
            ),
        );
        Ok(StartOutcome {
            outcome: outcome::code(outcome::RUN_STARTED),
            run: Some(i64::from(handle)),
            run_id: Some(request.run_id),
            receipt_path: Some(request.receipt_path),
            status: None,
            line: None,
            stderr_refused: None,
            left: None,
        })
    }
}

fn hold_direct_schemas(run: &mut Run, schemas: Vec<crate::bridge::generated::DirectRunSchema>) {
    for schema in schemas {
        run.hold_schema_with_provenance(
            &schema.id,
            &schema.version,
            crate::schema::HeldSchema {
                document: Value::Object(schema.document),
                inexact_numbers: schema.inexact_numbers.unwrap_or_default(),
            },
        );
    }
}
