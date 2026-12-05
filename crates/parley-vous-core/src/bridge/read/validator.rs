//! Translation between the registered package callback and the core reader's two validation phases.
use crate::bridge::{
    callbacks::Dispatcher,
    generated::{
        ReaderPath, ReaderPathStep, ReaderValidationContract as Contract, ReaderValidationReply,
        ReaderValidationRequest,
    },
    payload,
};
use crate::read::{LoadedRecord, ReadValidator, SchemaRef, Seg, UnvalidatedWhy, Validation};
use alloc::{
    borrow::ToOwned,
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};
use core::cell::RefCell;
use serde_json::{Map, Value};

pub(super) struct Callback<'a> {
    dispatch: &'a Dispatcher,
    slot: u32,
    captures: RefCell<Vec<crate::write::Record>>,
    failure: RefCell<Option<(String, Option<String>)>>,
}
impl super::Bridge {
    pub(super) fn read_callback(
        &self,
        slot: Option<i64>,
        validate: bool,
    ) -> Result<Option<Callback<'_>>, alloc::boxed::Box<super::Outcome>> {
        let Some(slot) = slot else { return Ok(None) };
        let pointer = || vec![String::from("/load/validatorSlot")];
        if !validate {
            return Err(
                super::outcome::pointing(super::outcome::PAYLOAD_INVALID, pointer()).into(),
            );
        }
        let dispatch = self
            .callbacks
            .as_ref()
            .ok_or_else(|| super::outcome::pointing("bridge.callback_unavailable", pointer()))?;
        Ok(Some(Callback::new(
            dispatch,
            u32::try_from(slot).unwrap_or_default(),
        )))
    }
}

pub(super) fn profile<'a>(
    javascript: bool,
    callback: Option<&'a Callback<'_>>,
) -> crate::read::NumberProfile<'a> {
    match callback {
        Some(validator) => crate::read::NumberProfile::Custom {
            javascript,
            validator,
        },
        None if javascript => crate::read::NumberProfile::JavaScript,
        None => crate::read::NumberProfile::Exact,
    }
}

impl<'a> Callback<'a> {
    pub(super) const fn new(dispatch: &'a Dispatcher, slot: u32) -> Self {
        Self {
            dispatch,
            slot,
            captures: RefCell::new(Vec::new()),
            failure: RefCell::new(None),
        }
    }
    fn fail(&self, problem: String, stack: Option<String>) {
        self.failure.replace(Some((problem, stack)));
    }
    fn malformed(&self) {
        self.fail(
            "the reader validator returned an invalid reply".to_owned(),
            None,
        );
    }
    fn ask(&self, request: &ReaderValidationRequest) -> Option<ReaderValidationReply> {
        if self.failure.borrow().is_some() {
            return None;
        }
        let bytes = self
            .dispatch
            .invoke(self.slot, &payload::write(request, &[]));
        let Ok(reply) =
            payload::read::<ReaderValidationReply>(&bytes, &payload::READER_VALIDATION_REPLY)
        else {
            self.malformed();
            return None;
        };
        if reply.contract != request.contract {
            self.malformed();
            return None;
        }
        for request in reply.captured.iter().flatten() {
            let Ok(record) = crate::bridge::capture::record(request) else {
                self.malformed();
                return None;
            };
            if !crate::bridge::capture::method_valid(request) {
                self.malformed();
                return None;
            }
            self.captures.borrow_mut().push(record);
        }
        if let Some(problem) = reply.problem {
            self.fail(problem, reply.stack);
            return None;
        }
        if reply.stack.is_some() {
            self.malformed();
            return None;
        }
        Some(reply)
    }
}
fn string_list(v: &Value) -> Option<Vec<String>> {
    v.as_array()?
        .iter()
        .map(|s| s.as_str().map(str::to_owned))
        .collect()
}
fn validation(v: &Map<String, Value>) -> Option<Validation> {
    let schema = v.get("schema")?;
    let pair = || {
        Some(SchemaRef {
            id: schema.get("id")?.as_str()?.to_owned(),
            version: schema.get("version")?.as_str()?.to_owned(),
        })
    };
    Some(match v.get("state")?.as_str()? {
        "validated" => Validation::Validated { schema: pair()? },
        "invalid" => Validation::Invalid {
            schema: pair()?,
            errors: string_list(v.get("errors")?)?,
        },
        "partial" => Validation::Partial {
            schema: pair()?,
            missing: string_list(v.get("missing")?)?,
            undecided: match v.get("why") {
                None => Vec::new(),
                Some(why) if why == "number_undecided" => vec!["number_undecided".to_owned()],
                _ => return None,
            },
        },
        "unvalidated" => Validation::Unvalidated {
            schema: if schema.is_null() {
                None
            } else {
                Some(pair()?)
            },
            why: match v.get("why")?.as_str()? {
                "tool_owned" => UnvalidatedWhy::ToolOwned,
                "no_schema_ref" => UnvalidatedWhy::NoSchemaRef,
                _ => return None,
            },
        },
        _ => return None,
    })
}
impl ReadValidator for Callback<'_> {
    fn failed(&self) -> bool {
        self.failure.borrow().is_some()
    }
    fn integer_places(&self, source: &str, paths: &[&[Seg]]) -> Vec<String> {
        let places: Vec<_> = paths
            .iter()
            .map(|path| ReaderPath {
                steps: path
                    .iter()
                    .filter_map(|step| match step {
                        Seg::Key(key) => Some(ReaderPathStep {
                            member: Some(key.clone()),
                            index: None,
                        }),
                        Seg::Item(index) => Some(ReaderPathStep {
                            member: None,
                            index: i64::try_from(*index).ok(),
                        }),
                        Seg::Deep => None,
                    })
                    .collect(),
            })
            .collect();
        let ask = ReaderValidationRequest {
            contract: Contract::IntegerPlacesV1,
            source: Some(source.to_owned()),
            places: Some(places),
            file: None,
            line: None,
            sidecar_sha256: None,
            record: None,
        };
        let Some(reply) = self.ask(&ask) else {
            return Vec::new();
        };
        let Some(selected) = reply.places.filter(|_| reply.validation.is_none()) else {
            self.malformed();
            return Vec::new();
        };
        let mut shown = Vec::new();
        for path in selected.iter().take(3) {
            let mut segments = Vec::new();
            for step in &path.steps {
                match (&step.member, step.index) {
                    (Some(key), None) => segments.push(key.clone()),
                    (None, Some(index)) => segments.push(index.to_string()),
                    _ => {
                        self.malformed();
                        return Vec::new();
                    }
                }
            }
            shown.push(format!("/{}", segments.join("/")));
        }
        shown
    }
    fn take_captures(&self) -> Vec<crate::write::Record> {
        self.captures.take()
    }
    fn validate(&self, record: &LoadedRecord, sidecar_sha: Option<&str>) -> Option<Validation> {
        let reply = self.ask(&ReaderValidationRequest {
            contract: Contract::ValidateV1,
            source: None,
            places: None,
            file: Some(record.file.clone()),
            line: i64::try_from(record.line).ok(),
            sidecar_sha256: sidecar_sha.map(str::to_owned),
            record: record.value.as_object().cloned(),
        })?;
        let verdict = reply
            .validation
            .as_ref()
            .filter(|_| reply.places.is_none())
            .and_then(validation);
        if verdict.is_none() {
            self.malformed();
        }
        verdict
    }
    fn take_failure(&self) -> Option<(String, Option<String>)> {
        self.failure.take()
    }
}
