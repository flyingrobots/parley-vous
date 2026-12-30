//! This module owns policy-first source fixing and authorization before any evidence listing,
//! open or probe (RFC 0001 C4, contracts rulings U2, V1 and W1; flyingrobots/parley-vous#581).
//!
//! No read has a default policy, and no policy is ever read from the environment. Before any
//! filesystem call is made, [`fix_sources`] checks the three typed refusals in contract order:
//!
//! 1. `authority.policy_required` — no policy was explicitly selected.
//! 2. `authority.policy_unsupported` — the reader does not implement the selected policy or its
//!    version (the first release implements only `local-user` version `1.0.0`).
//! 3. `authority.policy_not_applicable` — the host did not establish that the selected policy
//!    applies, or no permitted source selection mechanism yields any source.
//!
//! [`fix_sources`] accepts no [`Filesystem`] port, so it is structurally impossible for it to
//! list, open, or probe a source before returning an [`AdmittedSources`] witness.

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use serde_json::Map;

use super::answer::{QueryError, QueryOptions, QueryOutcome, query_with_profile};
use super::direct::{RunsLoad, load_runs_admitted};
use super::file::{FileRead, ReadError, ReadOptions, read_receipt_file, resolve_read_path};
use super::lines::{Split, read_lines};
use super::load::{Load, LoadOptions, load_for_admitted};
use super::locate::{
    Loaded, LocateError, LocateOptions, Located, Placed, locate_receipt_files_admitted,
    read_located_admitted, receipt_locations_admitted,
};
use super::open::{OpenOutcome, OpenRequest, open_records_with_profile};
use super::query::QueryRequest;
use crate::location::{join, normalise, resolve_cwd, state_base};
use crate::messages::{Authority, PolicyRef, RequestedAuthority};
use crate::port::{Clock, Environment, Filesystem, FsError, Randomness, Streams};

/// The single authority policy identifier implemented in the first release.
pub const LOCAL_USER_POLICY_ID: &str = "local-user";

/// The single authority policy version implemented in the first release.
pub const LOCAL_USER_POLICY_VERSION: &str = "1.0.0";

/// Effective disclosure value applied under `local-user`.
pub const LOCAL_USER_DISCLOSURE: &str = "authorized_scope";

/// Effective narrowing value applied under `local-user`.
pub const LOCAL_USER_NARROWING: &str = "none";

/// Fixed, store-independent instruction appended to authority refusals for a local user.
const LOCAL_USER_REMEDY_SOURCES: &str = "configure trusted sources in <pw_dir>/.config/parley-vous/host.json (format parley-vous.host-config/1), enable an environment variable or built-in discovery there, or pass an explicit source argument with the read";

/// The three typed authority refusal codes, checked in this exact order (RFC 0001 U2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthorityRefusalCode {
    /// `authority.policy_required`: no policy was explicitly selected.
    PolicyRequired,
    /// `authority.policy_unsupported`: the selected policy or version is not implemented.
    PolicyUnsupported,
    /// `authority.policy_not_applicable`: the host did not establish that the policy applies, or
    /// no permitted source selection mechanism yielded any source.
    PolicyNotApplicable,
}

impl AuthorityRefusalCode {
    /// The stable wire/diagnostic code string.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::PolicyRequired => "authority.policy_required",
            Self::PolicyUnsupported => "authority.policy_unsupported",
            Self::PolicyNotApplicable => "authority.policy_not_applicable",
        }
    }
}

impl fmt::Display for AuthorityRefusalCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A typed refusal returned before any evidence source is listed, opened, or probed.
///
/// Both `problem` and `remedy` are fixed functions of the refusal code, request, and host
/// configuration alone; they never depend on anything inside any source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthorityRefusal {
    /// The stable refusal code.
    pub code: AuthorityRefusalCode,
    /// Fixed explanation of why the read was refused.
    pub problem: String,
    /// Fixed instruction telling a local user how to configure or select sources explicitly.
    pub remedy: String,
    /// Governing specification/contract reference.
    pub section: &'static str,
}

