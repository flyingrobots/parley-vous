//! Starting a run (spec §3.1, §3.2): the receipt is created before the bootstrap line names it, the
//! bootstrap line is the first line and `seq` 0, and a run that cannot start says so in exactly one
//! line on stderr and ends with status 3, leaving no receipt and nothing on stdout.
//!
//! The TypeScript writer's rows PE-3a, PE-8b, PE-14d and 14e, PE-15a, PE-21d, and flyingrobots/
//! parley-vous#206 (a declared secret that collides with the run id). Through the in-memory ports.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test code fails loudly"
)]

use parley_vous_core::memory::{
    MemoryClock, MemoryEnvironment, MemoryFilesystem, MemoryRandomness, MemoryStreams,
};
use parley_vous_core::messages::{RunBootstrap, StartupFailed, from_line};
use parley_vous_core::port::{
    Access, Filesystem, MonotonicNanos, StreamName, UnixMillis, UnixNanos,
};
use parley_vous_core::write::{
    PLACEHOLDER_RUN_ID, Refusal, RunId, STARTUP_FAILED_STATUS, SecretSet, StartConfig, StartError,
    StartupCode, StartupFailure, reserve_run,
};

struct World {
    fs: MemoryFilesystem,
    env: MemoryEnvironment,
    clock: MemoryClock,
    rng: MemoryRandomness,
    streams: MemoryStreams,
}

fn world() -> World {
    let mut fs = MemoryFilesystem::new(UnixNanos::new(0));
    fs.create_dir_all("/work", Access::Default).unwrap();
    let mut env = MemoryEnvironment::new("/work");
    env.set_var("XDG_STATE_HOME", "/state");
    World {
        fs,
        env,
        clock: MemoryClock::new(UnixMillis::new(1_796_181_228_333), MonotonicNanos::new(0)),
        rng: MemoryRandomness::from_seed(11),
        streams: MemoryStreams::new(),
    }
}

fn config<'a>(secrets: &[&str]) -> StartConfig<'a> {
    StartConfig {
        tool: "count",
        version: "0.1.0",
        session: None,
        inv: None,
        dry_run: false,
        secrets: SecretSet::new(secrets.iter().copied()),
        early_failure: None,
    }
}

fn text(w: &World, stream: StreamName) -> String {
    String::from_utf8(w.streams.written(stream).to_vec()).unwrap()
}

#[test]
fn the_receipt_exists_before_the_bootstrap_line_names_it_and_that_line_is_first_and_seq_zero() {
    // PE-3a.
    let mut w = world();
    let reserved = reserve_run(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut w.rng,
        &mut w.streams,
        &config(&[]),
    )
    .unwrap();
    assert_eq!(
        text(&w, StreamName::Stdout),
        "",
        "nothing is written before the bootstrap"
    );
    assert_eq!(
        w.fs.read(&reserved.place().path).unwrap(),
        b"",
        "the receipt is there, empty"
    );
    let path = reserved.place().path.clone();
    let started = reserved
        .bootstrap(&mut w.fs, &mut w.clock, &mut w.streams, &config(&[]))
        .unwrap();
    assert!(started.stdout_failure.is_none());
    let out = text(&w, StreamName::Stdout);
    assert_eq!(out.matches('\n').count(), 1, "one line: {out}");
    let line: RunBootstrap = from_line(out.trim_end()).unwrap();
    assert_eq!(
        (line.event.as_str(), line.seq, line.t),
        ("run", 0, 1_796_181_228_333)
    );
    assert_eq!(line.paths.receipt, path);
    assert!(line.paths.receipt.starts_with('/'));
    assert_eq!((line.tool.as_str(), line.v.as_str()), ("count", "0.1.0"));
    assert_eq!(line.run, started.writer.run().as_str());
    assert_eq!(started.writer.next_seq(), 1, "the head takes seq 1");
    assert_eq!(text(&w, StreamName::Stderr), "");
    assert_eq!(started.bootstrap.seq(), 0);
}

