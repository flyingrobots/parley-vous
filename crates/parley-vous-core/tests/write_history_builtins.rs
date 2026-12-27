//! Built-in history transforms (spec §8): evidence for PE-24 and PE-25.
#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "test fixtures fail loudly"
)]
mod history_common;
use history_common::*;
mod read_local_user;
use parley_vous_core::port::StreamName;
use parley_vous_core::read::{LoadOptions, LocateOptions, Validation, Validator};
use parley_vous_core::write::{
    ContextualTransform, DeclaredProjection, HistoryTransform, ProjectionError, Record, Route,
    SuspectedSecrets, TransformIdentity,
};
use read_local_user::load_receipts;
use serde_json::{Value, json};
use std::time::{Duration, Instant};

type Config = (TransformIdentity, Box<dyn HistoryTransform>);

fn declared(values: &[&str]) -> Option<Config> {
    Some((
        DeclaredProjection::identity(),
        Box::new(DeclaredProjection::new(values)?),
    ))
}

fn suspected() -> Config {
    (
        SuspectedSecrets::identity(),
        Box::new(SuspectedSecrets::default()),
    )
}

struct Copies {
    receipt: String,
    segment: String,
    stderr: String,
}

fn message(detail: &Value) -> Record {
    let message = json!({
        "event": "receipt.step",
        "decision": "checked",
        "because": "test",
        "detail": { "payload": detail },
        "_schema": { "id": "parley-vous.receipt.step", "version": "1.0.0" }
    });
    record(&message.to_string())
}

fn copies(config: Option<Config>, how: How<'_>, details: &[Value]) -> Copies {
    let records: Vec<_> = details.iter().map(message).collect();
    write_records(config, how, &records)
}

fn write_records<'a>(
    config: Option<Config>,
    how: How<'_>,
    records: impl IntoIterator<Item = &'a Record>,
) -> Copies {
    let (mut h, mut p) = (host(), proc());
    let mut run = start_with(&mut h, &mut p, how, |run| {
        if let Some((identity, transform)) = config {
            run.project_history(identity, transform).unwrap();
        }
    });
    for record in records {
        emit(&mut h, &mut p, &mut run, Route::Receipt, record);
    }
    assert_eq!(end(&mut h, &mut p, &mut run), 0);
    Copies {
        receipt: receipt_text(&h, &run),
        segment: text(&h, SEGMENT),
        stderr: stream(&p, StreamName::Stderr),
    }
}

fn valid_protocol_lines(text: &str) -> usize {
    let validator = Validator::shipped();
    for line in parsed(text) {
        assert!(
            matches!(validator.validate(&line), Validation::Validated { .. }),
            "{line}"
        );
    }
    all_valid(text)
}

fn line(text: &str, event: &str) -> Value {
    parsed(text)
        .into_iter()
        .find(|v| v["event"] == event && (event != "receipt.step" || v["decision"] == "checked"))
        .unwrap()
}

#[test]
fn pe24ab_longest_first_and_key_renaming_only_in_stream() {
    let c = copies(
        declared(&["site", "site.local"]),
        how("tool"),
        &[json!({"site.local.host":"site.local/site"})],
    );
    assert_eq!(
        line(&c.receipt, "receipt.step")["detail"]["payload"],
        json!({"site.local.host":"site.local/site"})
    );
    assert_eq!(
        line(&c.segment, "receipt.step")["detail"]["payload"],
        json!({"[redacted].host":"[redacted]/[redacted]"})
    );
}

#[test]
fn pe24c_no_values_no_opening() {
    let c = copies(declared(&[]), how("tool"), &[json!("site")]);
    assert_eq!(c.receipt, c.segment);
}

#[test]
fn pe24df_envelope_and_writer_identity_survive() {
    let mut d = DeclaredProjection::new(&["result"]).unwrap();
    let input = json!({"event":"result","t":1,"seq":2,"run":"result","_schema":{"id":"result","version":"1.0.0"},"note":"result"});
    let output = d.project(input.clone()).unwrap().unwrap();
    for key in ["event", "t", "seq", "run", "_schema"] {
        assert_eq!(input[key], output[key]);
    }
    assert_eq!(output["note"], "[redacted]");
    let c = copies(declared(&["tool"]), how("tool"), &[]);
    let head = line(&c.segment, "receipt.head");
    assert_eq!(head["tool"], "tool");
    assert_eq!(head["argv"], json!(["[redacted]"]));
}

