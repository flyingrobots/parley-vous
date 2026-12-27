//! The integer fields of the shipped schemas, and the range each may take.
//!
//! Spec §1.5 rule 1 says what an integer on a line is, and that a schema's `minimum` and
//! `maximum` narrow the range. Which fields are integers, and their bounds, are the schemas'; the
//! core has no schema validator yet, so the fields are listed here, for the exact `(id, version)`
//! pairs the core ships, and `tests/read_bounds.rs` compares this table with `schemas/` so it
//! cannot drift. A pair not listed is a pair the reader has no schema for: only what binds
//! without a schema applies (`t` and `seq`).

use alloc::string::String;
use core::cmp::Ordering;

use super::scan::Seg;

/// The largest integer a line may state, 2^53-1 (spec §1.5): the largest one a double holds.
pub const MAX_INTEGER: i64 = 9_007_199_254_740_991;

/// The initial version every shipped schema started at.
const V1: &str = "1.0.0";
/// The version of schemas evolved beyond their frozen 1.0.0 snapshot.
const V2: &str = "2.0.0";

#[derive(Clone, Copy)]
pub(super) enum Step {
    Key(&'static str),
    Each,
}

pub(super) struct Place {
    pub(super) steps: &'static [Step],
    pub(super) min: i64,
    pub(super) max: i64,
}

pub(super) struct Shipped {
    pub(super) id: &'static str,
    pub(super) version: &'static str,
    pub(super) places: &'static [Place],
}

macro_rules! step {
    (*) => {
        Step::Each
    };
    ($key:literal) => {
        Step::Key($key)
    };
}

macro_rules! place {
    ($min:expr, $max:expr; $($step:tt),+) => {
        Place { steps: &[$(step!($step)),+], min: $min, max: $max }
    };
}

const M: i64 = MAX_INTEGER;
const T: Place = place!(0, M; "t");
const SEQ: Place = place!(1, M; "seq");
const PID: Place = place!(0, M; "producer", "pid");

/// The shipped pairs, each with the integer fields its schema declares.
const SHIPPED: &[Shipped] = &[
    Shipped {
        id: "parley-vous.cache.hit",
        version: V1,
        places: &[T, SEQ, PID],
    },
    Shipped {
        id: "parley-vous.cache.hit",
        version: V2,
        places: &[T, SEQ, PID],
    },
    Shipped {
        id: "parley-vous.command",
        version: V1,
        places: &[T, SEQ, PID],
    },
    Shipped {
        id: "parley-vous.doctor.summary",
        version: V1,
        places: &[
            T,
            SEQ,
            PID,
            place!(0, M; "violations"),
            place!(0, M; "lines", "stdout"),
            place!(0, M; "lines", "stderr"),
            place!(0, M; "lines", "receipt"),
            place!(-2_147_483_648, M; "status"),
            place!(0, M; "partial"),
        ],
    },
    Shipped {
        id: "parley-vous.doctor.summary",
        version: V2,
        places: &[
            T,
            SEQ,
            PID,
            place!(0, M; "violations"),
            place!(0, M; "lines", "stdout"),
            place!(0, M; "lines", "stderr"),
            place!(0, M; "lines", "receipt"),
            place!(-2_147_483_648, M; "status"),
            place!(0, M; "partial"),
            place!(-2_147_483_648, M; "inputs", "exit_status"),
        ],
    },
    Shipped {
        id: "parley-vous.doctor.violation",
        version: V1,
        places: &[T, SEQ, PID, place!(0, M; "line")],
    },
    Shipped {
        id: "parley-vous.end",
        version: V1,
        places: &[T, SEQ, PID, place!(0, 255; "status")],
    },
    Shipped {
        id: "parley-vous.end",
        version: V2,
        places: &[T, SEQ, PID, place!(0, 255; "status")],
    },
    Shipped {
        id: "parley-vous.error",
        version: V1,
        places: &[T, SEQ, PID],
    },
    Shipped {
        id: "parley-vous.history.transform",
        version: V1,
        places: &[T, SEQ, PID],
    },
    Shipped {
        id: "parley-vous.history.transform",
        version: V2,
        places: &[T, SEQ, PID],
    },
    Shipped {
        id: "parley-vous.lens",
        version: V1,
        places: &[
            T,
            SEQ,
            PID,
            place!(1, M; "query", "seq"),
            place!(1, M; "budget", "records"),
            place!(1, M; "budget", "bytes"),
            place!(1, M; "budget", "ms"),
            place!(0, M; "window", "from"),
            place!(0, M; "window", "to"),
            place!(0, M; "loss", "excluded"),
            place!(0, M; "loss", "folded"),
            place!(1, M; "runs", *, "folded", "others"),
            place!(0, M; "runs", *, "folded", "records"),
            place!(0, M; "records", *, "seq"),
            place!(0, M; "records", *, "t"),
        ],
    },
    Shipped {
        id: "parley-vous.lens",
        version: V2,
        places: &[
            T,
            SEQ,
            PID,
            place!(1, M; "query", "seq"),
            place!(1, M; "budget", "records"),
            place!(1, M; "budget", "bytes"),
            place!(1, M; "budget", "ms"),
            place!(0, M; "window", "from"),
            place!(0, M; "window", "to"),
            place!(0, M; "loss", "excluded"),
            place!(0, M; "loss", "folded"),
            place!(1, M; "loss", "by", *, "count"),
            place!(0, M; "validation", "unvalidated"),
            place!(0, 255; "runs", *, "reported", "code"),
            place!(0, 255; "runs", *, "reported", "codes", *),
            place!(0, M; "runs", *, "reported", "source", "seq"),
            place!(0, M; "runs", *, "reported", "source", "t"),
            place!(0, M; "runs", *, "reported", "unread", *, "seq"),
            place!(0, M; "runs", *, "reported", "unread", *, "t"),
            place!(0, M; "runs", *, "assessment", "support", *, "seq"),
            place!(0, M; "runs", *, "assessment", "support", *, "t"),
            place!(1, M; "runs", *, "folded", "others"),
            place!(0, M; "runs", *, "folded", "records"),
            place!(0, M; "records", *, "seq"),
            place!(0, M; "records", *, "t"),
        ],
    },
    Shipped {
        id: "parley-vous.page",
        version: V1,
        places: &[T, SEQ, PID],
    },
    Shipped {
        id: "parley-vous.query",
        version: V1,
        places: &[
            T,
            SEQ,
            PID,
            place!(1, M; "budget", "records"),
            place!(1, M; "budget", "bytes"),
            place!(1, M; "budget", "ms"),
            place!(0, M; "window", "from"),
            place!(0, M; "window", "to"),
            place!(0, M; "records", *, "seq"),
        ],
    },
    Shipped {
        id: "parley-vous.query",
        version: V2,
        places: &[
            T,
            SEQ,
            PID,
            place!(1, M; "budget", "records"),
            place!(1, M; "budget", "bytes"),
            place!(1, M; "budget", "ms"),
            place!(0, M; "window", "from"),
            place!(0, M; "window", "to"),
            place!(0, M; "records", *, "seq"),
        ],
    },
    Shipped {
        id: "parley-vous.receipt.head",
        version: V1,
        places: &[
            T,
            SEQ,
            PID,
            place!(0, M; "redacted", "argv", *),
            place!(0, M; "redacted", "inputs", *),
            place!(0, M; "triggered_by", "seq"),
            place!(1, M; "inputs", *, "from", "seq"),
        ],
    },
    Shipped {
        id: "parley-vous.receipt.inputs",
        version: V1,
        places: &[T, SEQ, PID, place!(1, M; "inputs", *, "from", "seq")],
    },
    Shipped {
        id: "parley-vous.receipt.outputs",
        version: V1,
        places: &[T, SEQ, PID, place!(0, M; "outputs", *, "bytes")],
    },
    Shipped {
        id: "parley-vous.receipt.retention",
        version: V1,
        places: &[
            T,
            SEQ,
            PID,
            place!(1, M; "subject_count"),
            place!(0, M; "of", "seq"),
            place!(0, M; "absent_count"),
            place!(0, M; "present_count"),
            place!(0, M; "unknown_count"),
        ],
    },
    Shipped {
        id: "parley-vous.receipt.step",
        version: V1,
        places: &[T, SEQ, PID],
    },
    Shipped {
        id: "parley-vous.redaction",
        version: V1,
        places: &[T, SEQ, PID, place!(1, M; "in")],
    },
    Shipped {
        id: "parley-vous.redaction",
        version: V2,
        places: &[T, SEQ, PID, place!(1, M; "in")],
    },
    Shipped {
        id: "parley-vous.run.bootstrap",
        version: V1,
        places: &[T, PID, place!(0, M; "triggered_by", "seq")],
    },
    Shipped {
        id: "parley-vous.schema",
        version: V1,
        places: &[T, SEQ, PID],
    },
    Shipped {
        id: "parley-vous.sidecar",
        version: V1,
        places: &[T, SEQ, PID, place!(1, M; "source"), place!(0, M; "bytes")],
    },
    Shipped {
        id: "parley-vous.startup.failed",
        version: V1,
        places: &[T, PID],
    },
    Shipped {
        id: "parley-vous.warning",
        version: V1,
        places: &[T, SEQ, PID],
    },
];

/// Every integer field of every shipped schema: its schema id, version, JSON Pointer (`*` for
/// each item of an array) and range. `tests/read_bounds.rs` compares it with the schemas.
pub fn integer_places() -> impl Iterator<Item = (&'static str, &'static str, String, i64, i64)> {
    SHIPPED.iter().flat_map(|shipped| {
        shipped.places.iter().map(|place| {
            let mut pointer = String::new();
            for step in place.steps {
                pointer.push('/');
                pointer.push_str(match step {
                    Step::Key(name) => name,
                    Step::Each => "*",
                });
            }
            (shipped.id, shipped.version, pointer, place.min, place.max)
        })
    })
}

/// The shipped pair `(id, version)`, if the core ships it.
pub(super) fn shipped(id: &str, version: &str) -> Option<&'static Shipped> {
    SHIPPED.iter().find(|s| s.id == id && s.version == version)
}

