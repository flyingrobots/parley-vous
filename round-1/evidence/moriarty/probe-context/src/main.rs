//! Probe: handled-failure paths other than Run::uncaught.

use parley_vous_core::memory::{
    MemoryClock, MemoryEnvironment, MemoryFilesystem, MemoryRandomness, MemoryStreams,
};
use parley_vous_core::port::{Access, Filesystem, MonotonicNanos, UnixMillis, UnixNanos};
use parley_vous_core::write::{
    DeclaredSecrets, HeadInput, ObservedOutput, OutputEffect, Run, SecretSet, StartConfig,
    build_head, collect_secret_values, reserve_run,
};
use serde_json::{Map, Value, json};

struct World {
    fs: MemoryFilesystem,
    env: MemoryEnvironment,
    clock: MemoryClock,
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
        streams: MemoryStreams::new(),
    }
}

fn started(w: &mut World) -> Run {
    let cfg = StartConfig {
        tool: "count",
        version: "0.1.0",
        session: None,
        inv: None,
        dry_run: false,
        secrets: SecretSet::none(),
        early_failure: None,
    };
    let reserved = reserve_run(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut MemoryRandomness::from_seed(11),
        &mut w.streams,
        &cfg,
    )
    .unwrap();
    let began = reserved
        .bootstrap(&mut w.fs, &mut w.clock, &mut w.streams, &cfg)
        .unwrap();
    let mut run = Run::new(began);
    let argv = vec!["count".to_owned()];
    let declared = DeclaredSecrets::classify(core::iter::empty::<&str>());
    let supplied = collect_secret_values(&argv, &declared, &w.env).unwrap();
    let resolved = json!({"command": "count"}).as_object().unwrap().clone();
    let head = build_head(
        &HeadInput {
            tool: "count",
            version: "0.1.0",
            inv: None,
            session: None,
            argv: &argv,
            resolved: &resolved,
            inputs: &[],
            effects: parley_vous_core::messages::HeadEffects {
                reads: Some(vec!["<cwd>/**".into()]),
                writes: Some(vec![]),
                network: Some(false),
                idempotent: Some(true),
                extra: Map::new(),
            },
            dry_run: false,
        },
        &declared,
        &supplied,
    )
    .unwrap();
    run.write_head(&mut w.fs, &mut w.clock, &mut w.streams, &head, &supplied)
        .unwrap();
    run
}

fn receipt_lines(w: &World, run: &Run) -> Vec<Value> {
    let text = String::from_utf8(w.fs.read(&run.started().place.path).unwrap()).unwrap();
    text.lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

fn outputs(lines: &[Value]) -> Vec<Value> {
    lines
        .iter()
        .filter(|l| l["event"] == "receipt.outputs")
        .cloned()
        .collect()
}

fn main() {
    // After uncaught_with_context and before end, is the known write already recorded?
    {
        let mut w = world();
        let mut run = started(&mut w);
        run.record_output(ObservedOutput {
            path: "out/hello.txt".into(),
            effect: OutputEffect::Produce {
                bytes: b"hello".to_vec(),
            },
        })
        .unwrap();
        run.uncaught_with_context(
            &mut w.fs,
            &mut w.clock,
            &mut w.streams,
            "stopped",
            None,
            None,
        )
        .unwrap();
        let before_end = outputs(&receipt_lines(&w, &run));
        run.end(&mut w.fs, &mut w.clock, &mut w.streams, 2).unwrap();
        let after_end = outputs(&receipt_lines(&w, &run));
        println!(
            "{}",
            json!({
                "probe": "uncaught_with_context_flush",
                "before_end_count": before_end.len(),
                "after_end_count": after_end.len(),
                "after_end_complete_present": after_end.first().and_then(|r| r.get("complete")).is_some(),
                "after_end_path": after_end.first().map(|r| r["outputs"][0]["path"].clone()),
            })
        );
    }

    // Control: uncaught then inspect before end.
    {
        let mut w = world();
        let mut run = started(&mut w);
        run.record_output(ObservedOutput {
            path: "out/hello.txt".into(),
            effect: OutputEffect::Produce {
                bytes: b"hello".to_vec(),
            },
        })
        .unwrap();
        run.uncaught(&mut w.fs, &mut w.clock, &mut w.streams, "stopped")
            .unwrap();
        let before_end = outputs(&receipt_lines(&w, &run));
        println!(
            "{}",
            json!({
                "probe": "uncaught_flush_before_end",
                "before_end_count": before_end.len(),
                "complete_present": before_end.first().and_then(|r| r.get("complete")).is_some(),
            })
        );
    }
}
