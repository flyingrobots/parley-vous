//! Captured package output becomes a receipt-only writer step. The package supplies text and
//! its source; none of the field names, the routing or the diagnostic wording are caller data.

use super::Host;
use super::generated::{CaptureContract, CaptureRequest};
use crate::messages::{ReceiptStep, SchemaRef};
use crate::port::{Clock, Filesystem, Streams};
use crate::write::{Emitted, Record, Refusal, Route, Run, Scrub};
use alloc::format;
use alloc::string::String;
use serde_json::{Map, Value};

/// A method belongs only to a JavaScript console invocation; Python identifies the stream.
pub(super) fn method_valid(request: &CaptureRequest) -> bool {
    matches!(request.contract, CaptureContract::ConsoleV1) == request.method.is_some()
}

pub(super) fn write<F: Filesystem, E, C: Clock, R, S: Streams>(
    run: &mut Run,
    host: &mut Host<'_, F, E, C, R, S>,
    request: &CaptureRequest,
) -> Result<Emitted, Refusal> {
    let record = record(request)?;
    run.emit(
        host.fs,
        host.clock,
        host.streams,
        Route::Receipt,
        &record,
        &Scrub::Writer { verbatim: &[] },
    )
}

/// Build the same receipt step for a callback inside a recorded read.
pub(super) fn record(request: &CaptureRequest) -> Result<Record, Refusal> {
    let (decision, because, key, source) = match request.contract {
        CaptureContract::ConsoleV1 => {
            let method = request.method.as_deref().unwrap_or_default();
            (
                "captured console output",
                format!(
                    "a library called console.{method}; stdout and stderr carry only protocol lines (§1.2), so the text is kept here"
                ),
                "method",
                method,
            )
        }
        CaptureContract::StdoutV1 | CaptureContract::StderrV1 => {
            let stream = if request.contract == CaptureContract::StdoutV1 {
                "stdout"
            } else {
                "stderr"
            };
            (
                "captured stray output",
                format!(
                    "something in the process wrote to sys.{stream}; stdout and stderr carry only protocol lines (spec section 1.2), so the text is kept here"
                ),
                "stream",
                stream,
            )
        }
    };
    let mut detail = Map::new();
    detail.insert(String::from(key), Value::String(String::from(source)));
    detail.insert(String::from("text"), Value::String(request.text.clone()));
    let step = ReceiptStep {
        event: String::from("receipt.step"),
        t: 0,
        seq: 0,
        run: String::new(),
        decision: String::from(decision),
        because,
        detail: Some(detail),
        schema: SchemaRef {
            id: String::from(ReceiptStep::SCHEMA_ID),
            version: String::from(ReceiptStep::SCHEMA_VERSION),
        },
        producer: crate::write::placeholder_producer(),
        extra: Map::new(),
    };
    Record::from_message(&step)
}
