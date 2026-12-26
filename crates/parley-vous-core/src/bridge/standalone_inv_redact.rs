//! Standalone invocation-identity and redaction bridge operations, touching no ports.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use serde_json::{Map, Value};

use super::generated::{
    CanonicalOutcome, CanonicalRequest, ComputeInvOutcome, ComputeInvRequest, RedactSecretsOutcome,
    RedactSecretsRequest, ScrubOutcome, ScrubRequest,
};
use super::{Bridge, outcome, payload};
use crate::messages::{InputDescriptor, from_ordered_line};
use crate::port::{EnvError, EnvErrorKind, Environment};
use crate::write::{
    DeclaredSecrets, Pointer, Question, Refusal, Scrub, SecretSet, check_publishable,
    collect_secret_values, redact_argv, render_preimage, render_value, scrub_value_with_skip,
};

const ENVELOPE_KEYS: [&str; 5] = ["event", "t", "seq", "run", "_schema"];

impl Bridge {
    /// Canonicalizes an arbitrary JSON value using RFC 8785 §3.2.3 key ordering and the core's
    /// exact numeric rendering (`render_preimage`).
    pub fn canonical(request: &[u8]) -> Vec<u8> {
        let reply = match payload::read::<CanonicalRequest>(request, &payload::CANONICAL_REQUEST) {
            Ok(req) => match from_ordered_line::<Value>(&req.value_json) {
                Ok(value) => match render_preimage(&value) {
                    Ok(text) => CanonicalOutcome {
                        outcome: outcome::code("inv.canonicalized"),
                        text: Some(text),
                    },
                    Err(err) => CanonicalOutcome {
                        outcome: outcome::code(refusal_code(&err)),
                        text: None,
                    },
                },
                Err(_) => CanonicalOutcome {
                    outcome: outcome::pointing(
                        outcome::PAYLOAD_INVALID,
                        vec![String::from("/valueJson")],
                    ),
                    text: None,
                },
            },
            Err(outcome) => CanonicalOutcome {
                outcome,
                text: None,
            },
        };
        payload::write(&reply, &[])
    }

    /// Computes the §2.2 invocation identity (`inv`) using `Question::inv`.
    pub fn compute_inv(request: &[u8]) -> Vec<u8> {
        let reply = match payload::read::<ComputeInvRequest>(request, &payload::COMPUTE_INV_REQUEST)
        {
            Ok(req) => {
                let inputs: Vec<InputDescriptor> = req
                    .inputs
                    .into_iter()
                    .map(|input| InputDescriptor {
                        path: input.path,
                        role: input.role,
                        sha256: input.sha256,
                        error: input.error,
                        from: None,
                        origin: None,
                        extra: Map::new(),
                    })
                    .collect();
                let secrets = SecretSet::new(
                    req.secret_values
                        .iter()
                        .flat_map(|values| values.iter().map(String::as_str)),
                );
                let question = Question {
                    tool: &req.tool,
                    version: &req.v,
                    command: &req.command,
                    resolved: &req.resolved,
                };
                match question.inv(&secrets, &inputs) {
                    Ok(Some(inv)) => ComputeInvOutcome {
                        outcome: outcome::code("inv.computed"),
                        inv: Some(inv),
                    },
                    Ok(None) => ComputeInvOutcome {
                        outcome: outcome::code("inv.unavailable"),
                        inv: None,
                    },
                    Err(err) => ComputeInvOutcome {
                        outcome: outcome::code(refusal_code(&err)),
                        inv: None,
                    },
                }
            }
            Err(outcome) => ComputeInvOutcome { outcome, inv: None },
        };
        payload::write(&reply, &[])
    }

    /// Scrubs declared secret values from an arbitrary JSON value using the core's §5.3 redactor.
    pub fn scrub(request: &[u8]) -> Vec<u8> {
        let reply = match payload::read::<ScrubRequest>(request, &payload::SCRUB_REQUEST) {
            Ok(req) => scrub_request(&req),
            Err(outcome) => ScrubOutcome {
                outcome,
                value_json: None,
                found: None,
            },
        };
        payload::write(&reply, &[])
    }

