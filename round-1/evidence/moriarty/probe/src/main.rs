//! Independent probes of the core writer's output slots and completeness claim.
//! Oracle: issue 571 acceptance, contracts receipt.outputs, ruling 2026-12-10.

use parley_vous_core::memory::{
    Fault, MemoryClock, MemoryEnvironment, MemoryFilesystem, MemoryRandomness, MemoryStreams, Op,
    Paths,
};
use parley_vous_core::port::{Access, Filesystem, FsErrorKind, MonotonicNanos, StreamName, UnixMillis, UnixNanos};
use parley_vous_core::write::{
    CompletenessClaim, DeclaredSecrets, HeadInput, ObservedOutput, OutputEffect, Refusal, Run,
    SecretSet, StartConfig, build_head, collect_secret_values, reserve_run,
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

fn started(w: &mut World, secrets: SecretSet) -> Run {
    let cfg = StartConfig {
        tool: "count",
        version: "0.1.0",
        session: None,
        inv: None,
        dry_run: false,
        secrets: secrets.clone(),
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
    let names: Vec<&str> = if secrets.is_empty() {
        Vec::new()
    } else {
        vec!["TOKEN"]
    };
    if !secrets.is_empty() {
        w.env.set_var("TOKEN", "s3cret-path");
    }
    let declared = DeclaredSecrets::classify(names);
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

fn produce(path: &str, bytes: &[u8]) -> ObservedOutput {
    ObservedOutput {
        path: path.to_owned(),
        effect: OutputEffect::Produce {
            bytes: bytes.to_vec(),
        },
    }
}

fn record(name: &str, ok: bool, detail: &str) {
    println!(
        "{}",
        json!({"probe": name, "ok": ok, "detail": detail})
    );
    if !ok {
        eprintln!("FAILED {name}: {detail}");
    }
}

fn main() {
    let mut failed = 0u32;
    let mut check = |name: &str, ok: bool, detail: String| {
        record(name, ok, &detail);
        if !ok {
            failed += 1;
        }
    };

    // Four completeness statements, including omission and never null.
    for (label, claim, expect) in [
        ("claimed_complete", Some(CompletenessClaim::ClaimedComplete), Some("claimed_complete")),
        ("known_partial", Some(CompletenessClaim::KnownPartial), Some("known_partial")),
        ("unknown", Some(CompletenessClaim::Unknown), Some("unknown")),
        ("no_claim", None, None),
    ] {
        let mut w = world();
        let mut run = started(&mut w, SecretSet::none());
        run.record_output(produce("out/a.txt", b"a")).unwrap();
        run.emit_outputs(&mut w.fs, &mut w.clock, &mut w.streams, claim)
            .unwrap();
        run.end(&mut w.fs, &mut w.clock, &mut w.streams, 0).unwrap();
        let recs = outputs(&receipt_lines(&w, &run));
        let rec = recs.first().cloned().unwrap_or(Value::Null);
        let present = rec.get("complete");
        let ok = match expect {
            Some(v) => present == Some(&json!(v)),
            None => present.is_none(),
        } && recs.len() == 1
            && rec.get("verified").is_none();
        check(
            &format!("complete_{label}"),
            ok,
            format!("records={} complete={present:?}", recs.len()),
        );
    }

    // end flushes pending outputs with no claim.
    {
        let mut w = world();
        let mut run = started(&mut w, SecretSet::none());
        run.record_output(produce("out/hello.txt", b"hello")).unwrap();
        run.end(&mut w.fs, &mut w.clock, &mut w.streams, 0).unwrap();
        let recs = outputs(&receipt_lines(&w, &run));
        let ok = recs.len() == 1
            && recs[0].get("complete").is_none()
            && recs[0]["outputs"][0]["path"] == "out/hello.txt";
        check("end_flushes_without_claim", ok, format!("{recs:?}"));
    }

    // handled failure flushes without claim.
    {
        let mut w = world();
        let mut run = started(&mut w, SecretSet::none());
        run.record_output(produce("out/hello.txt", b"hello")).unwrap();
        run.uncaught(&mut w.fs, &mut w.clock, &mut w.streams, "stopped")
            .unwrap();
        run.end(&mut w.fs, &mut w.clock, &mut w.streams, 2).unwrap();
        let recs = outputs(&receipt_lines(&w, &run));
        let ok = recs.len() == 1 && recs[0].get("complete").is_none();
        check("handled_failure_flushes_without_claim", ok, format!("{recs:?}"));
    }

    // crash/abort: no record.
    {
        let mut w = world();
        let mut run = started(&mut w, SecretSet::none());
        run.record_output(produce("out/hello.txt", b"hello")).unwrap();
        let left = run.abort(&mut w.fs);
        let gone = w.fs.read("/work/.parley-vous/receipts").is_err();
        check(
            "abort_emits_no_record",
            left.is_empty() || gone,
            format!("left={left:?} gone={gone}"),
        );
    }

    // second bind refused; first path stands.
    {
        let mut w = world();
        let mut run = started(&mut w, SecretSet::none());
        run.bind_slot("tokens", produce("build/tokens.json", b"hello"))
            .unwrap();
        let second = run.bind_slot("tokens", produce("build/other.json", b"world"));
        run.emit_outputs(&mut w.fs, &mut w.clock, &mut w.streams, None)
            .unwrap();
        run.end(&mut w.fs, &mut w.clock, &mut w.streams, 0).unwrap();
        let recs = outputs(&receipt_lines(&w, &run));
        let ok = matches!(second, Err(Refusal::SlotBound))
            && recs[0]["outputs"].as_array().unwrap().len() == 1
            && recs[0]["outputs"][0]["path"] == "build/tokens.json";
        check("second_bind_refused", ok, format!("second={second:?} recs={recs:?}"));
    }

    // same bytes and same path get two slots; allocated slot skips a caller-named out-1.
    {
        let mut w = world();
        let mut run = started(&mut w, SecretSet::none());
        run.bind_slot("out-1", produce("out/named.txt", b"same")).unwrap();
        let a = run.record_output(produce("out/one.txt", b"same")).unwrap();
        let b = run.record_output(produce("out/one.txt", b"same")).unwrap();
        run.emit_outputs(&mut w.fs, &mut w.clock, &mut w.streams, None)
            .unwrap();
        run.end(&mut w.fs, &mut w.clock, &mut w.streams, 0).unwrap();
        let recs = outputs(&receipt_lines(&w, &run));
        let slots: Vec<&str> = recs[0]["outputs"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| e["slot"].as_str().unwrap())
            .collect();
        let ok = a != "out-1" && a != b && slots == ["out-1", a.as_str(), b.as_str()];
        check(
            "allocate_skips_bound_and_same_bytes_two_slots",
            ok,
            format!("a={a} b={b} slots={slots:?}"),
        );
    }

    // later record without complete does not copy earlier claim.
    {
        let mut w = world();
        let mut run = started(&mut w, SecretSet::none());
        run.record_output(produce("out/alpha.txt", b"alpha")).unwrap();
        run.emit_outputs(
            &mut w.fs,
            &mut w.clock,
            &mut w.streams,
            Some(CompletenessClaim::ClaimedComplete),
        )
        .unwrap();
        run.record_output(produce("out/beta.txt", b"beta")).unwrap();
        run.end(&mut w.fs, &mut w.clock, &mut w.streams, 0).unwrap();
        let recs = outputs(&receipt_lines(&w, &run));
        let ok = recs.len() == 2
            && recs[0]["complete"] == "claimed_complete"
            && recs[1].get("complete").is_none()
            && recs[0]["outputs"][0]["slot"] == "out-1"
            && recs[1]["outputs"][0]["slot"] == "out-2";
        check("later_record_omits_complete", ok, format!("{recs:?}"));
    }

    // Table 5a combinations the fixtures do not emit.
    {
        let mut w = world();
        let mut run = started(&mut w, SecretSet::none());
        run.record_output(ObservedOutput {
            path: "out/m.txt".into(),
            effect: OutputEffect::Modify { bytes: b"m".to_vec() },
        })
        .unwrap();
        run.record_output(ObservedOutput {
            path: "out/d.txt".into(),
            effect: OutputEffect::Delete,
        })
        .unwrap();
        run.record_output(ObservedOutput {
            path: "out/u.txt".into(),
            effect: OutputEffect::ProduceUnknown,
        })
        .unwrap();
        run.record_output(ObservedOutput {
            path: "out/w.txt".into(),
            effect: OutputEffect::ProduceWithheld,
        })
        .unwrap();
        run.emit_outputs(&mut w.fs, &mut w.clock, &mut w.streams, None)
            .unwrap();
        run.end(&mut w.fs, &mut w.clock, &mut w.streams, 0).unwrap();
        let recs = outputs(&receipt_lines(&w, &run));
        let entries = recs[0]["outputs"].as_array().unwrap();
        let modify_ok = entries[0]["op"] == "modify" && entries[0].get("sha256").is_some();
        let delete_ok = entries[1]["op"] == "delete"
            && entries[1].get("sha256").is_none()
            && entries[1].get("state").is_none();
        let unknown_ok = entries[2]["state"] == "unknown" && entries[2].get("sha256").is_none();
        let withheld_ok = entries[3]["state"] == "withheld"
            && entries[3].get("sha256").is_none()
            && entries[3].get("bytes").is_none();
        check(
            "table5a_modify_delete_unknown_withheld",
            modify_ok && delete_ok && unknown_ok && withheld_ok,
            format!("{entries:?}"),
        );
    }

    // Empty path and empty slot refused.
    {
        let mut w = world();
        let mut run = started(&mut w, SecretSet::none());
        let empty_path = run.record_output(produce("", b"x"));
        let empty_slot = run.bind_slot("", produce("out/a.txt", b"x"));
        check(
            "empty_path_and_slot_refused",
            matches!(empty_path, Err(Refusal::EmptyOutputField))
                && matches!(empty_slot, Err(Refusal::EmptyOutputField)),
            format!("path={empty_path:?} slot={empty_slot:?}"),
        );
    }

    // Empty emit writes nothing.
    {
        let mut w = world();
        let mut run = started(&mut w, SecretSet::none());
        let emitted = run
            .emit_outputs(&mut w.fs, &mut w.clock, &mut w.streams, Some(CompletenessClaim::ClaimedComplete))
            .unwrap();
        run.end(&mut w.fs, &mut w.clock, &mut w.streams, 0).unwrap();
        let recs = outputs(&receipt_lines(&w, &run));
        check(
            "empty_emit_writes_no_record",
            emitted.is_none() && recs.is_empty(),
            format!("emitted={emitted:?} recs={recs:?}"),
        );
    }

    // stdout does not carry receipt.outputs (receipt-only route).
    {
        let mut w = world();
        let mut run = started(&mut w, SecretSet::none());
        run.record_output(produce("out/a.txt", b"a")).unwrap();
        run.emit_outputs(&mut w.fs, &mut w.clock, &mut w.streams, None)
            .unwrap();
        run.end(&mut w.fs, &mut w.clock, &mut w.streams, 0).unwrap();
        let stdout = String::from_utf8(w.streams.written(StreamName::Stdout).to_vec()).unwrap();
        let stderr = String::from_utf8(w.streams.written(StreamName::Stderr).to_vec()).unwrap();
        check(
            "outputs_receipt_only",
            !stdout.contains("receipt.outputs") && !stderr.contains("receipt.outputs"),
            format!("stdout_has={} stderr_has={}", stdout.contains("receipt.outputs"), stderr.contains("receipt.outputs")),
        );
    }

    // Secret in path is scrubbed.
    {
        let mut w = world();
        let mut run = started(&mut w, SecretSet::new(["s3cret-path"]));
        run.record_output(produce("out/s3cret-path.bin", b"x")).unwrap();
        run.emit_outputs(&mut w.fs, &mut w.clock, &mut w.streams, None)
            .unwrap();
        run.end(&mut w.fs, &mut w.clock, &mut w.streams, 0).unwrap();
        let text = String::from_utf8(w.fs.read(&run.started().place.path).unwrap()).unwrap();
        check(
            "secret_path_scrubbed",
            !text.contains("s3cret-path") && text.contains("receipt.outputs"),
            format!("contains_secret={} contains_event={}", text.contains("s3cret-path"), text.contains("receipt.outputs")),
        );
    }

    // After end, record_output refused.
    {
        let mut w = world();
        let mut run = started(&mut w, SecretSet::none());
        run.end(&mut w.fs, &mut w.clock, &mut w.streams, 0).unwrap();
        let after = run.record_output(produce("out/a.txt", b"a"));
        check(
            "after_end_refused",
            matches!(after, Err(Refusal::AfterEnd)),
            format!("{after:?}"),
        );
    }

    // Receipt append refused: pending cleared? record absent?
    {
        let mut w = world();
        let mut run = started(&mut w, SecretSet::none());
        let path = run.started().place.path.clone();
        run.record_output(produce("out/a.txt", b"a")).unwrap();
        w.fs.inject(
            Op::Append,
            Paths::Exactly(&path),
            Fault::Refuse(FsErrorKind::Other, "receipt denied".to_owned()),
            0,
            Some(1),
        )
        .unwrap();
        let emitted = run
            .emit_outputs(&mut w.fs, &mut w.clock, &mut w.streams, None)
            .unwrap();
        let retry = run
            .emit_outputs(&mut w.fs, &mut w.clock, &mut w.streams, None)
            .unwrap();
        let _ = run.end(&mut w.fs, &mut w.clock, &mut w.streams, 0);
        let recs = outputs(&receipt_lines(&w, &run));
        check(
            "receipt_append_refuse_observation",
            true,
            format!(
                "emitted_receipt={} retry_none={} records_in_receipt={} status_note=observation_only",
                emitted.as_ref().map(|e| e.receipt).unwrap_or(false),
                retry.is_none(),
                recs.len()
            ),
        );
    }

    // Bind after the slot was emitted remains refused.
    {
        let mut w = world();
        let mut run = started(&mut w, SecretSet::none());
        let slot = run.record_output(produce("out/a.txt", b"a")).unwrap();
        run.emit_outputs(&mut w.fs, &mut w.clock, &mut w.streams, None)
            .unwrap();
        let again = run.bind_slot(&slot, produce("out/b.txt", b"b"));
        check(
            "rebind_after_emit_refused",
            matches!(again, Err(Refusal::SlotBound)),
            format!("{again:?}"),
        );
    }

    // Dump one omitted-complete receipt line for schema validation.
    {
        let mut w = world();
        let mut run = started(&mut w, SecretSet::none());
        run.record_output(produce("out/hello.txt", b"hello")).unwrap();
        run.end(&mut w.fs, &mut w.clock, &mut w.streams, 0).unwrap();
        let lines = receipt_lines(&w, &run);
        for line in lines {
            if line["event"] == "receipt.outputs" {
                println!("DUMP_OUTPUTS {}", serde_json::to_string(&line).unwrap());
            }
        }
        let mut w = world();
        let mut run = started(&mut w, SecretSet::none());
        run.record_output(produce("out/hello.txt", b"hello")).unwrap();
        run.emit_outputs(
            &mut w.fs,
            &mut w.clock,
            &mut w.streams,
            Some(CompletenessClaim::Unknown),
        )
        .unwrap();
        run.end(&mut w.fs, &mut w.clock, &mut w.streams, 0).unwrap();
        for line in receipt_lines(&w, &run) {
            if line["event"] == "receipt.outputs" {
                println!("DUMP_UNKNOWN {}", serde_json::to_string(&line).unwrap());
            }
        }
    }

    if failed > 0 {
        eprintln!("{failed} probe(s) failed");
        std::process::exit(1);
    }
}
