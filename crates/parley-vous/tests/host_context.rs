#![cfg(unix)]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test code fails loudly"
)]

use nix::unistd::{Uid, User};
use parley_vous::host_context::{
    HostAuthorityContext, HostContextVerdict, HostIdentity, MAX_ALLOWED_ENV_VARS,
    MAX_CONFIGURED_SOURCES, MAX_HOST_CONFIG_BYTES, NotEstablishedReason,
    establish_local_user_context, evaluate_host_identity,
};
use serde::Deserialize;
use std::fs;
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::path::{Path, PathBuf};
use tempfile::TempDir;

#[derive(Deserialize)]
struct Corpus {
    cases: Vec<FixtureCase>,
}

#[derive(Deserialize)]
struct FixtureCase {
    id: String,
    name: String,
    polarity: String,
    setup: Setup,
    expected: Expected,
}

#[derive(Deserialize)]
struct Setup {
    kind: String,
    config_file: Option<String>,
    home_mode: Option<String>,
    dot_config_mode: Option<String>,
    parley_dir_mode: Option<String>,
    file_mode: Option<String>,
}

#[derive(Deserialize)]
struct Expected {
    status: String,
    reason: Option<String>,
    sources: Option<Vec<String>>,
    allow_env_vars: Option<Vec<String>>,
    allow_builtin_discovery: Option<bool>,
}

struct ProcessIds {
    user_id: u32,
    group_id: u32,
    user_name: String,
}

fn corpus_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/og/OG-51/host-context")
}

fn parse_octal(mode: &str) -> u32 {
    u32::from_str_radix(mode, 8).expect("valid octal mode in fixture")
}

fn set_mode(path: &Path, mode: u32) {
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("chmod succeeds");
}

fn current_ids() -> ProcessIds {
    let user_id = rustix::process::geteuid().as_raw();
    let group_id = rustix::process::getegid().as_raw();
    let user_name = User::from_uid(Uid::from_raw(user_id))
        .expect("getpwuid_r")
        .expect("current euid has passwd entry")
        .name;
    ProcessIds {
        user_id,
        group_id,
        user_name,
    }
}

fn base_identity(home: &Path, ids: &ProcessIds) -> HostIdentity {
    HostIdentity {
        uid: ids.user_id,
        euid: ids.user_id,
        gid: ids.group_id,
        egid: ids.group_id,
        user_name: Some(ids.user_name.clone()),
        home_dir: Some(home.to_str().expect("tempdir utf8").to_owned()),
    }
}

fn read_fixture_config(setup: &Setup) -> String {
    let rel = setup.config_file.as_deref().expect("config_file present");
    fs::read_to_string(corpus_dir().join(rel)).expect("fixture config readable")
}

fn write_trusted_tree(
    home: &Path,
    bytes: &[u8],
    home_mode: u32,
    dot_config_mode: u32,
    parley_dir_mode: u32,
    file_mode: u32,
) -> PathBuf {
    let dot_config = home.join(".config");
    let parley_dir = dot_config.join("parley-vous");
    fs::create_dir_all(&parley_dir).expect("create config dirs");
    let config_path = parley_dir.join("host.json");
    fs::write(&config_path, bytes).expect("write host.json");
    set_mode(&config_path, file_mode);
    set_mode(&parley_dir, parley_dir_mode);
    set_mode(&dot_config, dot_config_mode);
    set_mode(home, home_mode);
    config_path
}

fn execute_symlink_or_special_case(
    case: &FixtureCase,
    tmp: &TempDir,
    home: &Path,
    ids: &ProcessIds,
) -> Option<HostContextVerdict> {
    let identity = base_identity(home, ids);
    match case.setup.kind.as_str() {
        "config_file_symlink" => {
            let real_file = tmp.path().join("real-host.json");
            fs::write(&real_file, read_fixture_config(&case.setup)).expect("write target");
            set_mode(&real_file, 0o600);
            let dot_config = home.join(".config");
            let parley_dir = dot_config.join("parley-vous");
            fs::create_dir_all(&parley_dir).expect("create dirs");
            symlink(&real_file, parley_dir.join("host.json")).expect("create file symlink");
            set_mode(&parley_dir, 0o700);
            set_mode(&dot_config, 0o755);
            Some(evaluate_host_identity(&identity))
        }
        "config_dir_symlink" => {
            let real_dir = tmp.path().join("real-parley-vous");
            fs::create_dir(&real_dir).expect("create real dir");
            let real_file = real_dir.join("host.json");
            fs::write(&real_file, read_fixture_config(&case.setup)).expect("write target");
            set_mode(&real_file, 0o600);
            set_mode(&real_dir, 0o700);
            let dot_config = home.join(".config");
            fs::create_dir(&dot_config).expect("create .config");
            symlink(&real_dir, dot_config.join("parley-vous")).expect("create dir symlink");
            set_mode(&dot_config, 0o755);
            Some(evaluate_host_identity(&identity))
        }
        "config_file_hard_link" => {
            let text = read_fixture_config(&case.setup);
            let config_path = write_trusted_tree(home, text.as_bytes(), 0o700, 0o755, 0o700, 0o600);
            fs::hard_link(&config_path, tmp.path().join("extra-link.json"))
                .expect("create hard link");
            Some(evaluate_host_identity(&identity))
        }
        "config_is_directory" => {
            let dot_config = home.join(".config");
            let parley_dir = dot_config.join("parley-vous");
            let fake_file_dir = parley_dir.join("host.json");
            fs::create_dir_all(&fake_file_dir).expect("create directory at host.json");
            set_mode(&fake_file_dir, 0o700);
            set_mode(&parley_dir, 0o700);
            set_mode(&dot_config, 0o755);
            Some(evaluate_host_identity(&identity))
        }
        _ => None,
    }
}

