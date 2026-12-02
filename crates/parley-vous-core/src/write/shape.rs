//! This module owns what the writer knows of a message's integer fields and of the members that
//! may not be `null`, so it can hold a line to spec §1.5 rules 1 and 3.
//!
//! A schema cannot see the text of a line, so the rules are the writer's to enforce, and it needs
//! to know which members they apply to. A [`Shape`] says so for one schema id, in JSON Pointers
//! in which `*` stands for any one name or array index. The shapes are written out here, not read
//! from the schemas at run time, because the core holds no schema document (that is the schema
//! check's, a later part of flyingrobots/parley-vous#222). The table is `shape_table.rs`, written
//! by `scripts/shape-table.ts` from every `schemas/*.schema.json`, so every message of the
//! repository has a row, and `bun test` fails when the file is stale. `tests/write_shape.rs` holds
//! the writer to the schemas, field by field.
//!
//! Each row says three things of a message: its integer fields and their ranges, the members of one
//! kind of value (so a field redaction turned into a string is seen), and the members that may not
//! be `null`.
//!
//! A pair with no row (a tool's own, or a version of a repository id the core ships no schema for)
//! gets the envelope's: `t` and `seq` are integers whatever the schema (spec §1.5, "what binds
//! without the schema"), and the envelope is never `null`. A tool's own integer fields are the
//! schema check's (it needs the tool's schema, spec §4.2).

use alloc::string::String;

use crate::write::shape_table::TABLE;

/// An integer field and the range its schema gives it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct IntegerField {
    /// Where the field is: a JSON Pointer, `*` for any one name or index.
    pub(crate) at: &'static str,
    pub(crate) min: i64,
    pub(crate) max: i64,
}

/// The kind of value a schema gives a member, other than an integer (those are `integers`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    String,
    Boolean,
    Number,
    Object,
    Array,
}

/// A member the schema gives one kind of value.
#[derive(Debug, Clone, Copy)]
pub(crate) struct TypedField {
    pub(crate) at: &'static str,
    pub(crate) kind: Kind,
}

/// What spec §1.5 needs to know of one schema id.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Shape {
    pub(crate) integers: &'static [IntegerField],
    /// Members of one kind of value, so a line that redaction turned into another (a boolean field
    /// that held a declared secret, now the string `[redacted]`) is seen, not written.
    pub(crate) types: &'static [TypedField],
    /// Members that are not `null`: the ones the schema names and gives a type that excludes it.
    pub(crate) never_null: &'static [&'static str],
}

const SAFE: i64 = crate::write::number::SAFE_INTEGER_MAX;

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
    types: &[
        TypedField {
            at: "/event",
            kind: Kind::String,
        },
        TypedField {
            at: "/run",
            kind: Kind::String,
        },
        TypedField {
            at: "/_schema",
            kind: Kind::Object,
        },
    ],
    never_null: &["/event", "/t", "/seq", "/run", "/_schema"],
};

/// The shape of the lines whose schema is `id` at `version`: every message schema of the
/// repository has a row in `shape_table.rs`. A pair with none (a tool's own, or a version the core
/// ships no schema for, spec §4.5) gets the envelope's.
pub(crate) fn shape_for(id: &str, version: &str) -> &'static Shape {
    TABLE
        .iter()
        .find(|(known, at, _)| *known == id && *at == version)
        .map_or(&ENVELOPE, |(_, _, shape)| shape)
}

impl Shape {
    /// The integer field at `path`, if there is one.
    pub(crate) fn integer_at(&self, path: &[String]) -> Option<&IntegerField> {
        self.integers.iter().find(|f| matches(f.at, path))
    }

    /// The kind of value the schema gives the member at `path`, if it gives one.
    pub(crate) fn kind_at(&self, path: &[String]) -> Option<Kind> {
        self.types
            .iter()
            .find(|f| matches(f.at, path))
            .map(|f| f.kind)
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
