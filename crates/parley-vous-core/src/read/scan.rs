//! Looking at the text of a line without building a value.

/// How deeply a line may nest for this reader to read it, counting the line's own object as the
/// first level: `serde_json`'s recursion limit. Spec §1.5 asks every reader for at least 64.
pub const READER_DEPTH_LIMIT: usize = 127;