impl AuthorityRefusal {
    /// Constructs an `authority.policy_required` refusal.
    pub fn policy_required() -> Self {
        Self {
            code: AuthorityRefusalCode::PolicyRequired,
            problem: String::from(
                "no authority policy was explicitly selected; there is no default policy for any read",
            ),
            remedy: format!(
                "select a policy explicitly (for example, --policy {LOCAL_USER_POLICY_ID} or RequestedAuthority source \"named\" with policy {LOCAL_USER_POLICY_ID}@{LOCAL_USER_POLICY_VERSION}), and {LOCAL_USER_REMEDY_SOURCES}"
            ),
            section: "C4, U2",
        }
    }

    /// Constructs an `authority.policy_unsupported` refusal.
    pub fn policy_unsupported(id: &str, version: &str) -> Self {
        Self {
            code: AuthorityRefusalCode::PolicyUnsupported,
            problem: format!(
                "authority policy {id}@{version} is not implemented by this reader; only {LOCAL_USER_POLICY_ID}@{LOCAL_USER_POLICY_VERSION} is supported"
            ),
            remedy: format!(
                "select {LOCAL_USER_POLICY_ID}@{LOCAL_USER_POLICY_VERSION}, and {LOCAL_USER_REMEDY_SOURCES}"
            ),
            section: "C4, U2",
        }
    }

    /// Constructs an `authority.policy_not_applicable` refusal.
    pub fn policy_not_applicable(reason: &str) -> Self {
        Self {
            code: AuthorityRefusalCode::PolicyNotApplicable,
            problem: format!("authority policy {LOCAL_USER_POLICY_ID} does not apply: {reason}"),
            remedy: String::from(LOCAL_USER_REMEDY_SOURCES),
            section: "C4, V1, W1",
        }
    }
}

impl fmt::Display for AuthorityRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {} ({})", self.code, self.problem, self.remedy)
    }
}

impl core::error::Error for AuthorityRefusal {}

/// What authority policy the caller explicitly selected for a read.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum AuthoritySelection {
    /// No policy was selected (`source: "none"` or omitted).
    #[default]
    None,
    /// The caller explicitly named a policy and version (`source: "named"`).
    Named {
        /// Policy identifier (e.g. `"local-user"`).
        id: String,
        /// Policy version (e.g. `"1.0.0"`).
        version: String,
    },
    /// An unrecognized `RequestedAuthority.source` value.
    Unknown(String),
}

impl AuthoritySelection {
    /// Convenience constructor for the first release's `local-user@1.0.0` policy.
    pub fn local_user() -> Self {
        Self::Named {
            id: String::from(LOCAL_USER_POLICY_ID),
            version: String::from(LOCAL_USER_POLICY_VERSION),
        }
    }

    /// Converts a wire [`RequestedAuthority`] member into an [`AuthoritySelection`].
    pub fn from_requested(requested: &RequestedAuthority) -> Self {
        match requested.source.as_str() {
            "none" => Self::None,
            "named" => match &requested.policy {
                Some(policy) => Self::Named {
                    id: policy.id.clone(),
                    version: policy.version.clone(),
                },
                None => Self::None,
            },
            other => Self::Unknown(String::from(other)),
        }
    }
}

/// Validated settings from a host-trusted configuration (V1, W1; not wire protocol).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HostPolicyConfig {
    /// Absolute source paths explicitly admitted by the trusted host configuration.
    pub sources: Vec<String>,
    /// Environment variable names explicitly enabled by the trusted host configuration.
    pub allow_env_vars: Vec<String>,
    /// Whether built-in discovery (cwd, `XDG_STATE_HOME`, home dir) is explicitly enabled.
    pub allow_builtin_discovery: bool,
}

/// Whether the host independently established the local user's authority context (T8b1 / #580).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HostAuthorityState {
    /// The host established the context and loaded its trusted configuration.
    Established(HostPolicyConfig),
    /// The host did not establish the context, with the typed reason code from T8b1.
    NotEstablished {
        /// Stable reason code (e.g. `config_absent`, `untrusted_file_permissions`).
        reason: String,
    },
}

/// Source selection requested by the caller for a read (V1, W1).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SourceSelection {
    /// Explicit source paths supplied by the caller with this read.
    pub explicit_sources: Vec<String>,
    /// Optional environment variable name whose value names source path(s).
    /// Admitted only when listed in [`HostPolicyConfig::allow_env_vars`].
    pub env_var: Option<String>,
    /// Whether the caller requests built-in discovery (cwd, `XDG_STATE_HOME`, home dir).
    /// Admitted only when [`HostPolicyConfig::allow_builtin_discovery`] is `true`.
    pub builtin_discovery: bool,
}