#[test]
fn the_bootstrap_line_carries_what_the_run_was_given() {
    let mut w = world();
    let mut c = config(&[]);
    c.session = Some("ses_9c4f");
    c.inv = Some("a".repeat(64).leak());
    c.dry_run = true;
    let reserved = reserve_run(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut w.rng,
        &mut w.streams,
        &c,
    )
    .unwrap();
    reserved
        .bootstrap(&mut w.fs, &mut w.clock, &mut w.streams, &c)
        .unwrap();
    let line: RunBootstrap = from_line(text(&w, StreamName::Stdout).trim_end()).unwrap();
    assert_eq!(line.session.as_deref(), Some("ses_9c4f"));
    assert_eq!(line.inv.as_deref(), Some("a".repeat(64).as_str()));
    assert_eq!(line.dry_run, Some(true));
}

#[test]
fn the_same_readings_make_the_same_run_and_the_same_receipt() {
    let a = {
        let mut w = world();
        reserve_run(
            &mut w.fs,
            &w.env,
            &mut w.clock,
            &mut w.rng,
            &mut w.streams,
            &config(&[]),
        )
        .unwrap()
        .place()
        .path
        .clone()
    };
    let b = {
        let mut w = world();
        reserve_run(
            &mut w.fs,
            &w.env,
            &mut w.clock,
            &mut w.rng,
            &mut w.streams,
            &config(&[]),
        )
        .unwrap()
        .place()
        .path
        .clone()
    };
    assert_eq!(a, b);
}

#[test]
fn a_stdout_that_refuses_the_bootstrap_line_is_held_for_the_report_after_the_head() {
    let mut w = world();
    let reserved = reserve_run(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut w.rng,
        &mut w.streams,
        &config(&[]),
    )
    .unwrap();
    w.streams.refuse(StreamName::Stdout);
    let started = reserved
        .bootstrap(&mut w.fs, &mut w.clock, &mut w.streams, &config(&[]))
        .unwrap();
    let held = started.stdout_failure.expect("held, not lost");
    assert_eq!(held.stream(), StreamName::Stdout);
    assert_eq!(
        started.writer.next_seq(),
        1,
        "the line took its seq all the same"
    );
}

#[test]
fn no_writable_location_is_one_line_on_stderr_and_status_three_with_nothing_else() {
    // PE-8b.
    let mut w = world();
    w.fs.make_read_only("/work").unwrap();
    w.fs.make_read_only("/state").unwrap();
    let Err(StartError::Failed(failed)) = reserve_run(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut w.rng,
        &mut w.streams,
        &config(&[]),
    ) else {
        panic!("a startup failure");
    };
    assert_eq!(failed.status, 3);
    assert_eq!(STARTUP_FAILED_STATUS, 3);
    assert_eq!(failed.failure.code, StartupCode::ReceiptUnwritable);
    assert_eq!(text(&w, StreamName::Stdout), "");
    let err = text(&w, StreamName::Stderr);
    assert_eq!(err.matches('\n').count(), 1, "{err}");
    let line: StartupFailed = from_line(err.trim_end()).unwrap();
    assert_eq!(
        (line.event.as_str(), line.seq, line.code.as_str()),
        ("startup.failed", 0, "startup.receipt_unwritable")
    );
    assert_eq!((line.tool.as_str(), line.v.as_str()), ("count", "0.1.0"));
    assert_eq!(line.run.len(), 26);
    assert!(line.remedy.is_some());
    assert!(failed.line.is_some() && failed.stderr_failure.is_none());
}

#[test]
fn a_secret_every_receipt_path_would_carry_is_secret_in_path_and_the_line_does_not_carry_it() {
    // PE-14d.
    let mut w = world();
    let Err(StartError::Failed(failed)) = reserve_run(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut w.rng,
        &mut w.streams,
        &config(&["receipts"]),
    ) else {
        panic!("a startup failure");
    };
    assert_eq!(failed.failure.code, StartupCode::SecretInPath);
    assert_eq!(text(&w, StreamName::Stdout), "");
    assert!(!text(&w, StreamName::Stderr).contains("receipts"));
    assert!(w.fs.metadata("/work/.parley-vous").is_err() && w.fs.metadata("/state").is_err());
}