    /// Classifies declared secret names, collects secret values from `argv` and environment, or
    /// redacts `argv` using the core's §5.3 rules without touching any port.
    pub fn redact_secrets(request: &[u8]) -> Vec<u8> {
        let reply = match payload::read::<RedactSecretsRequest>(
            request,
            &payload::REDACT_SECRETS_REQUEST,
        ) {
            Ok(req) => redact_secrets_request(&req),
            Err(outcome) => redact_secrets_outcome(outcome),
        };
        payload::write(&reply, &[])
    }
}

fn redact_secrets_outcome(outcome: outcome::Outcome) -> RedactSecretsOutcome {
    RedactSecretsOutcome {
        outcome,
        flags: None,
        env: None,
        sources: None,
        values: None,
        argv: None,
        indexes: None,
    }
}

fn redact_secrets_err(pointer: &str) -> RedactSecretsOutcome {
    redact_secrets_outcome(outcome::pointing(
        outcome::PAYLOAD_INVALID,
        vec![String::from(pointer)],
    ))
}

struct MapEnv {
    vars: BTreeMap<String, String>,
}

impl Environment for MapEnv {
    fn var(&self, name: &str) -> Result<Option<String>, EnvError> {
        Ok(self.vars.get(name).cloned())
    }

    fn current_dir(&self) -> Result<String, EnvError> {
        Err(EnvError::new(
            EnvErrorKind::Unavailable,
            String::from("unused"),
        ))
    }

    fn home_dir(&self) -> Result<Option<String>, EnvError> {
        Ok(None)
    }
}

fn redact_secrets_request(req: &RedactSecretsRequest) -> RedactSecretsOutcome {
    match req.operation.as_str() {
        "classify" => {
            let Some(secrets) = req.secrets.as_deref() else {
                return redact_secrets_err("/secrets");
            };
            let classified = DeclaredSecrets::classify(secrets.iter().map(String::as_str));
            RedactSecretsOutcome {
                outcome: outcome::code("secrets.classified"),
                flags: Some(classified.flags().to_vec()),
                env: Some(classified.env().to_vec()),
                sources: Some(classified.sources().to_vec()),
                values: None,
                argv: None,
                indexes: None,
            }
        }
        "collect" => {
            let Some(argv) = req.argv.as_deref() else {
                return redact_secrets_err("/argv");
            };
            let Some(flags) = req.flags.as_deref() else {
                return redact_secrets_err("/flags");
            };
            let Some(env_names) = req.env_names.as_deref() else {
                return redact_secrets_err("/envNames");
            };
            let Some(sources) = req.sources.as_deref() else {
                return redact_secrets_err("/sources");
            };
            let Some(env_json) = req.env_json.as_deref() else {
                return redact_secrets_err("/envJson");
            };
            let Ok(Value::Object(env_obj)) = from_ordered_line::<Value>(env_json) else {
                return redact_secrets_err("/envJson");
            };
            let mut vars = BTreeMap::new();
            for (k, v) in env_obj {
                let Some(s) = v.as_str() else {
                    return redact_secrets_err("/envJson");
                };
                vars.insert(k, String::from(s));
            }
            let declared = DeclaredSecrets::classify(
                flags
                    .iter()
                    .chain(env_names)
                    .chain(sources)
                    .map(String::as_str),
            );
            let env = MapEnv { vars };
            match collect_secret_values(argv, &declared, &env) {
                Ok(supplied) => RedactSecretsOutcome {
                    outcome: outcome::code("secrets.collected"),
                    flags: None,
                    env: None,
                    sources: None,
                    values: Some(supplied.values().values().to_vec()),
                    argv: None,
                    indexes: None,
                },
                Err(_) => redact_secrets_err("/envJson"),
            }
        }
        "redact-argv" => {
            let Some(argv) = req.argv.as_deref() else {
                return redact_secrets_err("/argv");
            };
            let Some(secret_values) = req.secret_values.as_deref() else {
                return redact_secrets_err("/secretValues");
            };
            let flags = req.flags.as_deref().unwrap_or(&[]);
            let secrets = SecretSet::new(secret_values.iter().map(String::as_str));
            let (redacted, indexes) = redact_argv(argv, &secrets, flags);
            let mut out_indexes = Vec::with_capacity(indexes.len());
            for i in indexes {
                let Ok(idx) = i64::try_from(i) else {
                    return redact_secrets_err("/argv");
                };
                out_indexes.push(idx);
            }
            RedactSecretsOutcome {
                outcome: outcome::code("argv.redacted"),
                flags: None,
                env: None,
                sources: None,
                values: None,
                argv: Some(redacted),
                indexes: Some(out_indexes),
            }
        }
        _ => redact_secrets_err("/operation"),
    }
}

