mod read_common;
use parley_vous_core::read::{receipt_locations, DefectCode};
use read_common::world;

fn show(label: &str, xdg: Option<&str>, home: Option<&str>) {
    let (fs, mut env) = world();
    if let Some(h) = home { env.set_home_dir(Some(h)); }
    if let Some(x) = xdg { env.set_var("XDG_STATE_HOME", x); }
    let placed = receipt_locations(&fs, &env, Some("/work")).unwrap();
    eprintln!("CASE {label} xdg={xdg:?} home={home:?}");
    eprintln!("  locations={:?}", placed.locations.iter().map(|l| (l.kind, l.dir.as_str())).collect::<Vec<_>>());
    for p in &placed.problems {
        eprintln!("  code={} text={}", p.code.as_str(), p.problem);
    }
    if placed.problems.is_empty() { eprintln!("  problems=[]"); }
}

#[test]
fn probe_state_diagnostics() {
    show("absent-nohome", None, None);
    show("empty-nohome", Some(""), None);
    show("relative-nohome", Some("relative"), None);
    show("absolute-nohome", Some("/xdg"), None);
    show("relative-home", Some("relative"), Some("/fixture-home/u"));
    show("empty-home", Some(""), Some("/fixture-home/u"));
    show("absent-home", None, Some("/fixture-home/u"));
    show("space-abs-nohome", Some(" /xdg"), None);
    show("tilde-nohome", Some("~/state"), None);
    show("slash-nohome", Some("/"), None);
    show("dotdot-nohome", Some("/a/../b"), None);
    for xdg in [None, Some(""), Some("relative")] {
        let (fs, mut env) = world();
        if let Some(v) = xdg { env.set_var("XDG_STATE_HOME", v); }
        let placed = receipt_locations(&fs, &env, Some("/work")).unwrap();
        let p = &placed.problems[0];
        assert_eq!(p.code, DefectCode::StateBaseUnavailable);
        assert_eq!(
            p.problem,
            "no state directory: XDG_STATE_HOME is not set, empty or not absolute and there is no home directory; receipts there were not looked for"
        );
    }
}