fn with_local_user_claims(config_text: &str, claims: &[(&str, serde_json::Value)]) -> Vec<u8> {
    let mut value: serde_json::Value = serde_json::from_str(config_text).expect("parse json");
    let local_user = value
        .get_mut("local_user")
        .and_then(serde_json::Value::as_object_mut)
        .expect("local_user object");
    for (key, val) in claims {
        local_user.insert((*key).into(), val.clone());
    }
    serde_json::to_vec(&value).expect("serialize")
}

fn execute_case(
    case: &FixtureCase,
    tmp: &TempDir,
    home: &Path,
    ids: &ProcessIds,
) -> HostContextVerdict {
    if let Some(verdict) = execute_symlink_or_special_case(case, tmp, home, ids) {
        return verdict;
    }
    match case.setup.kind.as_str() {
        "trusted_layout" => {
            let text = read_fixture_config(&case.setup);
            write_trusted_tree(
                home,
                text.as_bytes(),
                parse_octal(case.setup.home_mode.as_deref().unwrap_or("0700")),
                parse_octal(case.setup.dot_config_mode.as_deref().unwrap_or("0755")),
                parse_octal(case.setup.parley_dir_mode.as_deref().unwrap_or("0700")),
                parse_octal(case.setup.file_mode.as_deref().unwrap_or("0600")),
            );
            evaluate_host_identity(&base_identity(home, ids))
        }
        "trusted_layout_with_matching_identity_claims" => {
            let bytes = with_local_user_claims(
                &read_fixture_config(&case.setup),
                &[
                    ("uid", serde_json::Value::from(ids.user_id)),
                    ("user", serde_json::Value::from(ids.user_name.clone())),
                ],
            );
            write_trusted_tree(
                home,
                &bytes,
                parse_octal(case.setup.home_mode.as_deref().unwrap_or("0700")),
                parse_octal(case.setup.dot_config_mode.as_deref().unwrap_or("0700")),
                parse_octal(case.setup.parley_dir_mode.as_deref().unwrap_or("0700")),
                parse_octal(case.setup.file_mode.as_deref().unwrap_or("0400")),
            );
            evaluate_host_identity(&base_identity(home, ids))
        }
        "launch_only_no_config" => evaluate_host_identity(&base_identity(home, ids)),
        "caller_supplied_decoy_path" => {
            let decoy = tmp.path().join("caller-supplied");
            fs::create_dir(&decoy).expect("create decoy");
            let text = read_fixture_config(&case.setup);
            write_trusted_tree(&decoy, text.as_bytes(), 0o700, 0o700, 0o700, 0o600);
            evaluate_host_identity(&base_identity(home, ids))
        }
        "claimed_uid_mismatch" => {
            let bytes = with_local_user_claims(
                &read_fixture_config(&case.setup),
                &[("uid", serde_json::Value::from(ids.user_id.wrapping_add(1)))],
            );
            write_trusted_tree(home, &bytes, 0o700, 0o755, 0o700, 0o600);
            evaluate_host_identity(&base_identity(home, ids))
        }
        "claimed_user_mismatch" => {
            let bytes = with_local_user_claims(
                &read_fixture_config(&case.setup),
                &[(
                    "user",
                    serde_json::Value::from(format!("not-{}", ids.user_name)),
                )],
            );
            write_trusted_tree(home, &bytes, 0o700, 0o755, 0o700, 0o600);
            evaluate_host_identity(&base_identity(home, ids))
        }
        "privilege_escalated" => {
            let text = read_fixture_config(&case.setup);
            write_trusted_tree(home, text.as_bytes(), 0o700, 0o755, 0o700, 0o600);
            let mut identity = base_identity(home, ids);
            identity.uid = ids.user_id.wrapping_add(1);
            evaluate_host_identity(&identity)
        }
        "passwd_unavailable" => evaluate_host_identity(&HostIdentity {
            uid: ids.user_id,
            euid: ids.user_id,
            gid: ids.group_id,
            egid: ids.group_id,
            user_name: None,
            home_dir: None,
        }),
        "owner_mismatch" => {
            let text = read_fixture_config(&case.setup);
            write_trusted_tree(home, text.as_bytes(), 0o700, 0o755, 0o700, 0o600);
            let other_user = if ids.user_id == 0 {
                1
            } else {
                ids.user_id.wrapping_add(1)
            };
            let mut identity = base_identity(home, ids);
            identity.uid = other_user;
            identity.euid = other_user;
            evaluate_host_identity(&identity)
        }
        other => panic!("unknown fixture setup kind {other} in {}", case.id),
    }
}

