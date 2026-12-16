//! Synchronous package callbacks. A slot can supply prose or a proposed history copy; the core
//! owns the protocol envelope, validation, remaining secret checks and failure diagnostics.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::fmt;
use serde_json::Value;

use super::generated::{
    HistoryProjection, HistoryProjectionKind, HistorySinkKind, HistorySinkSelection, HookAction,
    HookContract, HookReply, HookRequest, HumanRenderer, StartConfiguration,
};
use super::{outcome, payload};
use crate::write::{
    ContextualTransform, DeclaredProjection, ExternalHistory, HistorySelection, HistoryTransform,
    OutputMode, ProjectionError, RenderFailed, SuspectedSecrets, TransformIdentity,
};

type Dispatch = dyn Fn(u32, &[u8]) -> Vec<u8> + Send + Sync;

#[derive(Clone)]
pub(super) struct Dispatcher(Arc<Dispatch>);

impl fmt::Debug for Dispatcher {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Dispatcher")
    }
}

impl Dispatcher {
    pub(super) fn new(dispatch: impl Fn(u32, &[u8]) -> Vec<u8> + Send + Sync + 'static) -> Self {
        Self(Arc::new(dispatch))
    }

    pub(super) fn invoke(&self, slot: u32, request: &[u8]) -> Vec<u8> {
        (self.0)(slot, request)
    }

    fn call(&self, slot: u32, contract: HookContract, record: &Value) -> Option<HookReply> {
        let ask = HookRequest {
            contract,
            record: record.as_object()?.clone(),
        };
        let bytes = (self.0)(slot, &payload::write(&ask, &[]));
        let reply: HookReply = payload::read(&bytes, &payload::HOOK_REPLY).ok()?;
        (reply.contract == contract).then_some(reply)
    }

    fn render(&self, slot: u32, record: &Value) -> Result<Option<String>, RenderFailed> {
        let reply = self
            .call(slot, HookContract::HumanV1, record)
            .ok_or(RenderFailed)?;
        if reply.record.is_some() || reply.diagnostic.is_some() {
            return Err(RenderFailed);
        }
        match (reply.action, reply.text) {
            (HookAction::Render, Some(text)) => Ok(Some(text)),
            (HookAction::DefaultProse, None) => Ok(None),
            _ => Err(RenderFailed),
        }
    }

    fn project(&self, slot: u32, record: &Value) -> Result<Option<Value>, ProjectionError> {
        let reply = self
            .call(slot, HookContract::HistoryV1, record)
            .ok_or(ProjectionError::Failed)?;
        if reply.text.is_some() {
            return Err(ProjectionError::Failed);
        }
        match (reply.action, reply.record, reply.diagnostic) {
            (HookAction::Project, Some(record), None) => Ok(Some(Value::Object(record))),
            (HookAction::Withhold, None, None) => Ok(None),
            (HookAction::NonfiniteNumber, None, None) => Err(ProjectionError::NonfiniteNumber),
            (HookAction::OversizedInteger, None, None) => Err(ProjectionError::OversizedInteger),
            (HookAction::Refuse, None, Some(diag)) => Err(ProjectionError::refuse(
                &diag.code,
                &diag.problem,
                diag.remedy.as_deref(),
            )),
            _ => Err(ProjectionError::Failed),
        }
    }
}

#[derive(Debug)]
struct CallbackSink {
    slot: u32,
    dispatch: Dispatcher,
}

impl CallbackSink {
    fn deliver(
        &self,
        contract: HookContract,
        record: &Value,
    ) -> Result<(), crate::port::FsErrorKind> {
        self.dispatch
            .call(self.slot, contract, record)
            .filter(|reply| {
                reply.action == HookAction::Accepted
                    && reply.text.is_none()
                    && reply.record.is_none()
                    && reply.diagnostic.is_none()
            })
            .map(|_| ())
            .ok_or(crate::port::FsErrorKind::Other)
    }
}

impl ExternalHistory for CallbackSink {
    fn append(
        &mut self,
        line: &str,
        segment: Option<(&str, bool)>,
    ) -> Result<(), crate::port::FsErrorKind> {
        let record = match segment {
            Some((path, create)) => {
                serde_json::json!({"line": line, "path": path, "create": create})
            }
            None => serde_json::json!({"line": line}),
        };
        self.deliver(HookContract::HistoryAppendV1, &record)
    }
    fn close(&mut self) {
        let _ = self.deliver(HookContract::HistoryCloseV1, &serde_json::json!({}));
    }
}