fn matches(steps: &[Step], path: &[Seg]) -> bool {
    steps.len() == path.len()
        && steps.iter().zip(path).all(|(step, seg)| match (step, seg) {
            (Step::Key(a), Seg::Key(b)) => a == b,
            (Step::Each, Seg::Item(_)) => true,
            _ => false,
        })
}

/// The place of `shipped` that `path` is, if any.
pub(super) fn place_of(shipped: &Shipped, path: &[Seg]) -> Option<&'static Place> {
    shipped.places.iter().find(|p| matches(p.steps, path))
}

/// Whether `path` is an integer field of any shipped pair, or the envelope's `t` or `seq`: the
/// numbers worth keeping while a line is scanned, before its pair is known.
pub(super) fn is_place_anywhere(path: &[Seg]) -> bool {
    SHIPPED
        .iter()
        .any(|s| s.places.iter().any(|p| matches(p.steps, path)))
}

/// Whether the value `token` (a number as the line writes it, or `null`) at `path` keeps the
/// integer rules the reader applies to a line of the pair `(id, version)` (`None`: a line whose
/// pair is not known, or not shipped, which only the envelope's rules bind): spec §1.5
/// rule 1 for the envelope's `t` and `seq` and the pair's integer fields, the range that places
/// `seq`, and the schema's bounds; and rule 3, no `null` in an integer field. A value at no such
/// place is not judged. It is `file::integer_rules` for one value, with a broken bound counted as
/// a break, since the reader then reports a violation: the writer's retention takes a head as
/// evidence of ownership only when the reader would read it as a record with none.
pub(crate) fn keeps_integer_rules(pair: Option<(&str, &str)>, path: &[Seg], token: &str) -> bool {
    if !binds(pair, path) {
        return true;
    }
    let place = pair
        .and_then(|(id, version)| shipped(id, version))
        .and_then(|pair| place_of(pair, path));
    if token == "null" {
        return place.is_none();
    }
    if !is_plain_integer(token) {
        return false;
    }
    let (min, max) = place.map_or((0, MAX_INTEGER), |p| (p.min, p.max));
    within(token, min, max) == Within::In
}

