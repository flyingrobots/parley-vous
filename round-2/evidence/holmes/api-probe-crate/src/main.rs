// Compile-fail probe: public crate API must not expose identity injection.
use parley_vous::{evaluate_host_identity, HostIdentity};

fn main() {
    let _ = evaluate_host_identity;
    let _ = HostIdentity {
        uid: 0,
        euid: 0,
        gid: 0,
        egid: 0,
        user_name: None,
        home_dir: None,
    };
}