impl SourceSelection {
    /// No source selection mechanisms requested.
    pub fn none() -> Self {
        Self::default()
    }

    /// Explicit source paths supplied with the read.
    pub fn explicit(sources: Vec<String>) -> Self {
        Self {
            explicit_sources: sources,
            env_var: None,
            builtin_discovery: false,
        }
    }

    /// Select sources from the named environment variable (requires opt-in in host config).
    pub fn env_var(name: impl Into<String>) -> Self {
        Self {
            explicit_sources: Vec::new(),
            env_var: Some(name.into()),
            builtin_discovery: false,
        }
    }

    /// Request built-in discovery (requires opt-in in host config).
    pub fn builtin_discovery() -> Self {
        Self {
            explicit_sources: Vec::new(),
            env_var: None,
            builtin_discovery: true,
        }
    }
}

/// Internal representation of which runs the effective policy withholds (contracts Table 3d row 1).
///
/// Always [`RunWithholding::None`] for every shipped policy (`local-user` excludes nothing).
/// The `Runs` variant exists only in unit tests to exercise Table 3d against the real reader
/// implementation without making any withholding policy selectable from any released entry point.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
enum RunWithholding {
    #[default]
    None,
    #[cfg(test)]
    Runs(BTreeSet<String>),
}

/// Unforgeable witness that policy selection, host context, and source selection all passed before
/// any listing, open, or probe. Created only by [`fix_sources`].
#[derive(Debug, Clone, PartialEq)]
pub struct AdmittedSources {
    policy: PolicyRef,
    sources: Vec<String>,
    builtin_roots: Vec<String>,
    builtin_cwd: Option<String>,
    allow_builtin_discovery: bool,
    withholding: RunWithholding,
}

impl AdmittedSources {
    /// The policy selected and applied (`local-user@1.0.0` in the first release).
    pub fn policy(&self) -> &PolicyRef {
        &self.policy
    }

    /// Fixed, deduplicated, normalized source paths admitted for this read.
    pub fn sources(&self) -> &[String] {
        &self.sources
    }

    /// Whether built-in discovery was explicitly enabled by trusted config and requested.
    pub fn allow_builtin_discovery(&self) -> bool {
        self.allow_builtin_discovery
    }

    /// The single `cwd` reading captured when fixing built-in discovery roots, so downstream
    /// callers reuse it rather than re-reading a potentially moving working directory.
    pub(super) fn builtin_cwd(&self) -> Option<&str> {
        self.builtin_cwd.as_deref()
    }