#[test]
fn a_secret_in_the_session_is_secret_in_identity_and_the_value_is_on_no_stream() {
    // PE-21d, the first half.
    let mut w = world();
    let mut c = config(&["s3s"]);
    c.session = Some("ses_s3s_1");
    let Err(StartError::Failed(failed)) = reserve_run(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut w.rng,
        &mut w.streams,
        &c,
    ) else {
        panic!("a startup failure");
    };
    assert_eq!(failed.failure.code, StartupCode::SecretInIdentity);
    assert_eq!(failed.status, 3);
    let err = text(&w, StreamName::Stderr);
    assert!(!err.contains("s3s") && !err.contains("ses_"), "{err}");
    assert_eq!(text(&w, StreamName::Stdout), "");
    assert!(
        w.fs.metadata("/work/.parley-vous").is_err(),
        "nothing is created for a run that cannot print"
    );
}

#[test]
fn a_secret_equal_to_the_public_version_does_not_stop_the_run_and_the_version_is_printed_as_it_is()
{
    // PE-21d, the second half; PE-14e: the envelope is intact whatever the secret is.
    for secret in ["0.1.0", "run", "count", "event"] {
        let mut w = world();
        let c = config(&[secret]);
        let reserved = reserve_run(
            &mut w.fs,
            &w.env,
            &mut w.clock,
            &mut w.rng,
            &mut w.streams,
            &c,
        )
        .unwrap();
        let started = reserved
            .bootstrap(&mut w.fs, &mut w.clock, &mut w.streams, &c)
            .unwrap();
        let line: RunBootstrap = from_line(text(&w, StreamName::Stdout).trim_end()).unwrap();
        assert_eq!(
            (line.tool.as_str(), line.v.as_str()),
            ("count", "0.1.0"),
            "{secret}"
        );
        assert_eq!(
            (line.event.as_str(), line.schema.id.as_str()),
            ("run", "parley-vous.run.bootstrap"),
            "{secret}"
        );
        assert_eq!(line.run, started.writer.run().as_str(), "{secret}");
    }
}

#[test]
fn a_secret_that_collides_with_the_run_id_gets_another_id_or_a_startup_failure() {
    // #206. The run id is a function of the readings, so which ids a secret hits is known: the
    // first id is made from the clock and the generator as they stand.
    let mut probe = (
        MemoryClock::new(UnixMillis::new(1_796_181_228_333), MonotonicNanos::new(0)),
        MemoryRandomness::from_seed(11),
    );
    let first = RunId::generate(&mut probe.0, &mut probe.1);
    let second = RunId::generate(&mut probe.0, &mut probe.1);
    // Two characters of the first id's random part that the second does not hold.
    let secret = (10..25)
        .map(|i| first.as_str().get(i..i + 2).unwrap())
        .find(|pair| !second.as_str().contains(pair))
        .expect("a pair only the first holds");
    let mut w = world();
    let reserved = reserve_run(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut w.rng,
        &mut w.streams,
        &config(&[secret]),
    )
    .unwrap();
    assert_eq!(
        reserved.writer().run(),
        &second,
        "the second id is the first without the secret"
    );
    assert!(!reserved.place().path.contains(secret));
    // Every character a run id holds is a secret: no id is free of one, and the run cannot start.
    let every: Vec<String> = "0123456789ABCDEFGHJKMNPQRSTVWXYZ"
        .chars()
        .map(String::from)
        .collect();
    let refs: Vec<&str> = every.iter().map(String::as_str).collect();
    let mut w = world();
    let Err(StartError::Failed(failed)) = reserve_run(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut w.rng,
        &mut w.streams,
        &config(&refs),
    ) else {
        panic!("a startup failure");
    };
    assert_eq!(failed.failure.code, StartupCode::SecretInPath);
    assert!(
        failed.failure.problem.contains("run id"),
        "{}",
        failed.failure.problem
    );
    assert!(
        w.fs.metadata("/work/.parley-vous").is_err(),
        "nothing was created"
    );
}