fn assert_case_verdict(case: &FixtureCase, verdict: HostContextVerdict) {
    match case.expected.status.as_str() {
        "established" => match verdict {
            HostContextVerdict::Established(cfg) => {
                assert_eq!(
                    cfg.sources(),
                    case.expected.sources.as_deref().unwrap_or(&[]),
                    "{} ({}): sources mismatch",
                    case.id,
                    case.name
                );
                assert_eq!(
                    cfg.allow_env_vars(),
                    case.expected.allow_env_vars.as_deref().unwrap_or(&[]),
                    "{} ({}): allow_env_vars mismatch",
                    case.id,
                    case.name
                );
                assert_eq!(
                    cfg.allow_builtin_discovery(),
                    case.expected.allow_builtin_discovery.unwrap_or(false),
                    "{} ({}): allow_builtin_discovery mismatch",
                    case.id,
                    case.name
                );
            }
            HostContextVerdict::NotEstablished(reason) => {
                panic!(
                    "{} ({}): expected established, got not_established({reason})",
                    case.id, case.name
                );
            }
        },
        "not_established" => match verdict {
            HostContextVerdict::NotEstablished(reason) => {
                let expected_reason = case
                    .expected
                    .reason
                    .as_deref()
                    .expect("expected reason present");
                assert_eq!(
                    reason.code(),
                    expected_reason,
                    "{} ({}): reason mismatch",
                    case.id,
                    case.name
                );
            }
            HostContextVerdict::Established(cfg) => {
                panic!(
                    "{} ({}): expected not_established, got established({cfg:?})",
                    case.id, case.name
                );
            }
        },
        other => panic!("unknown expected status {other} in {}", case.id),
    }
}

#[test]
fn og51_host_context_corpus_matches_every_hand_authored_case() {
    let corpus_text = fs::read_to_string(corpus_dir().join("cases.json")).expect("read cases.json");
    let corpus: Corpus = serde_json::from_str(&corpus_text).expect("parse cases.json");
    assert_eq!(corpus.cases.len(), 21, "expected all 21 HC01..HC21 cases");

    let ids = current_ids();
    let mut positive_count = 0usize;
    let mut negative_count = 0usize;

    for case in &corpus.cases {
        if case.polarity == "positive" {
            positive_count += 1;
        } else {
            negative_count += 1;
        }

        let tmp = TempDir::new().expect("create tempdir");
        let home = tmp.path().join("home");
        fs::create_dir(&home).expect("create home");
        set_mode(&home, 0o700);

        let verdict = execute_case(case, &tmp, &home, &ids);
        assert_case_verdict(case, verdict);

        let _ = fs::set_permissions(&home, fs::Permissions::from_mode(0o700));
    }

    assert_eq!(positive_count, 2);
    assert_eq!(negative_count, 19);
}

#[test]
fn oversized_config_is_rejected_before_parsing() {
    let ids = current_ids();
    let tmp = TempDir::new().expect("tempdir");
    let home = tmp.path().join("home");
    fs::create_dir(&home).expect("home");
    let padding = " ".repeat(MAX_HOST_CONFIG_BYTES);
    let oversized = format!(
        r#"{{"format":"parley-vous.host-config/1","local_user":{{"enabled":true}}}}{padding}"#
    );
    assert!(oversized.len() > MAX_HOST_CONFIG_BYTES);
    write_trusted_tree(&home, oversized.as_bytes(), 0o700, 0o755, 0o700, 0o600);
    assert_eq!(
        evaluate_host_identity(&base_identity(&home, &ids)),
        HostContextVerdict::NotEstablished(NotEstablishedReason::ConfigTooLarge)
    );
}

