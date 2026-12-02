//! This module owns what the writer knows of a message's integer fields and of the members that
//! may not be `null`, so it can hold a line to spec §1.5 rules 1 and 3.
//!
//! A schema cannot see the text of a line, so the rules are the writer's to enforce, and it needs
//! to know which members they apply to. A [`Shape`] says so for one schema id, in JSON Pointers
//! in which `*` stands for any one name or array index. The shapes are written out here, not read
//! from the schemas, because the core holds no schema document (that is the schema check's, a
//! later part of flyingrobots/parley-vous#222); `tests/write_shape.rs` holds each shape to the
//! schema file it describes, so a schema change fails there rather than here silently.
//!
//! A pair this table has no shape for gets the envelope's: `t` and `seq` are integers whatever the
//! schema (spec §1.5, "what binds without the schema"), and the envelope is never `null`. Each part
//! of the writer that learns to write a message adds that message's shape.

use alloc::string::String;

/// An integer field and the range its schema gives it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct IntegerField {
    /// Where the field is: a JSON Pointer, `*` for any one name or index.
    pub(crate) at: &'static str,
    pub(crate) min: i64,
    pub(crate) max: i64,
}

/// What spec §1.5 needs to know of one schema id.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Shape {
    pub(crate) integers: &'static [IntegerField],
    /// Members that are not `null`: the ones the schema names and gives a type that excludes it.
    pub(crate) never_null: &'static [&'static str],
}

const SAFE: i64 = crate::write::number::SAFE_INTEGER_MAX;

const ENVELOPE_NEVER_NULL: [&str; 5] = ["/event", "/t", "/seq", "/run", "/_schema"];

/// A pair the writer knows no schema for: the envelope alone.
static ENVELOPE: Shape = Shape {
    integers: &[
        IntegerField {
            at: "/t",
            min: 0,
            max: SAFE,
        },
        IntegerField {
            at: "/seq",
            min: 0,
            max: SAFE,
        },
    ],
    never_null: &ENVELOPE_NEVER_NULL,
};

static END: Shape = Shape {
    integers: &[
        IntegerField {
            at: "/t",
            min: 0,
            max: SAFE,
        },
        IntegerField {
            at: "/seq",
            min: 1,
            max: SAFE,
        },
        IntegerField {
            at: "/status",
            min: 0,
            max: 255,
        },
    ],
    never_null: &[
        "/event",
        "/t",
        "/seq",
        "/run",
        "/status",
        "/receipt",
        "/redacted",
        "/_schema",
    ],
};

static ERROR: Shape = Shape {
    integers: &[
        IntegerField {
            at: "/t",
            min: 0,
            max: SAFE,
        },
        IntegerField {
            at: "/seq",
            min: 1,
            max: SAFE,
        },
    ],
    // `measured` and `limit` are free values, and may be `null`.
    never_null: &[
        "/event",
        "/t",
        "/seq",
        "/run",
        "/code",
        "/problem",
        "/remedy",
        "/remedy_target",
        "/retryable",
        "/_schema",
    ],
};

/// The shape of the lines whose schema is `id` at `version`. A version the core ships no shape
/// for is a pair it has no schema for (spec §4.5), so it gets the envelope's.
pub(crate) fn shape_for(id: &str, version: &str) -> &'static Shape {
    match (id, version) {
        ("parley-vous.end", "1.0.0") => &END,
        ("parley-vous.error", "1.0.0") => &ERROR,
        _ => &ENVELOPE,
    }
}

impl Shape {
    /// The integer field at `path`, if there is one.
    pub(crate) fn integer_at(&self, path: &[String]) -> Option<&IntegerField> {
        self.integers.iter().find(|f| matches(f.at, path))
    }

    /// Whether `null` is refused at `path`.
    pub(crate) fn forbids_null(&self, path: &[String]) -> bool {
        self.never_null.iter().any(|p| matches(p, path))
    }
}

/// Whether the pointer `pattern` names `path`, a list of already-unescaped reference tokens.
pub(crate) fn matches(pattern: &str, path: &[String]) -> bool {
    let mut tokens = pattern.split('/').skip(1);
    for name in path {
        match tokens.next() {
            Some("*") => {}
            Some(token) if token == escape(name).as_str() => {}
            _ => return false,
        }
    }
    tokens.next().is_none()
}

/// A reference token as RFC 6901 writes it: `~` is `~0` and `/` is `~1`.
pub(crate) fn escape(name: &str) -> String {
    name.replace('~', "~0").replace('/', "~1")
}

/// The JSON Pointer of `path`.
pub(crate) fn pointer(path: &[String]) -> String {
    let mut out = String::new();
    for name in path {
        out.push('/');
        out.push_str(&escape(name));
    }
    out
}
