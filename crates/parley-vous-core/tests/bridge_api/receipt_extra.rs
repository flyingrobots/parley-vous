//! Spec §1.3 and §5.3: emit has one event identity and can carry more members in the receipt.

use super::{Bridge, COUNT, World, code, emit, json, pointers, start, value};

const RECORD: &str =
    r#"{"event":"result","same":1,"_schema":{"id":"count.result","version":"1.0.0"}}"#;

fn open(world: &mut World, bridge: &mut Bridge) -> u32 {
    let result = start(
        bridge,
        world,
        COUNT,
        r#"{"argv":["count","--token","hunter2"]}"#,
    );
    assert_eq!(code(&result), "run.started");
    u32::try_from(result["run"].as_u64().unwrap()).unwrap()
}

fn request(extra: &str) -> String {
    format!(r#"{{"record":{RECORD},"route":"stdout","receiptExtra":{extra}}}"#)
}

#[test]
fn distinct_copies_share_the_envelope_and_scrub_receipt_only_secrets() {
    let mut world = World::new();
    let mut bridge = Bridge::new();
    let run = open(&mut world, &mut bridge);
    let req = request(
        r#"{"same":1,"n":123456789012345678901234567890,"literal":null,"debug":"detail hunter2"}"#,
    );
    let bytes = bridge.emit(&mut world.host(), run, req.as_bytes());
    let result = value(bytes.clone());
    assert_eq!(code(&result), "write.written", "{result}");
    let stream = &result["line"];
    let receipt = &result["receiptCopy"];
    for key in ["seq", "t", "run", "same"] {
        assert_eq!(receipt[key], stream[key]);
    }
    for key in ["n", "literal", "debug"] {
        assert!(stream.get(key).is_none());
    }
    assert_eq!(receipt["n"].to_string(), "123456789012345678901234567890");
    assert_eq!(receipt.get("literal"), Some(&serde_json::Value::Null));
    assert_eq!(receipt["debug"], "detail [redacted]");
    let stdout = world.stdout();
    let emitted = stdout
        .lines()
        .find(|s| s.contains(r#""event":"result""#))
        .unwrap();
    let wire = std::str::from_utf8(&bytes).unwrap();
    assert!(wire.contains(&format!(r#""line":{emitted}"#)));
    let files = world.files();
    let receipt_text = files
        .lines()
        .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
        .find(|file| file["path"].as_str().unwrap().ends_with(".jsonl"))
        .unwrap();
    let receipt_line = receipt_text["text"]
        .as_str()
        .unwrap()
        .lines()
        .find(|s| s.contains(r#""event":"result""#))
        .unwrap();
    assert!(wire.contains(&format!(r#""receiptCopy":{receipt_line}"#)));
    bridge.end(&mut world.host(), run, 0);
    assert!(world.files().contains("/debug"));
    assert!(!world.files().contains("hunter2"));
    assert!(!wire.contains("hunter2"));
}

#[test]
fn refusals_name_the_member_in_its_input_and_do_not_write_the_event() {
    let mut world = World::new();
    let mut bridge = Bridge::new();
    let run = open(&mut world, &mut bridge);
    let before = world.files();
    for (extra, why, at) in [
        (
            r#"{"same":2}"#,
            "write.copies_disagree",
            "/receiptExtra/same",
        ),
        (r#"{"seq":1}"#, "write.owned_member", "/receiptExtra/seq"),
        ("null", "bridge.payload_invalid", "/receiptExtra"),
    ] {
        let result = emit(&mut bridge, &mut world, run, &request(extra));
        assert_eq!(code(&result), why, "{result}");
        assert_eq!(pointers(&result), [at]);
        assert!(result.get("receiptCopy").is_none());
        assert_eq!(world.files(), before);
    }
    let result = emit(&mut bridge, &mut world, run, &request("{}"));
    assert_eq!(code(&result), "write.written");
    assert!(result.get("receiptCopy").is_none());
    assert_eq!(result["line"]["seq"], 2);
}

#[test]
fn receipt_only_numeric_refusals_name_the_original_spellings_in_source_order() {
    let mut world = World::new();
    let mut bridge = Bridge::new();
    let run = open(&mut world, &mut bridge);
    let result = emit(
        &mut bridge,
        &mut world,
        run,
        &request(
            r#"{"z":1.000000000000000000001E-10,"a":0.0000000000000000000000000000000000000001234567890123456789}"#,
        ),
    );
    assert_eq!(code(&result), "write.unrepresentable", "{result}");
    assert_eq!(
        result["outcome"]["tokens"],
        json!([
            "1.000000000000000000001E-10",
            "0.0000000000000000000000000000000000000001234567890123456789"
        ])
    );
}

#[test]
fn arbitrary_records_cannot_select_writer_scrubbing_exemptions() {
    let mut world = World::new();
    let mut bridge = Bridge::new();
    let run = open(&mut world, &mut bridge);
    let req = format!(
        r#"{{"record":{RECORD},"route":"stdout","receiptExtra":{{"problem":"hunter2"}},"writer":true}}"#
    );
    let result = emit(&mut bridge, &mut world, run, &req);
    assert_eq!(code(&result), "bridge.payload_invalid");
    assert_eq!(pointers(&result), ["/writer"]);
    assert!(!world.files().contains("hunter2"));
}