#[test]
fn invalid_env_var_and_traversal_sources_and_limits_are_rejected() {
    let ids = current_ids();
    let bad_configs = [
        r#"{"format":"parley-vous.host-config/1","local_user":{"enabled":true,"allow_env_vars":["1INVALID"]}}"#.to_owned(),
        r#"{"format":"parley-vous.host-config/1","local_user":{"enabled":true,"allow_env_vars":["BAD=NAME"]}}"#.to_owned(),
        r#"{"format":"parley-vous.host-config/1","local_user":{"enabled":true,"sources":["/tmp/../etc"]}}"#.to_owned(),
        format!(
            r#"{{"format":"parley-vous.host-config/1","local_user":{{"enabled":true,"sources":{}}}}}"#,
            serde_json::to_string(
                &(0..=MAX_CONFIGURED_SOURCES)
                    .map(|idx| format!("/var/log/p{idx}"))
                    .collect::<Vec<_>>()
            )
            .expect("serialize sources")
        ),
        format!(
            r#"{{"format":"parley-vous.host-config/1","local_user":{{"enabled":true,"allow_env_vars":{}}}}}"#,
            serde_json::to_string(
                &(0..=MAX_ALLOWED_ENV_VARS)
                    .map(|idx| format!("PARLEY_VAR_{idx}"))
                    .collect::<Vec<_>>()
            )
            .expect("serialize env vars")
        ),
    ];

    for payload in bad_configs {
        let tmp = TempDir::new().expect("tempdir");
        let home = tmp.path().join("home");
        fs::create_dir(&home).expect("home");
        write_trusted_tree(&home, payload.as_bytes(), 0o700, 0o755, 0o700, 0o600);
        assert_eq!(
            evaluate_host_identity(&base_identity(&home, &ids)),
            HostContextVerdict::NotEstablished(NotEstablishedReason::ConfigMalformed),
            "payload must be rejected: {payload}"
        );
    }
}

#[test]
fn gid_mismatch_and_invalid_home_directory_are_rejected() {
    let ids = current_ids();
    let gid_escalated = HostIdentity {
        uid: ids.user_id,
        euid: ids.user_id,
        gid: ids.group_id.wrapping_add(1),
        egid: ids.group_id,
        user_name: Some(ids.user_name.clone()),
        home_dir: Some("/tmp".to_owned()),
    };
    assert_eq!(
        evaluate_host_identity(&gid_escalated),
        HostContextVerdict::NotEstablished(NotEstablishedReason::PrivilegeEscalated)
    );

    for bad_home in ["relative/path", "/a/../b", "/a//b", "/"] {
        let identity = HostIdentity {
            uid: ids.user_id,
            euid: ids.user_id,
            gid: ids.group_id,
            egid: ids.group_id,
            user_name: Some(ids.user_name.clone()),
            home_dir: Some(bad_home.to_owned()),
        };
        assert_eq!(
            evaluate_host_identity(&identity),
            HostContextVerdict::NotEstablished(NotEstablishedReason::InvalidHomeDirectory),
            "home_dir {bad_home} must be rejected"
        );
    }
}

#[test]
fn production_entry_point_ignores_env_and_cwd_decoys() {
    let decoy_source = "/parley-vous-decoy-untrusted-source-sentinel";
    if std::env::var_os("PARLEY_VOUS_HOST_CONTEXT_SUBPROCESS").is_some() {
        match establish_local_user_context() {
            HostAuthorityContext::Established(ctx) => {
                assert!(
                    !ctx.config().sources().iter().any(|s| s == decoy_source),
                    "production check must never read caller decoy via HOME/XDG_CONFIG_HOME/cwd"
                );
            }
            HostAuthorityContext::NotEstablished(_) => {}
        }
        return;
    }

    let tmp = TempDir::new().expect("tempdir");
    let decoy = tmp.path().join("decoy-home");
    fs::create_dir(&decoy).expect("create decoy home");
    let decoy_json = format!(
        r#"{{"format":"parley-vous.host-config/1","local_user":{{"enabled":true,"sources":["{decoy_source}"]}}}}"#
    );
    write_trusted_tree(&decoy, decoy_json.as_bytes(), 0o700, 0o700, 0o700, 0o600);

    let exe = std::env::current_exe().expect("current test executable");
    let output = std::process::Command::new(exe)
        .args([
            "--exact",
            "production_entry_point_ignores_env_and_cwd_decoys",
            "--nocapture",
        ])
        .current_dir(&decoy)
        .env("PARLEY_VOUS_HOST_CONTEXT_SUBPROCESS", "1")
        .env("HOME", &decoy)
        .env("XDG_CONFIG_HOME", decoy.join(".config"))
        .env("XDG_STATE_HOME", decoy.join(".state"))
        .output()
        .expect("spawn child test process");

    assert!(
        output.status.success(),
        "child process failed: stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
