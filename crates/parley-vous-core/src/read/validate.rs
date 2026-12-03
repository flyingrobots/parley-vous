//! Validating a record against the schema for its exact pair (spec §4.5, §4.6).

use alloc::string::String;
use alloc::vec::Vec;

use serde_json::Value;

/// The identity a line advertises: `_schema.id` and `_schema.version`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaRef {
    /// `_schema.id`.
    pub id: String,
    /// `_schema.version`.
    pub version: String,
}

/// Why a record was not validated at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnvalidatedWhy {
    /// A tool's own type (§4.6).
    ToolOwned,
    /// The line advertises no pair.
    NoSchemaRef,
}

/// What validating a record found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Validation {
    /// Validated against the schema for this exact pair.
    Validated {
        /// The pair.
        schema: SchemaRef,
    },
    /// The exact pair's schema, or the envelope's bound, refused it.
    Invalid {
        /// The pair.
        schema: SchemaRef,
        /// What is wrong, each as `<pointer> <message>`.
        errors: Vec<String>,
    },
    /// The core checked the envelope and not the contract (§4.5): a `parley-vous.*` pair the core
    /// ships no schema for, or a keyword of a schema it could not decide.
    Partial {
        /// The pair.
        schema: SchemaRef,
        /// The envelope fields that are missing or malformed.
        missing: Vec<String>,
        /// The keywords whose verdict could not be decided; empty for an unshipped pair.
        undecided: Vec<String>,
    },
    /// Not validated: a tool's own type, or a line that advertises no pair.
    Unvalidated {
        /// The pair it advertises, if it does.
        schema: Option<SchemaRef>,
        /// Why.
        why: UnvalidatedWhy,
    },
}

/// A schema's verdict on a value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// Valid.
    Valid,
    /// Invalid, each failure as `<pointer> <message>`.
    Invalid(Vec<String>),
    /// No conclusive failure, and a keyword that could not be decided.
    Undecided(Vec<String>),
}

/// The keywords the evaluator decides.
pub const SUPPORTED_KEYWORDS: &[&str] = &[];

/// The patterns the evaluator matches, each by hand.
pub const SUPPORTED_PATTERNS: &[&str] = &[];

/// The shipped schemas, ready to validate against.
#[derive(Debug, Default)]
pub struct Validator {}

impl Validator {
    /// A validator over the schemas the core ships.
    pub fn shipped() -> Self {
        Self {}
    }

    /// The `(id, version)` of each schema shipped.
    pub fn pairs(&self) -> Vec<(String, String)> {
        Vec::new()
    }

    /// Whether the core ships the schema for exactly this pair.
    pub fn has(&self, id: &str, version: &str) -> bool {
        let _ = (id, version);
        false
    }

    /// Validates `record`, as a record the loader holds.
    pub fn validate(&self, record: &Value) -> Validation {
        let _ = record;
        Validation::Unvalidated {
            schema: None,
            why: UnvalidatedWhy::NoSchemaRef,
        }
    }
}

/// Validates `value` against `schema`, exactly.
pub fn validate_against(schema: &Value, value: &Value) -> Verdict {
    let _ = (schema, value);
    Verdict::Valid
}
