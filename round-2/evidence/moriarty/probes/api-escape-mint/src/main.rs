//! Must fail to compile if LocalUserContext has no public constructor / public fields.
use parley_vous::host_context::{HostAuthorityContext, LocalUserContext, TrustedHostConfig};

fn main() {
    let cfg = TrustedHostConfig {
        sources: vec![],
        allow_env_vars: vec![],
        allow_builtin_discovery: false,
    };
    let ctx = LocalUserContext {
        uid: 0,
        user_name: None,
        config: cfg,
    };
    let _ = HostAuthorityContext::Established(ctx);
}