/// Whether an integer rule binds the value at `path` of a line of the pair `(id, version)`
/// (`None`: the envelope's rules only): the envelope's `t` and `seq`, or an integer field of the
/// pair's schema when the core ships it.
pub(crate) fn binds(pair: Option<(&str, &str)>, path: &[Seg]) -> bool {
    matches!(path, [Seg::Key(k)] if k == "t" || k == "seq")
        || pair
            .and_then(|(id, version)| shipped(id, version))
            .is_some_and(|pair| place_of(pair, path).is_some())
}

/// Where an integer lies against a range.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Within {
    Below,
    In,
    Above,
}

/// Whether `token` is an integer written as plain digits: `0`, or an optional `-` and a digit
/// from 1 to 9 and more digits. Not `-0`, `1.0`, `1e2` or `+1`.
pub(super) fn is_plain_integer(token: &str) -> bool {
    let digits = token.strip_prefix('-').unwrap_or(token);
    let mut chars = digits.chars();
    match chars.next() {
        Some('0') => token == "0",
        Some('1'..='9') => chars.all(|c| c.is_ascii_digit()),
        _ => false,
    }
}

/// Where the plain integer `token` lies against `min` and `max`, decided from its digits, so a
/// token of any length is compared without being parsed into a number it does not fit.
pub(super) fn within(token: &str, min: i64, max: i64) -> Within {
    let (negative, digits) = match token.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, token),
    };
    // Every bound is inside 2^53-1 (16 digits), so a longer run of digits is out of range.
    let value = if digits.len() > 17 {
        return if negative {
            Within::Below
        } else {
            Within::Above
        };
    } else {
        digits.parse::<i64>().unwrap_or(i64::MAX)
    };
    let value = if negative { -value } else { value };
    match (value.cmp(&min), value.cmp(&max)) {
        (Ordering::Less, _) => Within::Below,
        (_, Ordering::Greater) => Within::Above,
        _ => Within::In,
    }
}
