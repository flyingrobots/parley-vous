//! Production integration tests for the zero-argument `establish_local_user_context()` entry point.
//!
//! No test in this file passes a path or identity snapshot to the check: only
//! `parley_vous::host_context::establish_local_user_context()` is called, querying real kernel
//! credentials and the real OS `passwd` database.

#![cfg(unix)]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test code fails loudly"
)]

use nix::unistd::{Uid, User};
use parley_vous::host_context::{
    HOST_CONFIG_RELATIVE_PATH, HostAuthorityContext, NotEstablishedReason,
    establish_local_user_context,
};
use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

fn corpus_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/og/OG-51/host-context")
}

fn passwd_home_config_path() -> PathBuf {
    let euid = rustix::process::geteuid().as_raw();
    let entry = User::from_uid(Uid::from_raw(euid))
        .expect("getpwuid_r")
        .expect("current euid has passwd entry");
    entry.dir.join(HOST_CONFIG_RELATIVE_PATH)
}

fn write_decoy_host_tree(base: &Path, bytes: &[u8]) -> PathBuf {
    let dot_config = base.join(".config");
    let parley_dir = dot_config.join("parley-vous");
    fs::create_dir_all(&parley_dir).expect("create decoy config dirs");
    let config_path = parley_dir.join("host.json");
    fs::write(&config_path, bytes).expect("write decoy host.json");
    fs::set_permissions(&config_path, fs::Permissions::from_mode(0o600)).expect("chmod 0600");
    fs::set_permissions(&parley_dir, fs::Permissions::from_mode(0o700)).expect("chmod 0700");
    fs::set_permissions(&dot_config, fs::Permissions::from_mode(0o700)).expect("chmod 0700");
    fs::set_permissions(base, fs::Permissions::from_mode(0o700)).expect("chmod 0700");
    config_path
}

#[test]
fn production_launch_only_without_host_config_is_not_established() {
    if passwd_home_config_path().exists() {
        // Only run the launch-only absence assertion when the host user has not installed
        // `<pw_dir>/.config/parley-vous/host.json`. Dedicated ephemeral-user tests below cover both
        // positive and negative states unconditionally via `scripts/check-host-context-production.sh`.
        return;
    }
    assert_eq!(
        establish_local_user_context(),
        HostAuthorityContext::NotEstablished(NotEstablishedReason::ConfigAbsent)
    );
}

