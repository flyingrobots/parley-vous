mod read_common;
use parley_vous_core::read::{receipt_locations, DefectCode};
use read_common::world;

#[test]
fn probe_env_error_sentence() {
    let (fs, mut env) = world();
    env.set_var_not_unicode("XDG_STATE_HOME");
    let placed = receipt_locations(&fs, &env, Some("/work")).unwrap();
    for p in &placed.problems {
        eprintln!("ENV code={} text={}", p.code.as_str(), p.problem);
        assert_eq!(p.code, DefectCode::StateBaseUnavailable);
        assert!(!p.problem.contains("not set, empty or not absolute"), "{}", p.problem);
    }
}
