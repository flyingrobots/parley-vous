//! A load that never starts a writer. Single files use the same merge as located receipts.
use super::{Bridge, complete, decode_authority, validator};
use crate::bridge::{
    generated::{ReadLoadOutcome, ReadLoadRequest, ReadPlanRefusal},
    outcome::{self, Outcome},
    payload,
};
use crate::port::{Environment, Filesystem};
use crate::read::{
    AuthorityRefusal, LoadOptions, ReadValidator, Where, fix_sources, load_for_admitted,
    load_one_for, resolve_named,
};
use alloc::{boxed::Box, string::String, vec, vec::Vec};
use serde_json::{Map, Value};

struct StandaloneError {
    outcome: Outcome,
    refusals: Option<Vec<ReadPlanRefusal>>,
}

impl From<Outcome> for StandaloneError {
    fn from(outcome: Outcome) -> Self {
        Self {
            outcome,
            refusals: None,
        }
    }
}

fn authority_error(refusal: AuthorityRefusal) -> StandaloneError {
    let code = refusal.code.as_str();
    StandaloneError {
        outcome: outcome::pointing(code, vec![String::from("/authority")]),
        refusals: Some(vec![super::plan::authority_refusal(refusal)]),
    }
}

impl Bridge {
    /// Loads receipts using the filesystem, environment and optional validator callback.
    pub fn load_receipts(
        &self,
        fs: &impl Filesystem,
        env: &impl Environment,
        input: &[u8],
    ) -> Vec<u8> {
        let request = payload::read::<ReadLoadRequest>(input, &payload::READ_LOAD_REQUEST);
        let result = match request
            .map_err(|error| Box::new(StandaloneError::from(error)))
            .and_then(|r| self.standalone(fs, env, r))
        {
            Ok(load) => ReadLoadOutcome {
                outcome: outcome::code("read.loaded"),
                load: Some(load),
                refusals: None,
            },
            Err(refused) => ReadLoadOutcome {
                outcome: refused.outcome,
                load: None,
                refusals: refused.refusals,
            },
        };
        payload::write(&result, &[])
    }

    fn standalone(
        &self,
        fs: &impl Filesystem,
        env: &impl Environment,
        request: ReadLoadRequest,
    ) -> Result<Map<String, Value>, Box<StandaloneError>> {
        let invalid = |at: &str| {
            Box::new(StandaloneError::from(outcome::pointing(
                outcome::PAYLOAD_INVALID,
                vec![String::from(at)],
            )))
        };
        if request.file.is_none() && request.r#where.is_some() {
            return Err(invalid("/where"));
        }
        let source = match request.r#where.as_deref() {
            None | Some("other" | "repo") => Where::Repo,
            Some("state") => Where::State,
            Some("history") => Where::History,
            Some(_) => return Err(invalid("/where")),
        };
        let named_other =
            request.file.is_some() && request.r#where.as_deref().is_none_or(|s| s == "other");
        let mut opts = LoadOptions::default();
        let mut callback = None;
        let mut javascript = false;
        if let Some(load) = request.load {
            opts.validate = load.validate.unwrap_or(true);
            opts.sidecars = load.sidecars.unwrap_or(true);
            opts.locate.history = load.history.unwrap_or_default();
            if request.file.is_some() && !opts.locate.history.is_empty() {
                return Err(invalid("/load/history"));
            }
            javascript = load.javascript_numbers == Some(true);
            callback = self
                .read_callback(load.validator_slot, opts.validate)
                .map_err(|error| Box::new(StandaloneError::from(*error)))?;
        }
        let numbers = validator::profile(javascript, callback.as_ref());
        let authority = decode_authority(request.authority)
            .map_err(|error| Box::new(StandaloneError::from(error)))?;
        let admitted = fix_sources(
            env,
            &authority.selection,
            &authority.host,
            &authority.sources,
        )
        .map_err(|refusal| Box::new(authority_error(refusal)))?;
        let load = if let Some(file) = request.file {
            let resolved = resolve_named(env, opts.locate.cwd.as_deref(), &file).map_err(|_| {
                Box::new(StandaloneError::from(outcome::code(
                    "read.file_unavailable",
                )))
            })?;
            if !admitted.admits(&resolved) {
                return Err(Box::new(authority_error(
                    AuthorityRefusal::policy_not_applicable(
                        "requested receipt file is outside the admitted sources",
                    ),
                )));
            }
            load_one_for(fs, env, &resolved, source, &opts, numbers).map_err(|_| {
                Box::new(StandaloneError::from(outcome::code(
                    "read.file_unavailable",
                )))
            })?
        } else {
            load_for_admitted(fs, env, &opts, numbers, Some(&admitted)).map_err(|_| {
                Box::new(StandaloneError::from(outcome::code(
                    "read.locations_unavailable",
                )))
            })?
        };
        if callback.as_ref().is_some_and(ReadValidator::failed) {
            return Err(Box::new(StandaloneError::from(outcome::code(
                "read.validator_failed",
            ))));
        }
        Ok(complete::load::encode_origin(load, named_other))
    }
}
