use parley_vous::host_context::{evaluate_host_identity, HostContextVerdict, HostIdentity};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

extern "C" {
    fn geteuid() -> u32;
    fn getegid() -> u32;
}

fn chmod(path: &Path, mode: u32) {
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
}

fn write_tree(home: &Path, json: &str) {
    let dir = home.join(".config/parley-vous");
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join("host.json");
    fs::write(&file, json).unwrap();
    chmod(&file, 0o600);
    chmod(&dir, 0o700);
    chmod(&home.join(".config"), 0o755);
    chmod(home, 0o700);
}

fn identity(home: &Path) -> HostIdentity {
    HostIdentity {
        uid: unsafe { geteuid() },
        euid: unsafe { geteuid() },
        gid: unsafe { getegid() },
        egid: unsafe { getegid() },
        user_name: Some("probe".into()),
        home_dir: Some(home.to_str().unwrap().to_owned()),
    }
}

fn label(v: &HostContextVerdict) -> String {
    match v {
        HostContextVerdict::Established(_) => "established".into(),
        HostContextVerdict::NotEstablished(r) => format!("not_established {}", r.code()),
    }
}

fn run_case(name: &str, json: &str) {
    let home = std::env::temp_dir().join(format!("uid-probe-{}", name));
    let _ = fs::remove_dir_all(&home);
    fs::create_dir_all(&home).unwrap();
    write_tree(&home, json);
    println!("{name}: {}", label(&evaluate_host_identity(&identity(&home))));
    let _ = fs::remove_dir_all(&home);
}

fn main() {
    let euid = unsafe { geteuid() };
    println!("euid={euid}");
    run_case(
        "numeric-match",
        &format!(
            r#"{{"format":"parley-vous.host-config/1","local_user":{{"enabled":true,"uid":{euid}}}}}"#
        ),
    );
    run_case(
        "object-number-match",
        &format!(
            r#"{{"format":"parley-vous.host-config/1","local_user":{{"enabled":true,"uid":{{"$serde_json::private::Number":"{euid}"}}}}}}"#
        ),
    );
    run_case(
        "object-number-mismatch",
        r#"{"format":"parley-vous.host-config/1","local_user":{"enabled":true,"uid":{"$serde_json::private::Number":"0"}}}"#,
    );
    run_case(
        "plain-object",
        r#"{"format":"parley-vous.host-config/1","local_user":{"enabled":true,"uid":{"n":501}}}"#,
    );
    run_case(
        "string-uid",
        &format!(
            r#"{{"format":"parley-vous.host-config/1","local_user":{{"enabled":true,"uid":"{euid}"}}}}"#
        ),
    );
    run_case(
        "enabled-object-number",
        r#"{"format":"parley-vous.host-config/1","local_user":{"enabled":{"$serde_json::private::Number":"1"}}}"#,
    );
    let _ = PathBuf::from("/");
}