    /// Effective disclosure value (`authorized_scope` for `local-user`).
    pub const fn disclosure(&self) -> &'static str {
        LOCAL_USER_DISCLOSURE
    }

    /// Effective narrowing value (`none` for `local-user`; `possible` when the effective policy
    /// may withhold runs, per contracts Table 3a-iv row 1).
    pub fn narrowing(&self) -> &'static str {
        if self.withholds_runs() {
            "possible"
        } else {
            LOCAL_USER_NARROWING
        }
    }

    /// Decides whether `run` is withheld under the effective policy (contracts Table 3d row 1).
    ///
    /// This is the **single** statement of the withheld-run rule in the reader. Every component
    /// (window filtering, run entries, accounting, evidence identity, fold, ranking, warnings,
    /// drill-down) consults this boundary. The decision depends only on the effective policy and
    /// permitted query context, never on whether a record is held.
    pub fn is_run_withheld(&self, run: &str) -> bool {
        let _ = run;
        match &self.withholding {
            RunWithholding::None => false,
            #[cfg(test)]
            RunWithholding::Runs(runs) => runs.contains(run),
        }
    }

    /// Whether this policy withholds any run's entry (contracts Table 3d rows 5 & 6).
    pub fn withholds_runs(&self) -> bool {
        match &self.withholding {
            RunWithholding::None => false,
            #[cfg(test)]
            RunWithholding::Runs(runs) => !runs.is_empty(),
        }
    }

    /// The policy's identity disclosure mode (contracts Table 2; Table 3d row 5).
    ///
    /// A policy that withholds any run's entry is a withholding policy for identity:
    /// `withheld` in every answer under it, whatever is held.
    pub fn identity_mode(&self) -> super::evidence::IdentityMode {
        if self.withholds_runs() {
            super::evidence::IdentityMode::Withhold
        } else {
            super::evidence::IdentityMode::Disclose
        }
    }

    /// Whether `defect` is attributed to a withheld run by coordinates readable without its
    /// content (its `run` field or the `<run>.jsonl` file name), per contracts Table 3d row 3.
    pub(crate) fn is_defect_withheld(&self, defect: &super::defect::Defect) -> bool {
        if !self.withholds_runs() {
            return false;
        }
        if let Some(run) = defect.run.as_deref()
            && self.is_run_withheld(run)
        {
            return true;
        }
        defect
            .file
            .rsplit('/')
            .next()
            .and_then(|name| name.strip_suffix(".jsonl"))
            .is_some_and(|run| self.is_run_withheld(run))
    }

    /// Test-only constructor injecting a withholding policy through the internal testing boundary.
    ///
    /// Compiled only under `#[cfg(test)]`; unreachable from any released entry point, CLI flag,
    /// environment variable, configuration file, or public policy registry.
    #[cfg(test)]
    pub(crate) fn for_test_with_withheld_runs(
        sources: Vec<String>,
        withheld_runs: BTreeSet<String>,
    ) -> Self {
        Self {
            policy: PolicyRef {
                id: String::from("test-withhold"),
                version: String::from("1.0.0"),
                extra: Map::new(),
            },
            sources,
            builtin_roots: Vec::new(),
            builtin_cwd: None,
            allow_builtin_discovery: false,
            withholding: RunWithholding::Runs(withheld_runs),
        }
    }

    /// Whether `path` is within the admitted source set for this read.
    ///
    /// `path` must be an absolute, valid path that equals one of the admitted roots or lies
    /// beneath one of them as a directory boundary prefix (`/store/a` admits `/store/a/run.jsonl`
    /// but not `/store/ab/run.jsonl`). When `allow_builtin_discovery` is `true`, the computed
    /// builtin repository and state roots are admitted alongside `sources`; arbitrary unrelated
    /// filesystem paths are never admitted.
    pub fn admits(&self, path: &str) -> bool {
        if !path.starts_with('/') {
            return false;
        }
        let Ok(target) = normalise("/", path) else {
            return false;
        };
        let within = |allowed: &String| {
            let root = allowed.trim_end_matches('/');
            if root.is_empty() {
                target.starts_with('/')
            } else {
                target == root
                    || target
                        .strip_prefix(root)
                        .is_some_and(|rest| rest.starts_with('/'))
            }
        };
        self.sources.iter().any(within)
            || (self.allow_builtin_discovery && self.builtin_roots.iter().any(within))
    }

    /// Builds the wire `RequestedAuthority` recorded on `parley-vous.query`.
    pub fn to_requested_authority(&self) -> RequestedAuthority {
        RequestedAuthority {
            source: String::from("named"),
            policy: Some(self.policy.clone()),
            extra: Map::new(),
        }
    }

    /// Builds the wire effective `Authority` recorded on `parley-vous.lens`.
    /// Never copies `asker.on_behalf_of`.
    pub fn to_effective_authority(&self) -> Authority {
        Authority {
            policy: self.policy.clone(),
            disclosure: String::from(LOCAL_USER_DISCLOSURE),
            narrowing: String::from(self.narrowing()),
            extra: Map::new(),
        }
    }
}

fn push_unique_source(
    out: &mut Vec<String>,
    seen: &mut BTreeSet<String>,
    raw: &str,
) -> Result<(), AuthorityRefusal> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(());
    }
    if !trimmed.starts_with('/') {
        return Err(AuthorityRefusal::policy_not_applicable(
            "admitted source paths must be absolute",
        ));
    }
    let normalized = normalise("/", trimmed).map_err(|_| {
        AuthorityRefusal::policy_not_applicable("admitted source path is not valid")
    })?;
    if seen.insert(normalized.clone()) {
        out.push(normalized);
    }
    Ok(())
}