#[test]
fn a_tool_that_cannot_interpret_its_arguments_abandons_the_run_and_leaves_no_receipt() {
    // PE-15a: the receipt was reserved before the callbacks ran; the failure removes it.
    let mut w = world();
    let c = config(&[]);
    let reserved = reserve_run(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut w.rng,
        &mut w.streams,
        &c,
    )
    .unwrap();
    let path = reserved.place().path.clone();
    assert!(w.fs.metadata(&path).is_ok());
    let failed = reserved.abandon(
        &mut w.fs,
        &mut w.clock,
        &mut w.streams,
        &c,
        StartupFailure {
            code: StartupCode::ArgumentsInvalid,
            problem: "the arguments could not be interpreted: boom".into(),
            remedy: "fix the arguments; see the command's --help".into(),
        },
    );
    assert_eq!(failed.status, 3);
    assert!(w.fs.metadata(&path).is_err(), "no receipt is left");
    assert_eq!(text(&w, StreamName::Stdout), "");
    let line: StartupFailed = from_line(text(&w, StreamName::Stderr).trim_end()).unwrap();
    assert_eq!(
        (line.code.as_str(), line.seq),
        ("startup.arguments_invalid", 0)
    );
    assert!(line.problem.contains("boom"));
}

#[test]
fn a_secret_in_what_a_failure_says_is_replaced_in_the_one_line() {
    let mut w = world();
    let c = config(&["hunter2"]);
    let reserved = reserve_run(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut w.rng,
        &mut w.streams,
        &c,
    )
    .unwrap();
    reserved.abandon(
        &mut w.fs,
        &mut w.clock,
        &mut w.streams,
        &c,
        StartupFailure {
            code: StartupCode::ArgumentsInvalid,
            problem: "bad value hunter2".into(),
            remedy: "retry without hunter2".into(),
        },
    );
    let err = text(&w, StreamName::Stderr);
    assert!(!err.contains("hunter2"), "{err}");
    assert!(err.contains("bad value [redacted]"), "{err}");
}

#[test]
fn a_stderr_that_refuses_the_startup_line_is_reported_not_hidden_and_status_stays_three() {
    let mut w = world();
    w.fs.make_read_only("/work").unwrap();
    w.fs.make_read_only("/state").unwrap();
    w.streams.refuse(StreamName::Stderr);
    let Err(StartError::Failed(failed)) = reserve_run(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut w.rng,
        &mut w.streams,
        &config(&[]),
    ) else {
        panic!("a startup failure");
    };
    assert_eq!(failed.status, 3);
    assert!(
        failed.stderr_failure.is_some(),
        "nothing else can be said, and the caller can see it"
    );
}

#[test]
fn a_clock_a_line_cannot_hold_is_a_failed_port_not_a_startup_line_and_creates_nothing() {
    // The startup line needs a `t` too, so nothing can be said; the run ends with status 4 (§5.4),
    // which the part that ends a run does. Nothing is created before the clock is known to be usable.
    let mut w = world();
    w.clock.set_wall(UnixMillis::new(-1));
    let Err(StartError::Refused { refusal, .. }) = reserve_run(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut w.rng,
        &mut w.streams,
        &config(&[]),
    ) else {
        panic!("a refusal");
    };
    assert_eq!(refusal, Refusal::ClockOutOfRange { reading: -1 });
    assert_eq!(text(&w, StreamName::Stdout), "");
    assert_eq!(text(&w, StreamName::Stderr), "");
    assert!(w.fs.metadata("/work/.parley-vous").is_err());
    assert!(w.fs.metadata("/state").is_err());
}

/// A generator whose every byte is the same, so every run id the writer tries is the same one.
struct Constant(u8);

impl parley_vous_core::port::Randomness for Constant {
    fn fill(&mut self, dest: &mut [u8]) {
        dest.fill(self.0);
    }
}

#[test]
fn when_no_run_id_is_free_of_a_secret_the_startup_line_names_the_public_placeholder_never_a_candidate()
 {
    // Owner ruling 2026-12-02: the run id of that one startup line is a fixed, public placeholder.
    // Every candidate here is the same id, whose random part is sixteen `5`s (byte 0x05).
    let mut w = world();
    let mut rng = Constant(5);
    let Err(StartError::Failed(failed)) = reserve_run(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut rng,
        &mut w.streams,
        &config(&["5555"]),
    ) else {
        panic!("a startup failure");
    };
    assert_eq!(failed.failure.code, StartupCode::SecretInPath);
    let err = text(&w, StreamName::Stderr);
    assert!(
        !err.contains("5555"),
        "the secret is nowhere on stderr: {err}"
    );
    let line: StartupFailed = from_line(err.trim_end()).unwrap();
    assert_eq!(line.run, PLACEHOLDER_RUN_ID);
    assert_eq!(line.run, "00000000000000000000000000");
    assert_eq!(line.seq, 0);
    assert_eq!(text(&w, StreamName::Stdout), "");
    assert!(w.fs.metadata("/work/.parley-vous").is_err() && w.fs.metadata("/state").is_err());
}