fn history_sink(
    selection: Option<&HistorySinkSelection>,
    dispatch: Option<&Dispatcher>,
) -> Result<HistorySelection, Box<outcome::Outcome>> {
    let Some(selection) = selection else {
        return Ok(HistorySelection::Environment);
    };
    let host = selection.kind == HistorySinkKind::Host;
    // A slot without paths delegates byte delivery while keeping environment placement in the core.
    let fixed = host && (selection.dir.is_some() || selection.path.is_some());
    let mut errors = Vec::new();
    for (field, required, present) in [
        ("dir", fixed, selection.dir.is_some()),
        ("path", fixed, selection.path.is_some()),
        ("slot", host, selection.slot.is_some()),
    ] {
        if required != present {
            errors.push(alloc::format!("/historySink/{field}"));
        }
    }
    if !errors.is_empty() {
        return Err(Box::new(outcome::pointing(
            outcome::PAYLOAD_INVALID,
            errors,
        )));
    }
    match (&selection.dir, &selection.path, selection.slot) {
        (Some(dir), Some(path), Some(id)) => {
            let (slot, dispatch) = slot(id, "/historySink/slot", dispatch)?;
            Ok(HistorySelection::Host {
                dir: dir.clone(),
                path: path.clone(),
                sink: Box::new(CallbackSink { slot, dispatch }),
            })
        }
        (None, None, Some(id)) => {
            let (slot, dispatch) = slot(id, "/historySink/slot", dispatch)?;
            Ok(HistorySelection::ManagedHost(Box::new(CallbackSink {
                slot,
                dispatch,
            })))
        }
        _ => Ok(HistorySelection::Off),
    }
}

pub(super) type Projector = (TransformIdentity, Box<dyn HistoryTransform>);

pub(super) struct Hooks {
    pub(super) history_sink: HistorySelection,
    pub(super) human: Option<OutputMode>,
    pub(super) projection: Option<Projector>,
}

fn invalid(at: &str) -> outcome::Outcome {
    outcome::pointing(outcome::PAYLOAD_INVALID, alloc::vec![String::from(at)])
}

fn slot(
    value: i64,
    at: &str,
    dispatch: Option<&Dispatcher>,
) -> Result<(u32, Dispatcher), Box<outcome::Outcome>> {
    let n = u32::try_from(value).map_err(|_| Box::new(invalid(at)))?;
    let dispatch = dispatch.cloned().ok_or_else(|| {
        Box::new(outcome::pointing(
            "bridge.callback_unavailable",
            alloc::vec![String::from(at)],
        ))
    })?;
    Ok((n, dispatch))
}

impl Hooks {
    pub(super) fn from_config(
        config: &StartConfiguration,
        dispatch: Option<&Dispatcher>,
    ) -> Result<Self, Box<outcome::Outcome>> {
        Self::from_parts(
            config.human_renderer.as_ref(),
            config.history_projection.as_ref(),
            config.history_sink.as_ref(),
            dispatch,
        )
    }

    pub(super) fn from_parts(
        human_renderer: Option<&HumanRenderer>,
        history_projection: Option<&HistoryProjection>,
        selection: Option<&HistorySinkSelection>,
        dispatch: Option<&Dispatcher>,
    ) -> Result<Self, Box<outcome::Outcome>> {
        let human = if let Some(renderer) = human_renderer {
            let (id, dispatch) = slot(renderer.slot, "/humanRenderer/slot", dispatch)?;
            Some(OutputMode::human(
                renderer.verbatim.unwrap_or(false),
                move |record| dispatch.render(id, record),
            ))
        } else {
            None
        };
        let projection = match history_projection {
            Some(spec) => projector(spec, dispatch)?,
            None => None,
        };
        Ok(Self {
            human,
            projection,
            history_sink: history_sink(selection, dispatch)?,
        })
    }
}

fn projector(
    spec: &HistoryProjection,
    dispatch: Option<&Dispatcher>,
) -> Result<Option<Projector>, Box<outcome::Outcome>> {
    let host = matches!(spec.kind, HistoryProjectionKind::Host);
    let declared = matches!(spec.kind, HistoryProjectionKind::Declared);
    let mut errors = Vec::new();
    for (field, present, required) in [
        ("slot", spec.slot.is_some(), host),
        ("name", spec.name.is_some(), host),
        ("source", spec.source.is_some(), host),
        ("values", spec.values.is_some(), declared),
    ] {
        if present != required {
            errors.push(alloc::format!("/historyProjection/{field}"));
        }
    }
    if !errors.is_empty() {
        return Err(Box::new(outcome::pointing(
            outcome::PAYLOAD_INVALID,
            errors,
        )));
    }
    let projection: Option<Projector> = match spec.kind {
        HistoryProjectionKind::Declared => {
            let values: Vec<&str> = spec.values.iter().flatten().map(String::as_str).collect();
            DeclaredProjection::new(&values)
                .map(|p| -> Projector { (DeclaredProjection::identity(), Box::new(p)) })
        }
        HistoryProjectionKind::Suspected => Some((
            SuspectedSecrets::identity(),
            Box::<SuspectedSecrets>::default(),
        )),
        HistoryProjectionKind::Host => {
            let (id, dispatch) = slot(
                spec.slot.unwrap_or_default(),
                "/historyProjection/slot",
                dispatch,
            )?;
            Some((
                TransformIdentity::new(
                    spec.name.as_deref().unwrap_or_default(),
                    spec.source.as_deref().unwrap_or_default(),
                ),
                Box::new(ContextualTransform(move |record: Value, _| {
                    dispatch.project(id, &record)
                })),
            ))
        }
    };
    Ok(projection)
}
