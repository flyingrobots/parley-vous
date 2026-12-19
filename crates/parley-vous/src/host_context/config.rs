//! Strict decoding and validation of `parley-vous.host-config/1` (host-local, not protocol).

use super::{
    HOST_CONFIG_FORMAT, HostIdentity, MAX_ALLOWED_ENV_VARS, MAX_CONFIGURED_SOURCES,
    NotEstablishedReason, TrustedHostConfig,
};
use serde::Deserialize;
use serde::de::{self, DeserializeSeed, Deserializer as _, MapAccess, SeqAccess, Visitor};
use std::collections::HashSet;
use std::fmt;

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

/// Validates any JSON value recursively, rejecting duplicate keys at every object level.
struct UniqueKeysValue;

impl<'de> DeserializeSeed<'de> for UniqueKeysValue {
    type Value = ();

    fn deserialize<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: de::Deserializer<'de>,
    {
        deserializer.deserialize_any(UniqueKeysVisitor)
    }
}

struct UniqueKeysVisitor;

impl<'de> Visitor<'de> for UniqueKeysVisitor {
    type Value = ();

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("any valid JSON value with unique object keys")
    }

    fn visit_bool<E>(self, _v: bool) -> Result<Self::Value, E> {
        Ok(())
    }

    fn visit_i64<E>(self, _v: i64) -> Result<Self::Value, E> {
        Ok(())
    }

    fn visit_u64<E>(self, _v: u64) -> Result<Self::Value, E> {
        Ok(())
    }

    fn visit_f64<E>(self, _v: f64) -> Result<Self::Value, E> {
        Ok(())
    }

    fn visit_str<E>(self, _v: &str) -> Result<Self::Value, E> {
        Ok(())
    }

    fn visit_unit<E>(self) -> Result<Self::Value, E> {
        Ok(())
    }

    fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
    where
        A: SeqAccess<'de>,
    {
        while seq.next_element_seed(UniqueKeysValue)?.is_some() {}
        Ok(())
    }

    fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
    where
        A: MapAccess<'de>,
    {
        let mut seen = HashSet::new();
        while let Some(key) = map.next_key::<String>()? {
            if !seen.insert(key) {
                return Err(de::Error::custom("duplicate JSON object key"));
            }
            map.next_value_seed(UniqueKeysValue)?;
        }
        Ok(())
    }
}

/// Top-level precheck: enforces root object, unique keys across the entire JSON document, and
/// extracts the top-level `"format"` string without constructing a `serde_json::Value`.
struct TopLevelPrecheck;

enum TopLevelFormat {
    MissingOrNonString,
    String(String),
}

impl<'de> Visitor<'de> for TopLevelPrecheck {
    type Value = TopLevelFormat;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a JSON object with unique keys")
    }

    fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
    where
        A: MapAccess<'de>,
    {
        let mut seen = HashSet::new();
        let mut format = TopLevelFormat::MissingOrNonString;
        while let Some(key) = map.next_key::<String>()? {
            if !seen.insert(key.clone()) {
                return Err(de::Error::custom("duplicate top-level JSON key"));
            }
            if key == "format" {
                format = map.next_value_seed(FormatOrAny)?;
            } else {
                map.next_value_seed(UniqueKeysValue)?;
            }
        }
        Ok(format)
    }
}

struct FormatOrAny;

impl<'de> DeserializeSeed<'de> for FormatOrAny {
    type Value = TopLevelFormat;

    fn deserialize<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: de::Deserializer<'de>,
    {
        deserializer.deserialize_any(FormatOrAnyVisitor)
    }
}

struct FormatOrAnyVisitor;

impl<'de> Visitor<'de> for FormatOrAnyVisitor {
    type Value = TopLevelFormat;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("format string")
    }

    fn visit_str<E>(self, v: &str) -> Result<Self::Value, E> {
        Ok(TopLevelFormat::String(v.to_owned()))
    }

    fn visit_string<E>(self, v: String) -> Result<Self::Value, E> {
        Ok(TopLevelFormat::String(v))
    }

    fn visit_bool<E>(self, _v: bool) -> Result<Self::Value, E> {
        Ok(TopLevelFormat::MissingOrNonString)
    }

    fn visit_i64<E>(self, _v: i64) -> Result<Self::Value, E> {
        Ok(TopLevelFormat::MissingOrNonString)
    }

    fn visit_u64<E>(self, _v: u64) -> Result<Self::Value, E> {
        Ok(TopLevelFormat::MissingOrNonString)
    }

    fn visit_f64<E>(self, _v: f64) -> Result<Self::Value, E> {
        Ok(TopLevelFormat::MissingOrNonString)
    }

    fn visit_unit<E>(self) -> Result<Self::Value, E> {
        Ok(TopLevelFormat::MissingOrNonString)
    }

    fn visit_seq<A>(self, seq: A) -> Result<Self::Value, A::Error>
    where
        A: SeqAccess<'de>,
    {
        UniqueKeysVisitor.visit_seq(seq)?;
        Ok(TopLevelFormat::MissingOrNonString)
    }

    fn visit_map<A>(self, map: A) -> Result<Self::Value, A::Error>
    where
        A: MapAccess<'de>,
    {
        UniqueKeysVisitor.visit_map(map)?;
        Ok(TopLevelFormat::MissingOrNonString)
    }
}

fn precheck_json_and_format(text: &str) -> Result<String, NotEstablishedReason> {
    let mut de = serde_json::Deserializer::from_str(text);
    let format = de
        .deserialize_map(TopLevelPrecheck)
        .map_err(|_| NotEstablishedReason::ConfigMalformed)?;
    de.end()
        .map_err(|_| NotEstablishedReason::ConfigMalformed)?;
    match format {
        TopLevelFormat::String(value) => Ok(value),
        TopLevelFormat::MissingOrNonString => Err(NotEstablishedReason::ConfigMalformed),
    }
}

pub(super) fn parse_and_validate(
    bytes: &[u8],
    identity: &HostIdentity,
) -> Result<TrustedHostConfig, NotEstablishedReason> {
    let text = std::str::from_utf8(bytes).map_err(|_| NotEstablishedReason::ConfigMalformed)?;

    // Pass 1: enforce valid JSON with unique keys at every nesting level and verify top-level
    // `format` directly from raw text (never via `serde_json::Value`).
    let format = precheck_json_and_format(text)?;
    if format != HOST_CONFIG_FORMAT {
        return Err(NotEstablishedReason::UnsupportedFormat);
    }

    // Pass 2: deserialize strictly from the original JSON text so typed fields like `uid: u32`
    // cannot be satisfied by `serde_json`'s `arbitrary_precision` internal map representation.
    let raw: RawHostConfig =
        serde_json::from_str(text).map_err(|_| NotEstablishedReason::ConfigMalformed)?;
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
