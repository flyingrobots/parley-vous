//! Predicates for the catalog in `shared/secret-shapes`. The core checks these
//! directly. Pattern compilation for application-defined guards belongs to the host.

/// The first matching catalog row, in catalog order.
pub(super) fn first(text: &str) -> Option<&'static str> {
    type Predicate = fn(&str) -> bool;
    const CATALOG: &[(&str, Predicate)] = &[
        ("aws.access_key_id", |s| {
            word_prefix(s, "AKIA", |tail| fixed(tail, 16, upper_digit, word))
        }),
        ("github.token", |s| {
            word_prefix(s, "gh", |tail| {
                matches!(
                    tail.as_bytes().first(),
                    Some(b'o' | b'p' | b's' | b'u' | b'r')
                ) && tail
                    .get(1..)
                    .and_then(|t| t.strip_prefix('_'))
                    .is_some_and(|t| fixed(t, 36, alnum, word))
            })
        }),
        ("github.fine_grained_pat", |s| {
            word_prefix(s, "github_pat_", |tail| {
                take(tail, 22, alnum)
                    .and_then(|t| t.strip_prefix('_'))
                    .is_some_and(|t| fixed(t, 59, alnum, word))
            })
        }),
        ("slack.token", |s| word_prefix(s, "xox", slack)),
        ("google.api_key", |s| {
            word_prefix(s, "AIza", |tail| fixed(tail, 35, url, url))
        }),
        ("pem.private_key", pem),
        ("jwt", |s| word_prefix(s, "eyJ", jwt)),
        ("http.bearer_token", |s| word_prefix(s, "Bearer", bearer)),
        ("npm.token", |s| {
            word_prefix(s, "npm_", |tail| fixed(tail, 36, alnum, word))
        }),
        ("stripe.live_key", |s| {
            ["sk_live_", "rk_live_"].iter().any(|prefix| {
                word_prefix(s, prefix, |tail| {
                    let n = span(tail, alnum);
                    n >= 10 && !tail.as_bytes().get(n).is_some_and(|b| word(*b))
                })
            })
        }),
    ];
    CATALOG
        .iter()
        .find(|(_, check)| check(text))
        .map(|(name, _)| *name)
}

fn alnum(b: u8) -> bool {
    b.is_ascii_alphanumeric()
}
fn upper_digit(b: u8) -> bool {
    b.is_ascii_uppercase() || b.is_ascii_digit()
}
fn word(b: u8) -> bool {
    alnum(b) || b == b'_'
}
fn url(b: u8) -> bool {
    word(b) || b == b'-'
}
fn word_prefix(s: &str, prefix: &str, check: impl Fn(&str) -> bool) -> bool {
    s.match_indices(prefix).any(|(start, matched)| {
        let prev = start.checked_sub(1).and_then(|at| s.as_bytes().get(at));
        !prev.is_some_and(|b| word(*b)) && s.get(start + matched.len()..).is_some_and(&check)
    })
}
fn span(tail: &str, accept: fn(u8) -> bool) -> usize {
    tail.bytes().take_while(|&b| accept(b)).count()
}
fn take(tail: &str, n: usize, accept: fn(u8) -> bool) -> Option<&str> {
    tail.get(..n)
        .filter(|s| s.bytes().all(accept))
        .and_then(|_| tail.get(n..))
}
fn fixed(tail: &str, n: usize, accept: fn(u8) -> bool, continuation: fn(u8) -> bool) -> bool {
    take(tail, n, accept).is_some_and(|rest| !rest.bytes().next().is_some_and(continuation))
}
fn slack(tail: &str) -> bool {
    matches!(tail.as_bytes().first(), Some(b'a' | b'b' | b'p' | b'r'))
        && tail
            .get(1..)
            .and_then(|s| s.strip_prefix('-'))
            .is_some_and(|s| {
                let n = span(s, alnum);
                // The required first segment alone is a complete match at a dash.
                n >= 8 && !s.as_bytes().get(n).is_some_and(|b| word(*b))
            })
}
fn pem(text: &str) -> bool {
    text.match_indices("-----BEGIN ").any(|(start, prefix)| {
        let Some(mut tail) = text.get(start + prefix.len()..) else {
            return false;
        };
        loop {
            if tail.starts_with("PRIVATE KEY-----") {
                return true;
            }
            let length = span(tail, upper_digit);
            let Some(rest) = tail.get(length..).and_then(|s| s.strip_prefix(' ')) else {
                return false;
            };
            if length == 0 {
                return false;
            }
            tail = rest;
        }
    })
}
fn jwt(mut tail: &str) -> bool {
    for _ in 0..2 {
        let n = span(tail, url);
        let Some(rest) = tail.get(n..).and_then(|s| s.strip_prefix('.')) else {
            return false;
        };
        if n < 10 {
            return false;
        }
        tail = rest;
    }
    take(tail, 10, url).is_some()
}
fn bearer(tail: &str) -> bool {
    // ECMAScript WhiteSpace and LineTerminator, including BOM and excluding NEL.
    let trimmed =
        tail.trim_start_matches(|c: char| (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}');
    trimmed.len() != tail.len()
        && take(trimmed, 20, |b| {
            url(b) || matches!(b, b'.' | b'~' | b'+' | b'/' | b'=')
        })
        .is_some()
}
