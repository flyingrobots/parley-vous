//! Must fail to compile if HostIdentity / evaluate_host_identity were removed from the public API.
use parley_vous::host_context::{evaluate_host_identity, HostIdentity};

fn main() {
    let _ = HostIdentity {
        uid: 0,
        euid: 0,
        gid: 0,
        egid: 0,
        user_name: None,
        home_dir: None,
    };
    let _ = evaluate_host_identity;
}