/// Checks policy selection, host context, and source selection in exact contract order (U2, V1,
/// W1) and fixes the admitted sources before any listing, open, or probe.
///
/// Takes no [`Filesystem`] port, so nothing can be listed, opened, or probed here.
/// Never reads a policy from the environment; only reads a source variable that the trusted host
/// configuration explicitly enables.
///
/// # Errors
///
/// Returns the first applicable [`AuthorityRefusal`]:
/// 1. [`AuthorityRefusalCode::PolicyRequired`]
/// 2. [`AuthorityRefusalCode::PolicyUnsupported`]
/// 3. [`AuthorityRefusalCode::PolicyNotApplicable`]
pub fn fix_sources(
    env: &impl Environment,
    selection: &AuthoritySelection,
    host: &HostAuthorityState,
    sources: &SourceSelection,
) -> Result<AdmittedSources, AuthorityRefusal> {
    fix_sources_with_cwd(env, None, selection, host, sources)
}

fn fix_sources_with_cwd(
    env: &impl Environment,
    cwd: Option<&str>,
    selection: &AuthoritySelection,
    host: &HostAuthorityState,
    sources: &SourceSelection,
) -> Result<AdmittedSources, AuthorityRefusal> {
    // 1. Policy explicitly selected?
    let (id, version) = match selection {
        AuthoritySelection::None => return Err(AuthorityRefusal::policy_required()),
        AuthoritySelection::Unknown(other) => {
            return Err(AuthorityRefusal::policy_unsupported(other, ""));
        }
        AuthoritySelection::Named { id, version } => (id.as_str(), version.as_str()),
    };

    // 2. Policy and version supported by this reader?
    if id != LOCAL_USER_POLICY_ID || version != LOCAL_USER_POLICY_VERSION {
        return Err(AuthorityRefusal::policy_unsupported(id, version));
    }

    // 3. Host context established and sources permitted by V1/W1?
    let config = match host {
        HostAuthorityState::Established(config) => config,
        HostAuthorityState::NotEstablished { reason } => {
            return Err(AuthorityRefusal::policy_not_applicable(reason));
        }
    };

    let mut admitted = Vec::new();
    let mut seen = BTreeSet::new();

    // Mechanism 1: caller's explicit source argument(s).
    for src in &sources.explicit_sources {
        push_unique_source(&mut admitted, &mut seen, src)?;
    }

    // Mechanism 2: sources in the trusted host configuration.
    for src in &config.sources {
        push_unique_source(&mut admitted, &mut seen, src)?;
    }

    // Mechanism 3: environment variable explicitly enabled by trusted host configuration.
    if let Some(var_name) = &sources.env_var {
        if !config
            .allow_env_vars
            .iter()
            .any(|allowed| allowed == var_name)
        {
            return Err(AuthorityRefusal::policy_not_applicable(
                "environment variable source selection is not enabled by the trusted host configuration",
            ));
        }
        if let Ok(Some(value)) = env.var(var_name) {
            for part in value.split(':') {
                push_unique_source(&mut admitted, &mut seen, part)?;
            }
        }
    }

    // Mechanism 4 (W1): built-in discovery only when explicitly enabled by trusted host config.
    if sources.builtin_discovery && !config.allow_builtin_discovery {
        return Err(AuthorityRefusal::policy_not_applicable(
            "built-in discovery (cwd, XDG_STATE_HOME, home directory) is not enabled by the trusted host configuration",
        ));
    }

    let allow_builtin_discovery = sources.builtin_discovery && config.allow_builtin_discovery;

    if admitted.is_empty() && !allow_builtin_discovery {
        return Err(AuthorityRefusal::policy_not_applicable(
            "no permitted source selection mechanism yielded any source",
        ));
    }

    let mut builtin_roots = Vec::new();
    let mut builtin_cwd = None;
    if allow_builtin_discovery {
        let mut builtin_seen = BTreeSet::new();
        if let Ok(resolved) = resolve_cwd(env, cwd) {
            let repo = join(&resolved, ".parley-vous/receipts");
            let _ = push_unique_source(&mut builtin_roots, &mut builtin_seen, &repo);
            builtin_cwd = Some(resolved);
        }
        if let Ok(Some(base)) = state_base(env) {
            let state_root = join(&base, "parley-vous");
            let _ = push_unique_source(&mut builtin_roots, &mut builtin_seen, &state_root);
        }
    }

    Ok(AdmittedSources {
        policy: PolicyRef {
            id: String::from(LOCAL_USER_POLICY_ID),
            version: String::from(LOCAL_USER_POLICY_VERSION),
            extra: Map::new(),
        },
        sources: admitted,
        builtin_roots,
        builtin_cwd,
        allow_builtin_discovery,
        withholding: RunWithholding::None,
    })
}

