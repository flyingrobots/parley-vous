//! Independent serde_json oracle for UniqueKeysVisitor-equivalent behavior.
//! This does not call parley-vous; it records how serde_json 1.0 with arbitrary_precision
//! presents numbers and keys to a deserialize_any visitor, and whether from_str last-wins.
use serde::de::{self, DeserializeSeed, Deserializer as _, MapAccess, SeqAccess, Visitor};
use serde::Deserialize;
use std::collections::HashSet;
use std::fmt;

struct UniqueKeysValue;
impl<'de> DeserializeSeed<'de> for UniqueKeysValue {
    type Value = ();
    fn deserialize<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: de::Deserializer<'de>,
    {
        deserializer.deserialize_any(UniqueKeysVisitor)
    }
}
struct UniqueKeysVisitor;
impl<'de> Visitor<'de> for UniqueKeysVisitor {
    type Value = ();
    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("any valid JSON value with unique object keys")
    }
    fn visit_bool<E>(self, _v: bool) -> Result<Self::Value, E> { Ok(()) }
    fn visit_i64<E>(self, _v: i64) -> Result<Self::Value, E> { Ok(()) }
    fn visit_u64<E>(self, _v: u64) -> Result<Self::Value, E> { Ok(()) }
    fn visit_f64<E>(self, _v: f64) -> Result<Self::Value, E> { Ok(()) }
    fn visit_str<E>(self, _v: &str) -> Result<Self::Value, E> { Ok(()) }
    fn visit_unit<E>(self) -> Result<Self::Value, E> { Ok(()) }
    fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
    where A: SeqAccess<'de> {
        while seq.next_element_seed(UniqueKeysValue)?.is_some() {}
        Ok(())
    }
    fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
    where A: MapAccess<'de> {
        let mut seen = HashSet::new();
        while let Some(key) = map.next_key::<String>()? {
            println!("KEY {key}");
            if !seen.insert(key) {
                return Err(de::Error::custom("duplicate JSON object key"));
            }
            map.next_value_seed(UniqueKeysValue)?;
        }
        Ok(())
    }
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
struct Raw {
    format: String,
    local_user: Local,
}
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
struct Local {
    enabled: bool,
    #[serde(default)]
    uid: Option<u32>,
}

fn unique(text: &str) -> Result<(), String> {
    let mut de = serde_json::Deserializer::from_str(text);
    UniqueKeysValue.deserialize(&mut de).map_err(|e| e.to_string())?;
    de.end().map_err(|e| e.to_string())?;
    Ok(())
}

fn main() {
    let cases = [
        ("plain", r#"{"format":"parley-vous.host-config/1","local_user":{"enabled":true,"uid":501}}"#),
        ("dup-enabled", r#"{"format":"parley-vous.host-config/1","local_user":{"enabled":false,"enabled":true}}"#),
        ("unicode-escape-dup-format", r#"{"format":"parley-vous.host-config/999","\u0066ormat":"parley-vous.host-config/1","local_user":{"enabled":true}}"#),
        ("private-number-object", r#"{"format":"parley-vous.host-config/1","local_user":{"enabled":true,"uid":{"$serde_json::private::Number":"501"}}}"#),
        ("uid-float", r#"{"format":"parley-vous.host-config/1","local_user":{"enabled":true,"uid":501.0}}"#),
        ("uid-string", r#"{"format":"parley-vous.host-config/1","local_user":{"enabled":true,"uid":"501"}}"#),
        ("trailing", r#"{"format":"parley-vous.host-config/1","local_user":{"enabled":true}} trailing"#),
        ("bom", "\u{feff}{\"format\":\"parley-vous.host-config/1\",\"local_user\":{\"enabled\":true}}"),
        ("huge-int-uid", r#"{"format":"parley-vous.host-config/1","local_user":{"enabled":true,"uid":18446744073709551615}}"#),
        ("dup-unicode-nested", r#"{"format":"parley-vous.host-config/1","local_user":{"enabled":true,"\u0075id":1,"uid":2}}"#),
    ];
    for (name, text) in cases {
        println!("=== {name} unique ===");
        match unique(text) {
            Ok(()) => println!("unique: OK"),
            Err(e) => println!("unique: ERR {e}"),
        }
        match serde_json::from_str::<Raw>(text) {
            Ok(v) => println!("from_str Raw: OK {v:?}"),
            Err(e) => println!("from_str Raw: ERR {e}"),
        }
        match serde_json::from_str::<serde_json::Value>(text) {
            Ok(v) => println!("from_str Value: {v}"),
            Err(e) => println!("from_str Value: ERR {e}"),
        }
    }
}