#[test]
fn a_secret_the_placeholder_itself_holds_changes_nothing_the_envelope_is_never_redacted() {
    // A declared secret `0` is in every candidate and in the placeholder. The line still names the
    // placeholder: the envelope is never redacted (§5.3) and the placeholder is public, so it
    // discloses nothing the secret's owner did not already see in the specification.
    let mut w = world();
    let mut rng = Constant(0);
    let Err(StartError::Failed(failed)) = reserve_run(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut rng,
        &mut w.streams,
        &config(&["0"]),
    ) else {
        panic!("a startup failure");
    };
    assert_eq!(failed.failure.code, StartupCode::SecretInPath);
    let line: StartupFailed = from_line(text(&w, StreamName::Stderr).trim_end()).unwrap();
    assert_eq!(line.run, PLACEHOLDER_RUN_ID);
    assert_eq!(failed.status, 3);
}

#[test]
fn every_other_startup_failure_names_the_runs_own_id() {
    let mut w = world();
    w.fs.make_read_only("/work").unwrap();
    w.fs.make_read_only("/state").unwrap();
    let Err(StartError::Failed(failed)) = reserve_run(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut w.rng,
        &mut w.streams,
        &config(&[]),
    ) else {
        panic!("a startup failure");
    };
    let line: StartupFailed = from_line(text(&w, StreamName::Stderr).trim_end()).unwrap();
    assert_ne!(line.run, PLACEHOLDER_RUN_ID);
    assert!(failed.line.unwrap().text().contains(&line.run));
}

/// A generator that counts how many run ids were asked of it.
struct Counting {
    calls: usize,
}

impl parley_vous_core::port::Randomness for Counting {
    fn fill(&mut self, dest: &mut [u8]) {
        self.calls += 1;
        dest.fill(5);
    }
}

#[test]
fn seventeen_run_ids_are_tried_before_the_run_is_given_up_as_unable_to_avoid_a_secret() {
    // The first, and sixteen more: the TypeScript and Python writers' count. Pinned so that it
    // does not move without a test saying so.
    let mut w = world();
    let mut rng = Counting { calls: 0 };
    let result = reserve_run(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut rng,
        &mut w.streams,
        &config(&["5555"]),
    );
    assert!(matches!(result, Err(StartError::Failed(_))));
    assert_eq!(rng.calls, 17);
    // One free id is enough: a secret nothing carries asks for one.
    let mut rng = Counting { calls: 0 };
    let mut w = world();
    reserve_run(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut rng,
        &mut w.streams,
        &config(&["#"]),
    )
    .unwrap();
    assert_eq!(rng.calls, 1);
}

#[test]
fn a_bootstrap_that_the_clock_refuses_leaves_no_receipt_or_names_the_one_it_could_not_remove() {
    let mut w = world();
    let c = config(&[]);
    let reserved = reserve_run(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut w.rng,
        &mut w.streams,
        &c,
    )
    .unwrap();
    let path = reserved.place().path.clone();
    w.clock.set_wall(UnixMillis::new(-1));
    let Err(StartError::Refused {
        refusal,
        receipt_left,
    }) = reserved.bootstrap(&mut w.fs, &mut w.clock, &mut w.streams, &c)
    else {
        panic!("a refusal");
    };
    assert_eq!(refusal, Refusal::ClockOutOfRange { reading: -1 });
    assert_eq!(receipt_left, Vec::<String>::new());
    assert!(
        w.fs.metadata(&path).is_err(),
        "no empty receipt is orphaned"
    );
    assert_eq!(text(&w, StreamName::Stdout), "");
    // A removal that fails is not hidden: the path comes back with the refusal.
    let mut w = world();
    let reserved = reserve_run(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut w.rng,
        &mut w.streams,
        &c,
    )
    .unwrap();
    let path = reserved.place().path.clone();
    w.fs.inject(
        parley_vous_core::memory::Op::RemoveFile,
        parley_vous_core::memory::Paths::Exactly(&path),
        parley_vous_core::memory::Fault::Refuse(
            parley_vous_core::port::FsErrorKind::Other,
            "denied".into(),
        ),
        0,
        None,
    )
    .unwrap();
    w.clock.set_wall(UnixMillis::new(-1));
    let Err(StartError::Refused { receipt_left, .. }) =
        reserved.bootstrap(&mut w.fs, &mut w.clock, &mut w.streams, &c)
    else {
        panic!("a refusal");
    };
    assert_eq!(receipt_left, [path]);
}