/// Authorized `read_lines`: checks policy, host context, and source scope before opening `path`.
///
/// # Errors
///
/// Returns [`AuthorityRefusal`] before touching `fs` if the check fails or `path` is outside the
/// admitted sources.
pub fn read_lines_authorized(
    fs: &impl Filesystem,
    env: &impl Environment,
    selection: &AuthoritySelection,
    host: &HostAuthorityState,
    sources: &SourceSelection,
    path: &str,
) -> Result<Result<Split, FsError>, AuthorityRefusal> {
    let admitted = fix_sources(env, selection, host, sources)?;
    if !admitted.admits(path) {
        return Err(AuthorityRefusal::policy_not_applicable(
            "requested file path is outside the admitted sources",
        ));
    }
    Ok(read_lines(fs, path))
}

/// Authorized `read_receipt_file`: checks policy, host context, and source scope before touching `fs`.
///
/// # Errors
///
/// Returns [`AuthorityRefusal`] before touching `fs` if the check fails or `path` is outside the
/// admitted sources.
pub fn read_receipt_file_authorized(
    fs: &impl Filesystem,
    env: &impl Environment,
    selection: &AuthoritySelection,
    host: &HostAuthorityState,
    sources: &SourceSelection,
    path: &str,
    opts: &ReadOptions,
) -> Result<Result<FileRead, ReadError>, AuthorityRefusal> {
    let admitted = fix_sources_with_cwd(env, opts.cwd.as_deref(), selection, host, sources)?;
    let effective_cwd = admitted.builtin_cwd().or(opts.cwd.as_deref());
    let resolved = match resolve_read_path(env, effective_cwd, path) {
        Ok(resolved) => resolved,
        Err(err) => return Ok(Err(err)),
    };
    if !admitted.admits(&resolved) {
        return Err(AuthorityRefusal::policy_not_applicable(
            "requested receipt file is outside the admitted sources",
        ));
    }
    Ok(read_receipt_file(fs, env, &resolved, opts))
}

/// Authorized `receipt_locations`: checks policy and host context before
/// probing any location, and probes only locations within `admitted`.
///
/// # Errors
///
/// Returns [`AuthorityRefusal`] before touching `fs` if the check fails.
pub fn receipt_locations_authorized(
    fs: &impl Filesystem,
    env: &impl Environment,
    selection: &AuthoritySelection,
    host: &HostAuthorityState,
    sources: &SourceSelection,
    cwd: Option<&str>,
) -> Result<Result<Placed, LocateError>, AuthorityRefusal> {
    let admitted = fix_sources_with_cwd(env, cwd, selection, host, sources)?;
    Ok(receipt_locations_admitted(fs, env, cwd, &admitted))
}

/// Authorized `locate_receipt_files`: checks policy and host context
/// before listing any directory, and lists only locations within `admitted`.
///
/// # Errors
///
/// Returns [`AuthorityRefusal`] before touching `fs` if the check fails.
pub fn locate_receipt_files_authorized(
    fs: &impl Filesystem,
    env: &impl Environment,
    selection: &AuthoritySelection,
    host: &HostAuthorityState,
    sources: &SourceSelection,
    opts: &LocateOptions,
) -> Result<Result<Located, LocateError>, AuthorityRefusal> {
    let admitted = fix_sources_with_cwd(env, opts.cwd.as_deref(), selection, host, sources)?;
    Ok(locate_receipt_files_admitted(fs, env, opts, &admitted))
}

/// Authorized `read_located`: checks policy and host context before listing
/// or reading anything, and reads only files within `admitted`.
///
/// # Errors
///
/// Returns [`AuthorityRefusal`] before touching `fs` if the check fails.
pub fn read_located_authorized(
    fs: &impl Filesystem,
    env: &impl Environment,
    selection: &AuthoritySelection,
    host: &HostAuthorityState,
    sources: &SourceSelection,
    opts: &LocateOptions,
) -> Result<Result<Loaded, LocateError>, AuthorityRefusal> {
    let admitted = fix_sources_with_cwd(env, opts.cwd.as_deref(), selection, host, sources)?;
    Ok(read_located_admitted(fs, env, opts, &admitted))
}

