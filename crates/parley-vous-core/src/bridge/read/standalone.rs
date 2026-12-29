//! A load that never starts a writer. Single files use the same merge as located receipts.
use super::{Bridge, complete, decode_authority, validator};
use crate::bridge::{
    generated::{ReadLoadOutcome, ReadLoadRequest},
    outcome::{self, Outcome},
    payload,
};
use crate::port::{Environment, Filesystem};
use crate::read::{
    LoadOptions, ReadValidator, Where, fix_sources, load_for_admitted, load_one_for, resolve_named,
};
use alloc::{boxed::Box, string::String, vec, vec::Vec};
use serde_json::{Map, Value};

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
            .map_err(Box::new)
            .and_then(|r| self.standalone(fs, env, r))
        {
            Ok(load) => ReadLoadOutcome {
                outcome: outcome::code("read.loaded"),
                load: Some(load),
            },
            Err(refused) => ReadLoadOutcome {
                outcome: *refused,
                load: None,
            },
        };
        payload::write(&result, &[])
    }

    fn standalone(
        &self,
        fs: &impl Filesystem,
        env: &impl Environment,
        request: ReadLoadRequest,
    ) -> Result<Map<String, Value>, Box<Outcome>> {
        let invalid =
            |at: &str| outcome::pointing(outcome::PAYLOAD_INVALID, vec![String::from(at)]);
        if request.file.is_none() && request.r#where.is_some() {
            return Err(invalid("/where").into());
        }
        let source = match request.r#where.as_deref() {
            None | Some("other" | "repo") => Where::Repo,
            Some("state") => Where::State,
            Some("history") => Where::History,
            Some(_) => return Err(invalid("/where").into()),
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
                return Err(invalid("/load/history").into());
            }
            javascript = load.javascript_numbers == Some(true);
            callback = self.read_callback(load.validator_slot, opts.validate)?;
        }
        let numbers = validator::profile(javascript, callback.as_ref());
        let authority = decode_authority(request.authority).map_err(Box::new)?;
        let admitted = fix_sources(
            env,
            &authority.selection,
            &authority.host,
            &authority.sources,
        )
        .map_err(|refusal| outcome::code(refusal.code.as_str()))?;
        let load = if let Some(file) = request.file {
            let resolved = resolve_named(env, opts.locate.cwd.as_deref(), &file)
                .map_err(|_| outcome::code("read.file_unavailable"))?;
            if !admitted.admits(&resolved) {
                return Err(outcome::code("authority.policy_not_applicable").into());
            }
            load_one_for(fs, env, &resolved, source, &opts, numbers)
                .map_err(|_| outcome::code("read.file_unavailable"))?
        } else {
            load_for_admitted(fs, env, &opts, numbers, Some(&admitted))
                .map_err(|_| outcome::code("read.locations_unavailable"))?
        };
        if callback.as_ref().is_some_and(ReadValidator::failed) {
            return Err(outcome::code("read.validator_failed").into());
        }
        Ok(complete::load::encode_origin(load, named_other))
    }
}
