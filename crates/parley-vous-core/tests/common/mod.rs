//! A small JSON reader that shares no code with `serde_json`, used as the oracle of the
//! round-trip tests: the expected value of a line is read by it, not by the parser the types use.
//!
//! It reads the text into a tree whose objects are sorted by key and whose numbers are kept as
//! their text (an exponent is normalised: `E` to `e`, no `+`), and writes the tree back. A repeated
//! key is an error, so a line the oracle accepts has exactly one meaning.

#![allow(
    unreachable_pub,
    clippy::indexing_slicing,
    reason = "a test helper in a module of its own, indexing text it has just measured"
)]

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum J {
    Null,
    Bool(bool),
    Num(String),
    Str(String),
    Arr(Vec<J>),
    Obj(BTreeMap<String, J>),
}

pub fn parse(text: &str) -> Result<J, String> {
    let chars: Vec<char> = text.chars().collect();
    let mut at = 0;
    let value = value(&chars, &mut at)?;
    skip(&chars, &mut at);
    if at == chars.len() {
        Ok(value)
    } else {
        Err(format!("trailing text at {at}"))
    }
}

fn skip(c: &[char], at: &mut usize) {
    while c
        .get(*at)
        .is_some_and(|ch| matches!(ch, ' ' | '\n' | '\t' | '\r'))
    {
        *at += 1;
    }
}

fn expect(c: &[char], at: &mut usize, want: char) -> Result<(), String> {
    skip(c, at);
    if c.get(*at) == Some(&want) {
        *at += 1;
        Ok(())
    } else {
        Err(format!("expected {want} at {at}"))
    }
}

fn value(c: &[char], at: &mut usize) -> Result<J, String> {
    skip(c, at);
    match c.get(*at).copied() {
        Some('{') => {
            *at += 1;
            let mut map = BTreeMap::new();
            skip(c, at);
            if c.get(*at) == Some(&'}') {
                *at += 1;
                return Ok(J::Obj(map));
            }
            loop {
                skip(c, at);
                let key = string(c, at)?;
                expect(c, at, ':')?;
                let v = value(c, at)?;
                if map.insert(key.clone(), v).is_some() {
                    return Err(format!("duplicate key {key:?}"));
                }
                skip(c, at);
                match c.get(*at) {
                    Some(',') => *at += 1,
                    Some('}') => {
                        *at += 1;
                        return Ok(J::Obj(map));
                    }
                    _ => return Err(format!("expected , or }} at {at}")),
                }
            }
        }
        Some('[') => {
            *at += 1;
            let mut items = Vec::new();
            skip(c, at);
            if c.get(*at) == Some(&']') {
                *at += 1;
                return Ok(J::Arr(items));
            }
            loop {
                items.push(value(c, at)?);
                skip(c, at);
                match c.get(*at) {
                    Some(',') => *at += 1,
                    Some(']') => {
                        *at += 1;
                        return Ok(J::Arr(items));
                    }
                    _ => return Err(format!("expected , or ] at {at}")),
                }
            }
        }
        Some('"') => Ok(J::Str(string(c, at)?)),
        Some(ch) if ch == '-' || ch.is_ascii_digit() => {
            let start = *at;
            while c
                .get(*at)
                .is_some_and(|d| d.is_ascii_digit() || matches!(d, '-' | '+' | '.' | 'e' | 'E'))
            {
                *at += 1;
            }
            let raw: String = c[start..*at].iter().collect();
            Ok(J::Num(raw.replace('E', "e").replace("e+", "e")))
        }
        _ => {
            for (word, v) in [
                ("null", J::Null),
                ("true", J::Bool(true)),
                ("false", J::Bool(false)),
            ] {
                let w: Vec<char> = word.chars().collect();
                if c.get(*at..*at + w.len()) == Some(&w[..]) {
                    *at += w.len();
                    return Ok(v);
                }
            }
            Err(format!("unexpected input at {at}"))
        }
    }
}

fn string(c: &[char], at: &mut usize) -> Result<String, String> {
    if c.get(*at) != Some(&'"') {
        return Err(format!("expected a string at {at}"));
    }
    *at += 1;
    let mut out = String::new();
    loop {
        let ch = *c.get(*at).ok_or("unterminated string")?;
        *at += 1;
        match ch {
            '"' => return Ok(out),
            '\\' => {
                let esc = *c.get(*at).ok_or("unterminated escape")?;
                *at += 1;
                match esc {
                    'n' => out.push('\n'),
                    't' => out.push('\t'),
                    'r' => out.push('\r'),
                    'b' => out.push('\u{8}'),
                    'f' => out.push('\u{c}'),
                    'u' => {
                        let first = hex(c, at)?;
                        let code = if (0xD800..0xDC00).contains(&first) {
                            if c.get(*at) != Some(&'\\') || c.get(*at + 1) != Some(&'u') {
                                return Err("lone surrogate".into());
                            }
                            *at += 2;
                            let second = hex(c, at)?;
                            0x10000 + ((first - 0xD800) << 10) + (second - 0xDC00)
                        } else {
                            first
                        };
                        out.push(char::from_u32(code).ok_or("bad code point")?);
                    }
                    other => out.push(other),
                }
            }
            other => out.push(other),
        }
    }
}

fn hex(c: &[char], at: &mut usize) -> Result<u32, String> {
    let digits: String = c.get(*at..*at + 4).ok_or("short escape")?.iter().collect();
    *at += 4;
    u32::from_str_radix(&digits, 16).map_err(|e| e.to_string())
}

pub fn write(v: &J) -> String {
    match v {
        J::Null => "null".into(),
        J::Bool(b) => b.to_string(),
        J::Num(n) => n.clone(),
        J::Str(s) => format!("{s:?}"),
        J::Arr(items) => format!(
            "[{}]",
            items.iter().map(write).collect::<Vec<_>>().join(",")
        ),
        J::Obj(map) => format!(
            "{{{}}}",
            map.iter()
                .map(|(k, v)| format!("{k:?}:{}", write(v)))
                .collect::<Vec<_>>()
                .join(",")
        ),
    }
}

/// The canonical text of `text`: the same for two texts that state one value.
pub fn canon(text: &str) -> Result<String, String> {
    parse(text).map(|v| write(&v))
}
