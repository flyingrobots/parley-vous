//! Downstream public-API probe: only the documented public surface should compile.
use parley_vous::host_context::{
    establish_local_user_context, HostAuthorityContext, LocalUserContext,
};

fn main() {
    let verdict = establish_local_user_context();
    match verdict {
        HostAuthorityContext::Established(ctx) => {
            println!(
                "established uid={} user={:?} sources={:?} allow_env_vars={:?} allow_builtin_discovery={}",
                ctx.uid(),
                ctx.user_name(),
                ctx.config().sources(),
                ctx.config().allow_env_vars(),
                ctx.config().allow_builtin_discovery()
            );
        }
        HostAuthorityContext::NotEstablished(reason) => {
            println!("not_established {}", reason.code());
        }
    }
    let _ = std::any::type_name::<LocalUserContext>();
}
