//! `messages::from_line`, the core's one entry point for reading a line into a message type.
//!
//! With `arbitrary_precision`, `serde_json` writes a number it holds as text as the object
//! `{"$serde_json::private::Number": "12"}`, and reads such an object back as the number. A line
//! that carries that object, which the schemas allow in every free JSON value, would be silently
//! turned into a number. The core must never misread a line silently, so `from_line` refuses any
//! line one of whose objects has that key, however the key is spelled in JSON.

#![allow(
    clippy::expect_used,
    clippy::panic,
    reason = "test code fails loudly, and the helpers it shares are not themselves tests"
)]

use parley_vous_core::messages::{End, Error, LineError, MessageSchema, ReceiptStep, from_line};

const KEY: &str = r#""$serde_json::private::Number""#;
// The same key with a JSON escape for the first character, for every character, and with a
// surrogate-free mix of the short and long forms.
const KEY_ESCAPED_FIRST: &str = r#""\u0024serde_json::private::Number""#;
const KEY_ALL_ESCAPED: &str = r#""\u0024\u0073\u0065\u0072\u0064\u0065\u005f\u006a\u0073\u006f\u006e\u003a\u003a\u0070\u0072\u0069\u0076\u0061\u0074\u0065\u003a\u003a\u004e\u0075\u006d\u0062\u0065\u0072""#;
const KEY_MIXED: &str = r#""$serde_json\u003a\u003aprivate::\u004eumber""#;

fn spellings() -> [&'static str; 4] {
    [KEY, KEY_ESCAPED_FIRST, KEY_ALL_ESCAPED, KEY_MIXED]
}

fn error_line(extra: &str) -> String {
    format!(
        r#"{{"event":"error","t":1,"seq":3,"run":"r","code":"x.y","problem":"p",{extra},"_schema":{{"id":"parley-vous.error","version":"1.0.0"}}}}"#
    )
}

fn refused(line: &str) -> bool {
    matches!(from_line::<Error>(line), Err(LineError::ReservedKey))
}

#[test]
fn the_reserved_key_in_a_free_value_is_refused_not_read_as_a_number() {
    for key in spellings() {
        let line = error_line(&format!(r#""measured":{{{key}:"12"}}"#));
        assert!(refused(&line), "{key}");
    }
}

#[test]
fn the_reserved_key_in_extra_is_refused() {
    for key in spellings() {
        assert!(
            refused(&error_line(&format!(r#""x":{{{key}:"12"}}"#))),
            "{key}"
        );
        // Nested in an array, beside another key, and deeper.
        assert!(
            refused(&error_line(&format!(
                r#""x":[1,{{"k":[{{"a":1,{key}:"12"}}]}}]"#
            ))),
            "{key}"
        );
    }
}

#[test]
fn the_reserved_key_in_a_schema_document_is_refused() {
    for key in spellings() {
        let line = format!(
            r#"{{"event":"schema","t":1,"seq":3,"run":"r","id":"count.result","version":"1.0.0","schema":{{"type":"object","maximum":{{{key}:"12"}}}},"_schema":{{"id":"parley-vous.schema","version":"1.0.0"}}}}"#
        );
        assert!(
            matches!(
                from_line::<MessageSchema>(&line),
                Err(LineError::ReservedKey)
            ),
            "{key}"
        );
    }
}

#[test]
fn the_reserved_key_in_a_step_detail_is_refused() {
    for key in spellings() {
        let line = format!(
            r#"{{"event":"receipt.step","t":1,"seq":2,"run":"r","decision":"d","because":"b","detail":{{"a":{{{key}:"12"}}}},"_schema":{{"id":"parley-vous.receipt.step","version":"1.0.0"}}}}"#
        );
        assert!(
            matches!(from_line::<ReceiptStep>(&line), Err(LineError::ReservedKey)),
            "{key}"
        );
    }
}

#[test]
fn the_reserved_key_is_refused_wherever_the_line_is_otherwise_malformed_for_the_type() {
    // The key is found before the type reads the line, so the refusal does not depend on it.
    let line = format!(r#"{{"event":"end",{KEY}:"12"}}"#);
    assert!(matches!(
        from_line::<End>(&line),
        Err(LineError::ReservedKey)
    ));
}

#[test]
fn what_merely_resembles_the_reserved_key_is_read() {
    let line = error_line(
        r#""measured":"$serde_json::private::Number","limit":{"$serde_json::private::Numbers":"12","\\u0024":1},"x":["$serde_json::private::Number",{"k":"$serde_json::private::Number"}]"#,
    );
    let parsed: Error = from_line(&line).expect("a string value, or a longer key, is not the key");
    assert_eq!(
        parsed.measured,
        Some(serde_json::json!("$serde_json::private::Number"))
    );
}

#[test]
fn a_number_a_double_cannot_hold_is_read_though_serde_json_holds_it_as_that_object() {
    let line = error_line(
        r#""measured":9007199254740993,"limit":[18446744073709551615,0.10000000000000001],"x":1e400"#,
    );
    let parsed: Error = from_line(&line).expect("numbers are not the reserved object");
    let text = serde_json::to_string(&parsed).expect("serialises");
    assert!(
        text.contains("9007199254740993") && text.contains("18446744073709551615"),
        "{text}"
    );
}

#[test]
fn a_line_that_is_not_json_is_a_json_error_not_a_refusal() {
    assert!(matches!(from_line::<Error>("{"), Err(LineError::Json(_))));
    assert!(matches!(
        from_line::<Error>(r#"{"measured":"#),
        Err(LineError::Json(_))
    ));
}

#[test]
fn the_refusal_names_the_key() {
    let shown = LineError::ReservedKey.to_string();
    assert!(shown.contains("$serde_json::private::Number"), "{shown}");
}