#[test]
fn an_abandon_reports_a_receipt_it_could_not_remove_and_a_line_it_could_not_write() {
    let c = config(&[]);
    let failure = || StartupFailure {
        code: StartupCode::ArgumentsInvalid,
        problem: "bad".into(),
        remedy: "fix".into(),
    };
    let mut w = world();
    let reserved = reserve_run(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut w.rng,
        &mut w.streams,
        &c,
    )
    .unwrap();
    let path = reserved.place().path.clone();
    w.fs.inject(
        parley_vous_core::memory::Op::RemoveFile,
        parley_vous_core::memory::Paths::Exactly(&path),
        parley_vous_core::memory::Fault::Refuse(
            parley_vous_core::port::FsErrorKind::Other,
            "denied".into(),
        ),
        0,
        None,
    )
    .unwrap();
    let failed = reserved.abandon(&mut w.fs, &mut w.clock, &mut w.streams, &c, failure());
    assert_eq!(
        failed.receipt_left,
        [path],
        "an empty receipt is still there, and the caller is told"
    );
    assert!(failed.line.is_some() && failed.refusal.is_none());
    // The clock refuses the line: zero lines on stderr, and the reason is in the result.
    let mut w = world();
    let reserved = reserve_run(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut w.rng,
        &mut w.streams,
        &c,
    )
    .unwrap();
    w.clock.set_wall(UnixMillis::new(-1));
    let failed = reserved.abandon(&mut w.fs, &mut w.clock, &mut w.streams, &c, failure());
    assert!(failed.line.is_none());
    assert_eq!(
        failed.refusal,
        Some(Refusal::ClockOutOfRange { reading: -1 })
    );
    assert_eq!(text(&w, StreamName::Stderr), "");
    assert_eq!(failed.status, 3);
}

#[test]
fn the_startup_and_bootstrap_lines_keep_the_members_in_the_order_of_the_specification_and_the_other_writers()
 {
    // spec §3.2 and §3.1 examples, and the TypeScript and Python writers: the envelope, then `tool`
    // and `v`, then the line's own members, then `_schema`.
    let mut w = world();
    let c = config(&[]);
    let reserved = reserve_run(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut w.rng,
        &mut w.streams,
        &c,
    )
    .unwrap();
    reserved
        .bootstrap(&mut w.fs, &mut w.clock, &mut w.streams, &c)
        .unwrap();
    let out = text(&w, StreamName::Stdout);
    let keys: Vec<String> =
        serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(&out)
            .unwrap()
            .keys()
            .cloned()
            .collect();
    let order = |text: &str, names: &[&str]| -> Vec<usize> {
        names
            .iter()
            .map(|n| text.find(&format!("\"{n}\":")).unwrap())
            .collect()
    };
    let at = order(
        &out,
        &["event", "t", "seq", "run", "tool", "v", "paths", "_schema"],
    );
    assert!(at.windows(2).all(|p| p[0] < p[1]), "{out}");
    let _ = keys;
    let mut w = world();
    w.fs.make_read_only("/work").unwrap();
    w.fs.make_read_only("/state").unwrap();
    let _ = reserve_run(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut w.rng,
        &mut w.streams,
        &config(&[]),
    );
    let err = text(&w, StreamName::Stderr);
    let at = order(
        &err,
        &[
            "event", "t", "seq", "run", "tool", "v", "code", "problem", "remedy", "_schema",
        ],
    );
    assert!(at.windows(2).all(|p| p[0] < p[1]), "{err}");
}