fn scrub_request(req: &ScrubRequest) -> ScrubOutcome {
    let how = match req.mode.as_deref() {
        None | Some("tool") => Scrub::Tool,
        Some("writer") => Scrub::Writer { verbatim: &[] },
        Some(_) => {
            return ScrubOutcome {
                outcome: outcome::pointing(outcome::PAYLOAD_INVALID, vec![String::from("/mode")]),
                value_json: None,
                found: None,
            };
        }
    };
    let Ok(value) = from_ordered_line::<Value>(&req.value_json) else {
        return ScrubOutcome {
            outcome: outcome::pointing(outcome::PAYLOAD_INVALID, vec![String::from("/valueJson")]),
            value_json: None,
            found: None,
        };
    };
    let secrets = SecretSet::new(req.secret_values.iter().map(String::as_str));
    let skip_keys: Vec<&str> = req
        .skip_keys
        .as_deref()
        .unwrap_or(&[])
        .iter()
        .map(String::as_str)
        .collect();
    let preserve_envelope = req.preserve_envelope.unwrap_or(false);
    let scrubbed_result = if preserve_envelope && let Value::Object(mut map) = value {
        let mut envelope = Map::new();
        for key in ENVELOPE_KEYS {
            if let Some(member) = map.remove(key) {
                envelope.insert(String::from(key), member);
            }
        }
        scrub_value_with_skip(&Value::Object(map), &secrets, &how, &skip_keys).map(
            |(scrubbed, pointers)| {
                let out = match scrubbed {
                    Value::Object(mut body) => {
                        for (key, member) in envelope {
                            body.insert(key, member);
                        }
                        Value::Object(body)
                    }
                    other => other,
                };
                (out, pointers)
            },
        )
    } else {
        scrub_value_with_skip(&value, &secrets, &how, &skip_keys)
    };
    let include_pointers = req.include_pointers.unwrap_or(true);
    match scrubbed_result {
        Ok((out, pointers)) => {
            let found = if include_pointers {
                if let Err(err) = check_publishable(&secrets, &pointers) {
                    return ScrubOutcome {
                        outcome: outcome::code(refusal_code(&err)),
                        value_json: None,
                        found: None,
                    };
                }
                pointers.into_iter().map(Pointer::into_text).collect()
            } else {
                Vec::new()
            };
            match render_value(&out) {
                Ok(text) => ScrubOutcome {
                    outcome: outcome::code("value.scrubbed"),
                    value_json: Some(text),
                    found: Some(found),
                },
                Err(err) => ScrubOutcome {
                    outcome: outcome::code(refusal_code(&err)),
                    value_json: None,
                    found: None,
                },
            }
        }
        Err(err) => ScrubOutcome {
            outcome: outcome::code(refusal_code(&err)),
            value_json: None,
            found: None,
        },
    }
}

fn refusal_code(err: &Refusal) -> &'static str {
    match err {
        Refusal::TooDeep => "write.too_deep",
        Refusal::Unrepresentable { .. } => "write.unrepresentable",
        _ => "write.invalid",
    }
}
