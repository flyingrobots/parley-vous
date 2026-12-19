//! This module owns establishing the local user's host authority context independently of any
//! read request (RFC 0001 C4, contracts rulings U2, V1 and W1; flyingrobots/parley-vous#580).
//!
//! Launching the `parley-vous` command does not establish a local-user authority context, and
//! neither does a caller supplying a path or setting inherited environment variables (`$HOME`,
//! `$XDG_CONFIG_HOME`, `$XDG_STATE_HOME`, `cwd`). Instead, [`establish_local_user_context`] takes
//! no request inputs: on Unix it inspects kernel process credentials, queries the OS `passwd`
//! database for the effective UID's authoritative home directory, verifies the ancestor chain and
//! owner-only permissions down to `<pw_dir>/.config/parley-vous/host.json`, and parses the strict
//! host-local configuration format (`parley-vous.host-config/1`).
//!
//! On platforms where no equivalent OS-verified host check is implemented, the check reports
//! [`NotEstablishedReason::UnsupportedPlatform`].
//!
//! Neither the host configuration format nor the filesystem trust checks are wire protocol;
//! `local-user` is not a multi-tenant authorization mechanism.

mod config;
#[cfg(unix)]
mod unix;

use std::fmt;

/// The single recognized host-local configuration format version (not protocol).
pub const HOST_CONFIG_FORMAT: &str = "parley-vous.host-config/1";

/// Fixed path of the host-trusted configuration relative to the OS `passwd` home directory.
pub const HOST_CONFIG_RELATIVE_PATH: &str = ".config/parley-vous/host.json";

/// Maximum accepted size in bytes of `host.json`.
pub const MAX_HOST_CONFIG_BYTES: usize = 65_536;

/// Maximum number of configured source directories allowed in `host.json`.
pub const MAX_CONFIGURED_SOURCES: usize = 64;

/// Maximum number of explicitly opted-in environment variable names allowed in `host.json`.
pub const MAX_ALLOWED_ENV_VARS: usize = 32;

/// Authoritative host-owned OS identity snapshot.
///
/// Contains only operating-system process credentials and the OS `passwd` entry for the effective
/// user — never any read request field, CLI argument, working directory, or environment variable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostIdentity {
    /// Real user ID (`getuid`).
    pub uid: u32,
    /// Effective user ID (`geteuid`).
    pub euid: u32,
    /// Real group ID (`getgid`).
    pub gid: u32,
    /// Effective group ID (`getegid`).
    pub egid: u32,
    /// Authoritative OS user name (`pw_name`), if available.
    pub user_name: Option<String>,
    /// Authoritative OS home directory (`pw_dir`, absolute path), if available.
    pub home_dir: Option<String>,
}

/// Validated settings loaded from a host-trusted `host.json` configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrustedHostConfig {
    sources: Vec<String>,
    allow_env_vars: Vec<String>,
    allow_builtin_discovery: bool,
}

impl TrustedHostConfig {
    pub(crate) fn new(
        sources: Vec<String>,
        allow_env_vars: Vec<String>,
        allow_builtin_discovery: bool,
    ) -> Self {
        Self {
            sources,
            allow_env_vars,
            allow_builtin_discovery,
        }
    }

    /// Absolute source paths explicitly admitted by the trusted host configuration (V1).
    pub fn sources(&self) -> &[String] {
        &self.sources
    }

    /// Environment variable names explicitly enabled by the trusted host configuration (V1).
    pub fn allow_env_vars(&self) -> &[String] {
        &self.allow_env_vars
    }

    /// Whether built-in discovery is explicitly enabled by the trusted host configuration (W1).
    pub fn allow_builtin_discovery(&self) -> bool {
        self.allow_builtin_discovery
    }
}

/// An established local-user authority context witnessed by [`establish_local_user_context`].
///
/// This type has no public constructor: only the zero-argument OS host check can mint one.
#[must_use]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalUserContext {
    uid: u32,
    user_name: Option<String>,
    config: TrustedHostConfig,
}

impl LocalUserContext {
    /// Effective OS user ID for which the context was established.
    pub fn uid(&self) -> u32 {
        self.uid
    }

    /// Authoritative OS user name (`pw_name`), if present in `passwd`.
    pub fn user_name(&self) -> Option<&str> {
        self.user_name.as_deref()
    }

    /// Validated host configuration settings for this local-user context.
    pub fn config(&self) -> &TrustedHostConfig {
        &self.config
    }
}

/// Outcome of the production host authority-context check.
#[must_use]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HostAuthorityContext {
    /// The host established the local user's authority context from OS state and trusted config.
    Established(LocalUserContext),
    /// The host could not establish the local user's authority context.
    NotEstablished(NotEstablishedReason),
}

impl HostAuthorityContext {
    /// Returns `true` when the local-user authority context is established.
    pub fn is_established(&self) -> bool {
        matches!(self, Self::Established(_))
    }
}

/// Outcome of evaluating a [`HostIdentity`] snapshot without minting a production
/// [`LocalUserContext`] authority token.
#[must_use]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HostContextVerdict {
    /// The host trust checks and configuration validation succeeded.
    Established(TrustedHostConfig),
    /// A trust check or configuration validation failed.
    NotEstablished(NotEstablishedReason),
}

