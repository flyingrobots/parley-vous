//! Strict decoding and validation of `parley-vous.host-config/1` (host-local, not protocol).

use super::{
    HOST_CONFIG_FORMAT, HostIdentity, MAX_ALLOWED_ENV_VARS, MAX_CONFIGURED_SOURCES,
    NotEstablishedReason, TrustedHostConfig,
};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawHostConfig {
    format: String,
    local_user: RawLocalUserConfig,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawLocalUserConfig {
    enabled: bool,
    #[serde(default)]
    uid: Option<u32>,
    #[serde(default)]
    user: Option<String>,
    #[serde(default)]
    sources: Vec<String>,
    #[serde(default)]
    allow_env_vars: Vec<String>,
    #[serde(default)]
    allow_builtin_discovery: bool,
}

pub(super) fn parse_and_validate(
    bytes: &[u8],
    identity: &HostIdentity,
) -> Result<TrustedHostConfig, NotEstablishedReason> {
    let text = std::str::from_utf8(bytes).map_err(|_| NotEstablishedReason::ConfigMalformed)?;
    let value: serde_json::Value =
        serde_json::from_str(text).map_err(|_| NotEstablishedReason::ConfigMalformed)?;
    let object = value
        .as_object()
        .ok_or(NotEstablishedReason::ConfigMalformed)?;
    let format = object
        .get("format")
        .and_then(serde_json::Value::as_str)
        .ok_or(NotEstablishedReason::ConfigMalformed)?;
    if format != HOST_CONFIG_FORMAT {
        return Err(NotEstablishedReason::UnsupportedFormat);
    }

    let raw: RawHostConfig =
        serde_json::from_value(value).map_err(|_| NotEstablishedReason::ConfigMalformed)?;
    if raw.format != HOST_CONFIG_FORMAT {
        return Err(NotEstablishedReason::UnsupportedFormat);
    }

    if !raw.local_user.enabled {
        return Err(NotEstablishedReason::LocalUserDisabled);
    }

    if let Some(claimed_uid) = raw.local_user.uid
        && claimed_uid != identity.euid
    {
        return Err(NotEstablishedReason::ClaimedIdentityMismatch);
    }

    if let Some(claimed_user) = raw.local_user.user.as_deref()
        && (claimed_user.is_empty() || identity.user_name.as_deref() != Some(claimed_user))
    {
        return Err(NotEstablishedReason::ClaimedIdentityMismatch);
    }

    if raw.local_user.sources.len() > MAX_CONFIGURED_SOURCES {
        return Err(NotEstablishedReason::ConfigMalformed);
    }
    for source in &raw.local_user.sources {
        if !is_valid_absolute_path(source) {
            return Err(NotEstablishedReason::ConfigMalformed);
        }
    }

    if raw.local_user.allow_env_vars.len() > MAX_ALLOWED_ENV_VARS {
        return Err(NotEstablishedReason::ConfigMalformed);
    }
    for name in &raw.local_user.allow_env_vars {
        if !is_valid_env_name(name) {
            return Err(NotEstablishedReason::ConfigMalformed);
        }
    }

    Ok(TrustedHostConfig::new(
        raw.local_user.sources,
        raw.local_user.allow_env_vars,
        raw.local_user.allow_builtin_discovery,
    ))
}

pub(super) fn is_valid_absolute_path(path: &str) -> bool {
    let Some(rest) = path.strip_prefix('/') else {
        return false;
    };
    if rest.contains('\0') {
        return false;
    }
    if rest.is_empty() {
        return true;
    }
    rest.split('/')
        .all(|segment| !matches!(segment, "" | "." | ".."))
}

fn is_valid_env_name(name: &str) -> bool {
    let mut bytes = name.bytes();
    let Some(first) = bytes.next() else {
        return false;
    };
    if !(first.is_ascii_alphabetic() || first == b'_') {
        return false;
    }
    bytes.all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
}
