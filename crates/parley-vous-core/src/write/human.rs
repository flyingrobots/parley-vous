//! Stream rendering for an opt-in human run (§1.2). Receipts always take the canonical line.

use alloc::{boxed::Box, format, string::String, vec::Vec};
use core::fmt;
use serde_json::Value;

use super::{Line, SecretSet};
use crate::port::{StreamError, StreamName, Streams};

/// The host caught a failure in the tool's renderer.
#[derive(Clone, Copy, Debug)]
pub struct RenderFailed;

type Renderer = dyn FnMut(&Value) -> Result<Option<String>, RenderFailed> + Send + Sync;

/// The stream representation selected for a run. Its default is JSON Lines.
#[derive(Default)]
pub struct OutputMode {
    human: Option<Human>,
}

struct Human {
    renderer: Option<Box<Renderer>>,
    verbatim: bool,
    warning_due: bool,
}

impl fmt::Debug for OutputMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(if self.human.is_some() {
            "Human"
        } else {
            "JsonLines"
        })
    }
}

impl OutputMode {
    pub(super) fn is_protocol(&self) -> bool {
        self.human.is_none()
    }

    /// Use built-in prose, with silent bootstrap and successful end.
    pub fn prose() -> Self {
        Self {
            human: Some(Human {
                renderer: None,
                verbatim: false,
                warning_due: false,
            }),
        }
    }

    /// Give the tool's renderer the scrubbed stream record, including exact numbers.
    /// `None` requests default prose. A returned string gets a final newline unless it
    /// already has one or `verbatim` is set. On failure the run uses default prose thereafter.
    pub fn human(
        verbatim: bool,
        renderer: impl FnMut(&Value) -> Result<Option<String>, RenderFailed> + Send + Sync + 'static,
    ) -> Self {
        Self {
            human: Some(Human {
                renderer: Some(Box::new(renderer)),
                verbatim,
                warning_due: false,
            }),
        }
    }

    pub(super) fn bytes(&mut self, line: &Line, secrets: &SecretSet) -> Vec<u8> {
        let Some(human) = &mut self.human else {
            return line.to_bytes();
        };
        // LineWriter validated this text before assigning the line a sequence number.
        let Ok(record) = crate::messages::from_line::<Value>(line.text()) else {
            return line.to_bytes();
        };
        if record.get("event").and_then(Value::as_str) != Some("startup.failed")
            && let Some(renderer) = &mut human.renderer
        {
            match renderer(&record) {
                Ok(Some(text)) => {
                    let mut safe = secrets.replace(&text).unwrap_or(text);
                    if !human.verbatim && !safe.ends_with('\n') {
                        safe.push('\n');
                    }
                    return safe.into_bytes();
                }
                Ok(None) => {}
                Err(RenderFailed) => {
                    human.renderer = None;
                    human.warning_due = true;
                }
            }
        }
        default_prose(&record, line).into_bytes()
    }

    /// A failure waits until after the record it rendered has reached the receipt.
    pub(super) fn take_warning(&mut self) -> bool {
        self.human
            .as_mut()
            .is_some_and(|h| core::mem::take(&mut h.warning_due))
    }

    pub(super) fn write<S: Streams>(
        &mut self,
        streams: &mut S,
        name: StreamName,
        line: &Line,
        secrets: &SecretSet,
    ) -> Result<(), StreamError> {
        write_bytes(streams, name, &self.bytes(line, secrets))
    }
}

pub(super) fn write_bytes<S: Streams>(
    streams: &mut S,
    name: StreamName,
    bytes: &[u8],
) -> Result<(), StreamError> {
    if bytes.is_empty() {
        Ok(())
    } else {
        streams.write(name, bytes)
    }
}

fn default_prose(record: &Value, line: &Line) -> String {
    let event = record["event"].as_str().unwrap_or_default();
    match event {
        "run" => String::new(),
        "end" if record["status"] == 0 => String::new(),
        "end" => format!(
            "end: status {}{}; receipt at {}\n",
            record["status"],
            if record["redacted"] == true {
                ", receipt redacted"
            } else {
                ""
            },
            record["receipt"].as_str().unwrap_or_default()
        ),
        "error" | "warning" | "startup.failed" => {
            let label = if event == "startup.failed" {
                "startup failed"
            } else {
                event
            };
            let code = record["code"].as_str().unwrap_or_default();
            let problem = record["problem"].as_str().unwrap_or_default();
            let remedy = record["remedy"]
                .as_str()
                .filter(|s| !s.is_empty())
                .map_or_else(String::new, |s| format!(" ({s})"));
            format!("{label} {code}: {problem}{remedy}\n")
        }
        _ => format!("{event}: {}\n", line.text()),
    }
}