/// Authorized `load_receipts`: checks policy and host context before listing
/// or reading anything, and loads only files within `admitted`.
///
/// # Errors
///
/// Returns [`AuthorityRefusal`] before touching `fs` if the check fails.
pub fn load_receipts_authorized(
    fs: &impl Filesystem,
    env: &impl Environment,
    selection: &AuthoritySelection,
    host: &HostAuthorityState,
    sources: &SourceSelection,
    opts: &LoadOptions,
) -> Result<Result<Load, LocateError>, AuthorityRefusal> {
    let admitted = fix_sources_with_cwd(env, opts.locate.cwd.as_deref(), selection, host, sources)?;
    Ok(load_for_admitted(
        fs,
        env,
        opts,
        super::NumberProfile::Exact,
        Some(&admitted),
    ))
}

/// Authorized `load_runs`: checks policy and host context before listing or
/// reading anything, and loads only runs from files within `admitted`.
///
/// # Errors
///
/// Returns [`AuthorityRefusal`] before touching `fs` if the check fails.
pub fn load_runs_authorized(
    fs: &impl Filesystem,
    env: &impl Environment,
    selection: &AuthoritySelection,
    host: &HostAuthorityState,
    sources: &SourceSelection,
    opts: &LoadOptions,
    runs: &BTreeSet<String>,
) -> Result<Result<RunsLoad, LocateError>, AuthorityRefusal> {
    let admitted = fix_sources_with_cwd(env, opts.locate.cwd.as_deref(), selection, host, sources)?;
    Ok(load_runs_admitted(
        fs,
        env,
        opts,
        runs,
        None,
        super::NumberProfile::Exact,
        Some(&admitted),
    ))
}

/// Authorized `query_receipts`: checks policy and host context BEFORE
/// starting the read's run (so neither writer-side retention nor any listing precedes a refusal),
/// records the selected authority on the query and lens, and reads only within `admitted`.
///
/// # Errors
///
/// Returns [`AuthorityRefusal`] before touching `fs` or starting any run if the check fails.
#[allow(
    clippy::too_many_arguments,
    reason = "authorized read entry point forwards host ports alongside explicit policy, host state, and source selection"
)]
pub fn query_receipts_authorized<F, E, C, R, S>(
    fs: &mut F,
    env: &E,
    clock: &mut C,
    randomness: &mut R,
    streams: &mut S,
    request: &QueryRequest,
    opts: &QueryOptions,
    selection: &AuthoritySelection,
    host: &HostAuthorityState,
    sources: &SourceSelection,
) -> Result<Result<QueryOutcome, QueryError>, AuthorityRefusal>
where
    F: Filesystem,
    E: Environment,
    C: Clock,
    R: Randomness,
    S: Streams,
{
    let admitted = fix_sources(env, selection, host, sources)?;
    Ok(query_with_profile(
        fs,
        env,
        clock,
        randomness,
        streams,
        request,
        (opts, super::NumberProfile::Exact, false),
        Some(&admitted),
    ))
}

/// Authorized `open_records`: checks policy and host context BEFORE starting
/// the drill-down's run (so neither writer-side retention nor any listing precedes a refusal),
/// records the selected authority on the query, and reads only within `admitted`.
///
/// # Errors
///
/// Returns [`AuthorityRefusal`] before touching `fs` or starting any run if the check fails.
#[allow(
    clippy::too_many_arguments,
    reason = "authorized drill-down entry point forwards host ports alongside explicit policy, host state, and source selection"
)]
pub fn open_records_authorized<F, E, C, R, S>(
    fs: &mut F,
    env: &E,
    clock: &mut C,
    randomness: &mut R,
    streams: &mut S,
    request: &OpenRequest,
    opts: &QueryOptions,
    selection: &AuthoritySelection,
    host: &HostAuthorityState,
    sources: &SourceSelection,
) -> Result<Result<OpenOutcome, QueryError>, AuthorityRefusal>
where
    F: Filesystem,
    E: Environment,
    C: Clock,
    R: Randomness,
    S: Streams,
{
    let admitted = fix_sources(env, selection, host, sources)?;
    Ok(open_records_with_profile(
        fs,
        env,
        clock,
        randomness,
        streams,
        request,
        (opts, super::NumberProfile::Exact),
        Some(&admitted),
    ))
}