/// Typed reason why the host authority context was not established.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotEstablishedReason {
    /// No OS-verified host authority-context check is implemented on this platform.
    UnsupportedPlatform,
    /// Process real and effective UID or GID disagree (setuid/setgid execution).
    PrivilegeEscalated,
    /// The OS user database returned no authoritative entry for the effective UID.
    PasswdUnavailable,
    /// The OS `passwd` home directory is missing, non-UTF-8, relative, or malformed.
    InvalidHomeDirectory,
    /// An ancestor directory down to `<pw_dir>/.config` failed ownership, mode, or link checks.
    UntrustedAncestor,
    /// `<pw_dir>/.config/parley-vous` or `host.json` is absent.
    ConfigAbsent,
    /// A required non-symlink component (`.config`, `parley-vous`, or `host.json`) is a symlink.
    SymlinkNotAllowed,
    /// `parley-vous` or `host.json` is owned by a UID other than `euid`.
    UntrustedOwner,
    /// `<pw_dir>/.config/parley-vous` permits group or world access (`mode & 0o077 != 0`).
    UntrustedDirectoryPermissions,
    /// `host.json` permits group or world access (`mode & 0o077 != 0`).
    UntrustedFilePermissions,
    /// `host.json` is not a regular file (`S_IFREG`).
    NotRegularFile,
    /// `host.json` has more than one hard link (`nlink != 1`).
    HardLinkNotAllowed,
    /// `host.json` exceeds [`MAX_HOST_CONFIG_BYTES`].
    ConfigTooLarge,
    /// `host.json` declares an unrecognized `format` version.
    UnsupportedFormat,
    /// `host.json` is not valid UTF-8 JSON or violates the host configuration schema.
    ConfigMalformed,
    /// `host.json` explicitly sets `local_user.enabled` to `false`.
    LocalUserDisabled,
    /// `host.json` claims a `uid` or `user` that disagrees with kernel/passwd identity.
    ClaimedIdentityMismatch,
    /// Reading or inspecting host configuration state failed with an OS I/O error.
    IoFailure,
}

impl NotEstablishedReason {
    /// Stable `snake_case` identifier for diagnostics and conformance fixtures.
    pub fn code(self) -> &'static str {
        match self {
            Self::UnsupportedPlatform => "unsupported_platform",
            Self::PrivilegeEscalated => "privilege_escalated",
            Self::PasswdUnavailable => "passwd_unavailable",
            Self::InvalidHomeDirectory => "invalid_home_directory",
            Self::UntrustedAncestor => "untrusted_ancestor",
            Self::ConfigAbsent => "config_absent",
            Self::SymlinkNotAllowed => "symlink_not_allowed",
            Self::UntrustedOwner => "untrusted_owner",
            Self::UntrustedDirectoryPermissions => "untrusted_directory_permissions",
            Self::UntrustedFilePermissions => "untrusted_file_permissions",
            Self::NotRegularFile => "not_regular_file",
            Self::HardLinkNotAllowed => "hard_link_not_allowed",
            Self::ConfigTooLarge => "config_too_large",
            Self::UnsupportedFormat => "unsupported_format",
            Self::ConfigMalformed => "config_malformed",
            Self::LocalUserDisabled => "local_user_disabled",
            Self::ClaimedIdentityMismatch => "claimed_identity_mismatch",
            Self::IoFailure => "io_failure",
        }
    }
}

impl fmt::Display for NotEstablishedReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

/// Establish the local user's authority context from the operating system's own state.
///
/// Takes nothing from any read request, command-line argument, working directory, or inherited
/// environment variable (`HOME`, `XDG_CONFIG_HOME`, `XDG_STATE_HOME`, etc.).
///
/// On Unix, inspects kernel credentials (`getuid`/`geteuid`/`getgid`/`getegid`), queries the OS
/// `passwd` database for `euid`, and verifies `<pw_dir>/.config/parley-vous/host.json`. On
/// non-Unix platforms, reports [`NotEstablishedReason::UnsupportedPlatform`].
pub fn establish_local_user_context() -> HostAuthorityContext {
    #[cfg(unix)]
    {
        match unix::current_host_identity() {
            Ok(identity) => match unix::evaluate(&identity) {
                HostContextVerdict::Established(config) => {
                    HostAuthorityContext::Established(LocalUserContext {
                        uid: identity.euid,
                        user_name: identity.user_name,
                        config,
                    })
                }
                HostContextVerdict::NotEstablished(reason) => {
                    HostAuthorityContext::NotEstablished(reason)
                }
            },
            Err(reason) => HostAuthorityContext::NotEstablished(reason),
        }
    }
    #[cfg(not(unix))]
    {
        HostAuthorityContext::NotEstablished(NotEstablishedReason::UnsupportedPlatform)
    }
}

/// Evaluate the host trust checks against a supplied [`HostIdentity`] snapshot.
///
/// Runs the exact same verification logic as [`establish_local_user_context`], returning a
/// [`HostContextVerdict`] rather than a [`LocalUserContext`] authority token so conformance
/// fixtures and tests can exercise isolated host layouts without forging production authority.
pub fn evaluate_host_identity(identity: &HostIdentity) -> HostContextVerdict {
    #[cfg(unix)]
    {
        unix::evaluate(identity)
    }
    #[cfg(not(unix))]
    {
        let _ = identity;
        HostContextVerdict::NotEstablished(NotEstablishedReason::UnsupportedPlatform)
    }
}