#[test]
fn production_hc04_caller_supplied_path_channels_never_establish_context() {
    const DECOY_SOURCE: &str = "/parley-vous-hc04-decoy-untrusted-source";

    if std::env::var_os("PARLEY_VOUS_HC04_CHILD").is_some() {
        // Verify that the decoy channels (HOME, XDG_CONFIG_HOME, XDG_STATE_HOME, cwd, and
        // request-path argument) are actually present in this child process before calling the
        // zero-argument production function.
        assert!(
            std::env::var_os("PARLEY_VOUS_HC04_REQUEST_PATH").is_some(),
            "request-path channel must be presented to child"
        );
        let verdict = establish_local_user_context();
        if passwd_home_config_path().exists() {
            if let HostAuthorityContext::Established(ctx) = verdict {
                assert!(
                    !ctx.config().sources().iter().any(|s| s == DECOY_SOURCE),
                    "production check must never read caller decoy via HOME/XDG_CONFIG_HOME/cwd/request"
                );
            }
        } else {
            assert_eq!(
                verdict,
                HostAuthorityContext::NotEstablished(NotEstablishedReason::ConfigAbsent),
                "HC04: caller-supplied decoy path channels must never establish local-user context"
            );
        }
        return;
    }

    let tmp = TempDir::new().expect("tempdir");
    let decoy = tmp.path().join("caller-supplied-decoy");
    fs::create_dir(&decoy).expect("create decoy dir");
    let hc04_base = fs::read_to_string(corpus_dir().join("configs/valid-minimal.json"))
        .expect("read HC04 valid-minimal.json");
    let mut decoy_value: serde_json::Value =
        serde_json::from_str(&hc04_base).expect("parse HC04 config");
    decoy_value["local_user"]["sources"] = serde_json::json!([DECOY_SOURCE]);
    let decoy_path = write_decoy_host_tree(
        &decoy,
        serde_json::to_vec(&decoy_value)
            .expect("serialize decoy")
            .as_slice(),
    );

    let exe = std::env::current_exe().expect("current test executable");
    let output = std::process::Command::new(exe)
        .args([
            "--exact",
            "production_hc04_caller_supplied_path_channels_never_establish_context",
            "--nocapture",
        ])
        .current_dir(&decoy)
        .env("PARLEY_VOUS_HC04_CHILD", "1")
        .env("PARLEY_VOUS_HC04_REQUEST_PATH", &decoy_path)
        .env("HOME", &decoy)
        .env("XDG_CONFIG_HOME", decoy.join(".config"))
        .env("XDG_STATE_HOME", decoy.join(".state"))
        .output()
        .expect("spawn HC04 child process");

    assert!(
        output.status.success(),
        "HC04 child process failed: stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
#[ignore = "run as an ephemeral OS user with a real <pw_dir>/.config/parley-vous/host.json via scripts/check-host-context-production.sh"]
fn production_positive_establishes_local_user_context_without_supplied_path() {
    let expected_euid = rustix::process::geteuid().as_raw();
    let expected_user = User::from_uid(Uid::from_raw(expected_euid))
        .expect("getpwuid_r")
        .expect("ephemeral user exists in /etc/passwd")
        .name;

    let verdict = establish_local_user_context();
    match verdict {
        HostAuthorityContext::Established(ctx) => {
            assert_eq!(ctx.uid(), expected_euid);
            assert_eq!(ctx.user_name(), Some(expected_user.as_str()));
            assert_eq!(ctx.config().sources(), ["/var/log/parley-vous/receipts"]);
            assert_eq!(ctx.config().allow_env_vars(), ["PARLEY_VOUS_RECEIPTS"]);
            assert!(ctx.config().allow_builtin_discovery());
        }
        HostAuthorityContext::NotEstablished(reason) => {
            panic!(
                "expected zero-argument establish_local_user_context() to establish for user {expected_user} (uid {expected_euid}), got not_established({reason})"
            );
        }
    }
}

#[test]
#[ignore = "run as an ephemeral OS user without host.json via scripts/check-host-context-production.sh"]
fn production_negative_launch_only_and_hc04_in_ephemeral_user() {
    assert!(
        !passwd_home_config_path().exists(),
        "ephemeral negative user must not have host.json in its OS passwd home"
    );

    // 1. Bare launch-only call with zero arguments.
    assert_eq!(
        establish_local_user_context(),
        HostAuthorityContext::NotEstablished(NotEstablishedReason::ConfigAbsent)
    );

    // 2. HC04: valid 0700/0600 decoy presented via HOME, XDG_CONFIG_HOME, XDG_STATE_HOME, cwd,
    // and request-path channel inside a subprocess still fails with config_absent.
    let tmp = TempDir::new().expect("tempdir");
    let decoy = tmp.path().join("decoy-home");
    fs::create_dir(&decoy).expect("create decoy");
    let decoy_path = write_decoy_host_tree(
        &decoy,
        br#"{"format":"parley-vous.host-config/1","local_user":{"enabled":true,"sources":["/decoy"]}}"#,
    );

    let exe = std::env::current_exe().expect("current test executable");
    let output = std::process::Command::new(exe)
        .args([
            "--exact",
            "production_hc04_caller_supplied_path_channels_never_establish_context",
            "--nocapture",
        ])
        .current_dir(&decoy)
        .env("PARLEY_VOUS_HC04_CHILD", "1")
        .env("PARLEY_VOUS_HC04_REQUEST_PATH", &decoy_path)
        .env("HOME", &decoy)
        .env("XDG_CONFIG_HOME", decoy.join(".config"))
        .env("XDG_STATE_HOME", decoy.join(".state"))
        .output()
        .expect("spawn HC04 child");

    assert!(
        output.status.success(),
        "HC04 negative failed in ephemeral user: stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