#[test]
fn pe24e_name_and_digest_are_independent_of_values() {
    let mut digests = vec![];
    for value in ["site-A", "site-B"] {
        let c = copies(declared(&[value]), how("tool"), &[]);
        let opener = line(&c.segment, "history.transform");
        assert_eq!(opener["name"], "declaredProjection");
        assert!(!opener.to_string().contains(value));
        digests.push(opener["sha256"].as_str().unwrap().to_owned());
    }
    assert_eq!(digests[0].len(), 64);
    assert_eq!(digests[0], digests[1]);
}

fn fixture() -> String {
    format!("ghp_{}", "X".repeat(36))
}

#[test]
fn pe25adfj_refusal_preserves_receipt_and_explains_the_gap() {
    let token = fixture();
    let details = [json!({"a~/b":[token]})];
    let c = copies(Some(suspected()), how("tool"), &details);
    let identity: Config = (
        TransformIdentity::new("identity", "identity"),
        Box::new(|v| Ok(Some(v))),
    );
    let unprojected = copies(Some(identity), how("tool"), &details);
    let step = line(&c.receipt, "receipt.step");
    assert_eq!(
        step["detail"]["payload"],
        line(&unprojected.receipt, "receipt.step")["detail"]["payload"]
    );
    assert_eq!(step["detail"]["payload"], details[0]);
    for destination in [&c.segment, &c.stderr] {
        assert!(!destination.contains(&token));
    }
    let warning = line(&c.stderr, "warning");
    for part in [
        "github.token",
        "/detail/payload/a~0~1b/0",
        &format!("seq {}", step["seq"]),
    ] {
        assert!(warning["problem"].as_str().unwrap().contains(part));
    }
    for destination in [&c.segment, &c.receipt, &c.stderr] {
        assert_eq!(warnings(destination, "history.suspected_secret"), 1);
        assert_eq!(line(destination, "warning"), warning);
        assert!(valid_protocol_lines(destination) > 0);
    }
    assert!(!parsed(&c.segment).iter().any(|v| v["seq"] == step["seq"]));
    let events = |text: &str| {
        parsed(text)
            .into_iter()
            .map(|v| v["event"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        events(&c.receipt)
            .into_iter()
            .filter(|event| event != "warning")
            .collect::<Vec<_>>(),
        events(&unprojected.receipt)
            .into_iter()
            .filter(|event| event != "history.transform")
            .collect::<Vec<_>>()
    );
}

#[test]
fn pe25ce_scan_individual_body_values_only() {
    let token = fixture();
    let input = json!({"event":token,"t":0,"seq":0,"run":token,"_schema":{"id":token},"body":{(token.clone()):[token.get(..12).unwrap(),token.get(12..).unwrap()]}});
    assert_eq!(
        SuspectedSecrets::default().project(input.clone()).unwrap(),
        Some(input)
    );
}

#[test]
fn pe25k_a_shape_in_a_pointer_is_never_printed() {
    let token = fixture();
    let key = format!("npm_{}", "Y".repeat(36));
    let c = copies(
        Some(suspected()),
        how("tool"),
        &[json!({(key.clone()):token})],
    );
    for dest in [&c.stderr, &c.segment] {
        assert!(!dest.contains(&key) && !dest.contains(&token));
        assert!(dest.contains("github.token") && dest.contains("npm.token"));
    }
}

#[test]
fn pe25m_argv_withholds_only_the_stream_head() {
    let token = fixture();
    let c = copies(
        Some(suspected()),
        How {
            argument: Some(&token),
            ..how("tool")
        },
        &[],
    );
    assert_eq!(line(&c.receipt, "receipt.head")["argv"][1], token);
    assert!(
        !parsed(&c.segment)
            .iter()
            .any(|v| v["event"] == "receipt.head")
    );
    let mut h = host();
    let p = proc();
    plant(&mut h, SEGMENT, c.segment.as_bytes(), 0);
    let id = line(&c.receipt, "receipt.head")["run"]
        .as_str()
        .unwrap()
        .to_owned();
    plant(
        &mut h,
        &format!("/work/.parley-vous/receipts/{id}.jsonl"),
        c.receipt.as_bytes(),
        0,
    );
    let opts = LoadOptions {
        locate: LocateOptions {
            cwd: Some("/work".into()),
            history: vec![SEGMENT.into()],
        },
        ..LoadOptions::default()
    };
    let loaded = load_receipts(&h.fs, &p.env, &opts).unwrap();
    let head_seq = line(&c.receipt, "receipt.head")["seq"].as_u64().unwrap();
    assert!(
        loaded.bundles[0].projections[0]
            .withheld
            .contains(&head_seq)
    );
    assert!(!c.segment.contains(&token));
    assert_eq!(warnings(&c.stderr, "history.suspected_secret"), 1);
}

#[test]
fn pe25n_composition_scrubs_then_refuses() {
    let mut declared = DeclaredProjection::new(&["local-host"]).unwrap();
    let mut guard = SuspectedSecrets::default();
    let both =
        ContextualTransform(
            move |v, context| match declared.project_with_context(v, context)? {
                Some(projected) => guard.project_with_context(projected, context),
                None => Ok(None),
            },
        );
    let c = copies(
        Some((
            TransformIdentity::new("combined", "combined"),
            Box::new(both),
        )),
        how("tool"),
        &[json!("local-host"), json!(fixture())],
    );
    assert!(c.receipt.contains("local-host") && c.receipt.contains(&fixture()));
    assert!(!c.segment.contains("local-host") && !c.segment.contains(&fixture()));
    assert_eq!(
        line(&c.segment, "receipt.step")["detail"]["payload"],
        "[redacted]"
    );
    assert_eq!(warnings(&c.stderr, "history.suspected_secret"), 1);
    assert!(valid_protocol_lines(&c.segment) > 0);
}

#[test]
fn pe25hl_custom_patterns_compile_once_at_configuration_and_replace_defaults() {
    let compile = |expression: &str| match expression {
        "^fixture$" => Ok(|s: &str| s == "fixture"),
        _ => Err("invalid expression"),
    };
    assert!(SuspectedSecrets::compile(&[("fixture", "[")], compile).is_err());
    let mut custom = SuspectedSecrets::compile(&[("custom.shape", "^fixture$")], compile).unwrap();
    assert!(custom.project(json!({"text":"fixture"})).is_err());
    let native = json!({"text":fixture()});
    assert_eq!(
        custom.project(native.clone()).unwrap(),
        Some(native.clone())
    );
    assert_eq!(
        SuspectedSecrets::compile(&[], compile)
            .unwrap()
            .project(native.clone())
            .unwrap(),
        Some(native)
    );
}

#[test]
fn pe25i_custom_refusal_must_be_valid_and_secret_free() {
    for (code, problem, remedy, expected) in [
        (
            json!("local.stop"),
            json!("stopped"),
            json!("check the run"),
            "local.stop",
        ),
        (
            json!("broken"),
            json!("stopped"),
            json!("check"),
            "history.transform_failed",
        ),
        (
            json!("local.stop"),
            json!(5),
            json!(6),
            "history.transform_failed",
        ),
        (
            json!("local.private"),
            json!("stopped"),
            json!("check"),
            "history.transform_unredacted",
        ),
    ] {
        let raw = json!({"code":code,"problem":problem,"remedy":remedy});
        let callback = move |v: Value, _context| {
            if v["event"] == "receipt.step" && v["decision"] == "checked" {
                Err(ProjectionError::from_refusal(&raw))
            } else {
                Ok(Some(v))
            }
        };
        let c = copies(
            Some((
                TransformIdentity::new("callback", "callback"),
                Box::new(ContextualTransform(callback)),
            )),
            How {
                secrets: &["private"],
                ..how("tool")
            },
            &[json!("normal")],
        );
        assert_eq!(warnings(&c.stderr, expected), 1);
        assert!(!c.stderr.contains("local.private"));
    }
}

#[test]
fn pe25g_ten_thousand_records_including_one_percent_matches() {
    let tok = json!(fixture());
    let mut guard = SuspectedSecrets::default();
    let at = Instant::now();
    let mut withheld = 0;
    for n in 0..10_000 {
        let planted = n % 100 == 0;
        let payload = if planted {
            tok.clone()
        } else {
            json!("ordinary")
        };
        let refused = guard.project(json!({ "detail": payload })).is_err();
        assert_eq!(refused, planted);
        withheld += usize::from(refused);
    }
    assert_eq!(withheld, 100);
    let scan = at.elapsed();
    let regular = message(&json!("ordinary"));
    let planted = message(&tok);
    let records = (0..10_000).map(|n| if n % 100 == 0 { &planted } else { &regular });
    let at = Instant::now();
    let c = write_records(Some(suspected()), how("tool"), records);
    let write = at.elapsed();
    // CI runs this same workload in isolation on the optimized production path.
    if !cfg!(debug_assertions) {
        assert!(scan < Duration::from_secs(2), "scan took {scan:?}");
        assert!(write < Duration::from_secs(10), "whole run took {write:?}");
        println!("PE-25g timing passed (scan {scan:?}, whole run {write:?})");
    }
    let receipt = parsed(&c.receipt);
    let segment = parsed(&c.segment);
    let checked = |v: &&Value| v["event"] == "receipt.step" && v["decision"] == "checked";
    let receipt_steps: Vec<_> = receipt.iter().filter(checked).collect();
    assert_eq!(receipt_steps.len(), 10_000);
    let expected = receipt_steps.iter().enumerate().filter_map(|(index, v)| {
        let matches = index % 100 == 0;
        assert_eq!(v["detail"]["payload"] == tok, matches);
        (!matches).then_some(&v["seq"])
    });
    let actual = segment.iter().filter(checked).map(|v| &v["seq"]);
    assert!(actual.eq(expected));
    assert_eq!(warnings(&c.stderr, "history.suspected_secret"), 100);
}

#[test]
fn pe25b_the_shipped_table_has_a_positive_and_negative_for_each_shape() {
    let token = fixture();
    let samples = vec![
        (
            "aws.access_key_id",
            format!("AKIA{}", "X".repeat(16)),
            "AKIAshort",
        ),
        ("github.token", token, "ghp_short"),
        (
            "github.fine_grained_pat",
            format!("github_pat_{}_{}", "X".repeat(22), "Y".repeat(59)),
            "github_pat_short",
        ),
        (
            "slack.token",
            format!("xoxb-{}", "1".repeat(9)),
            "xoxb-short",
        ),
        (
            "google.api_key",
            format!("AIza{}", "X".repeat(35)),
            "AIzashort",
        ),
        (
            "pem.private_key",
            "-----BEGIN TEST PRIVATE KEY-----".into(),
            "-----BEGIN CERTIFICATE-----",
        ),
        (
            "jwt",
            format!(
                "eyJ{}.{}.{}",
                "X".repeat(10),
                "Y".repeat(10),
                "Z".repeat(10)
            ),
            "eyJshort",
        ),
        (
            "http.bearer_token",
            format!("Bearer {}", "X".repeat(20)),
            "Bearer short",
        ),
        ("npm.token", format!("npm_{}", "X".repeat(36)), "npm_short"),
        (
            "stripe.live_key",
            format!("sk_live_{}", "X".repeat(10)),
            "sk_test_EXAMPLE",
        ),
    ];
    let catalog: Value = serde_json::from_str(include_str!(
        "../../../shared/secret-shapes/src/patterns.json"
    ))
    .unwrap();
    assert_eq!(catalog.as_array().unwrap().len(), samples.len());
    for (row, (name, pos, neg)) in catalog.as_array().unwrap().iter().zip(samples) {
        assert_eq!(row["name"], name);
        let c = copies(Some(suspected()), how("tool"), &[json!(pos), json!(neg)]);
        assert_eq!(warnings(&c.stderr, "history.suspected_secret"), 1);
        assert!(
            line(&c.stderr, "warning")["problem"]
                .as_str()
                .unwrap()
                .contains(name)
        );
        assert_eq!(line(&c.segment, "receipt.step")["detail"]["payload"], neg);
    }
}

#[test]
fn free_identity_named_properties_are_scrubbed_inside_the_body() {
    let c = copies(
        declared(&["internal.example"]),
        how("tool"),
        &[json!({"id":"internal.example", "name":"internal.example"})],
    );
    assert!(!c.segment.contains("internal.example"));
    assert_eq!(
        line(&c.segment, "receipt.step")["detail"]["payload"],
        json!({"id":"[redacted]","name":"[redacted]"})
    );
}

#[test]
fn a_suspected_value_used_as_a_custom_pattern_name_cannot_leave_in_the_warning() {
    let sensitive_label = "fixture-marker";
    let guard = SuspectedSecrets::compile(&[(sensitive_label, "fixture")], |_| {
        Ok::<_, ()>(|v: &str| v.contains("fixture-marker"))
    })
    .unwrap();
    let c = copies(
        Some((SuspectedSecrets::identity(), Box::new(guard))),
        how("tool"),
        &[json!(sensitive_label)],
    );
    assert_eq!(warnings(&c.stderr, "history.suspected_secret"), 1);
    assert!(!c.stderr.contains(sensitive_label));
    assert!(!c.segment.contains(sensitive_label));
}

#[test]
fn custom_refusal_prose_is_scrubbed_and_a_non_string_remedy_is_omitted() {
    let tf = |record: Value, _context| {
        if record["decision"] == "checked" {
            Err(ProjectionError::from_refusal(
                &json!({"code":"local.stop","problem":"private location","remedy":17}),
            ))
        } else {
            Ok(Some(record))
        }
    };
    let c = copies(
        Some((
            TransformIdentity::new("checked", "checked"),
            Box::new(ContextualTransform(tf)),
        )),
        How {
            secrets: &["private"],
            ..how("tool")
        },
        &[json!("data")],
    );
    let warning = line(&c.stderr, "warning");
    assert_eq!(warning["code"], "local.stop");
    assert_eq!(warning["problem"], "[redacted] location");
    assert!(warning.get("remedy").is_none());
    assert_eq!(line(&c.segment, "warning"), warning);
}

#[test]
fn callback_warning_records_each_replacement_in_receipt_and_history() {
    // Spec §5.3: each changed field has a redaction event naming the warning's seq and pointer.
    let transform = ContextualTransform(|record: Value, _| {
        if record["decision"] == "checked" {
            Err(ProjectionError::refuse(
                "tool.refused",
                "private issue at private site",
                Some("visit private site"),
            ))
        } else {
            Ok(Some(record))
        }
    });
    let c = copies(
        Some((
            TransformIdentity::new("checked", "checked"),
            Box::new(transform),
        )),
        How {
            secrets: &["private"],
            ..how("tool")
        },
        &[json!("data")],
    );
    let warning = line(&c.stderr, "warning");
    assert_eq!(warning["code"], "tool.refused");
    assert_eq!(warning["problem"], "[redacted] issue at [redacted] site");
    assert_eq!(warning["remedy"], "visit [redacted] site");
    assert!(!c.stderr.contains("private"));
    for copy in [&c.receipt, &c.segment] {
        assert!(!copy.contains("private"));
        assert_eq!(line(copy, "warning"), warning);
        let records = parsed(copy);
        let places: Vec<_> = records
            .iter()
            .filter(|r| r["event"] == "redaction" && r["in"] == warning["seq"])
            .map(|r| {
                assert!(r["seq"].as_u64().unwrap() > warning["seq"].as_u64().unwrap());
                r["at"].as_str().unwrap()
            })
            .collect();
        assert_eq!(places, ["/problem", "/remedy"]);
        assert_eq!(line(copy, "end")["redacted"], true);
    }
}

#[test]
fn receipt_only_free_members_never_inherit_writer_identity() {
    use parley_vous_core::write::Scrub;
    let (mut h, mut p) = (host(), proc());
    let mut run = start_with(&mut h, &mut p, how("tool"), |run| {
        let (identity, transform) = declared(&["private-site"]).unwrap();
        run.project_history(identity, transform).unwrap();
    });
    let mut extra = serde_json::Map::new();
    extra.insert("name".into(), json!("private-site"));
    extra.insert("code".into(), json!("private-site"));
    run.emit_with_receipt_extra(
        &mut h.fs,
        &mut h.clock,
        &mut p.streams,
        Route::Receipt,
        &step("writer step"),
        &extra,
        &Scrub::Writer { verbatim: &[] },
    )
    .unwrap();
    assert_eq!(end(&mut h, &mut p, &mut run), 0);
    for key in ["name", "code"] {
        let value = |lines: &str| {
            parsed(lines)
                .into_iter()
                .find(|v| v["because"] == "writer step")
                .unwrap()[key]
                .clone()
        };
        assert_eq!(value(&receipt_text(&h, &run)), "private-site");
        assert_eq!(value(&text(&h, SEGMENT)), "[redacted]");
    }
}

#[test]
fn a_tool_diagnostic_uses_a_protocol_schema_and_keeps_no_writer_identity_exemption() {
    use parley_vous_core::write::Scrub;
    let (mut h, mut p) = (host(), proc());
    let mut run = start_with(&mut h, &mut p, how("tool"), |run| {
        let (identity, transform) = declared(&["private"]).unwrap();
        run.project_history(identity, transform).unwrap();
    });
    let message = record(
        r#"{"event":"warning","code":"private.issue","problem":"tool's warning","_schema":{"id":"parley-vous.warning","version":"1.0.0"}}"#,
    );
    run.emit(
        &mut h.fs,
        &mut h.clock,
        &mut p.streams,
        Route::Stderr,
        &message,
        &Scrub::Tool,
    )
    .unwrap();
    assert_eq!(end(&mut h, &mut p, &mut run), 0);
    let history = text(&h, SEGMENT);
    assert!(receipt_text(&h, &run).contains("private.issue"));
    // The replacement isn't a protocol code. Revalidation withholds the copy.
    assert!(!history.contains("private.issue"));
    assert_eq!(
        warnings(&stream(&p, StreamName::Stderr), "history.transform_invalid"),
        1
    );
}

#[test]
fn a_tool_claiming_a_head_pair_cannot_claim_a_writer_identity() {
    let msg = json!({"event":"receipt.head","tool":"private-tool","_schema":{"id":"parley-vous.receipt.head","version":"1.0.0"}});
    let mut transform = DeclaredProjection::new(&["private-tool"]).unwrap();
    assert_eq!(
        transform.project(msg).unwrap().unwrap()["tool"],
        "[redacted]"
    );
}

#[test]
fn terminal_refusal_keeps_legacy_copy_types_and_the_callback_diagnostic() {
    use parley_vous_core::write::{TransformFailed, WithholdCause};
    fn copy_type<T: Copy>() {}
    copy_type::<WithholdCause>();
    copy_type::<TransformFailed>();
    let (mut h, mut p) = (host(), proc());
    let mut run = start_with(
        &mut h,
        &mut p,
        How {
            secrets: &["private"],
            ..how("tool")
        },
        |r| {
            let callback = ContextualTransform(|v: Value, _| {
                if v["event"] == "end" {
                    Err(ProjectionError::refuse(
                        "tool.refused",
                        "private refused end",
                        Some("retry private"),
                    ))
                } else {
                    Ok(Some(v))
                }
            });
            r.project_history(TransformIdentity::new("test", "test"), Box::new(callback))
                .unwrap();
        },
    );
    assert!(run.history_refusal().is_none());
    let ended = run.end(&mut h.fs, &mut h.clock, &mut p.streams, 0).unwrap();
    assert_eq!(ended.history_withheld, Some(WithholdCause::Refused));
    let refusal = run.history_refusal().unwrap();
    assert_eq!(
        (refusal.code(), refusal.problem(), refusal.remedy()),
        (
            "tool.refused",
            "[redacted] refused end",
            Some("retry [redacted]")
        )
    );
    assert_eq!(line(&receipt_text(&h, &run), "end")["status"], 0);
    assert!(!text(&h, SEGMENT).contains("tool.refused"));
}
