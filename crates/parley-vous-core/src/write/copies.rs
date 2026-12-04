//! This module owns one event written as two copies: the stream's and the receipt's, which may
//! carry members the stream's omits (`receiptExtra`, spec §1.3).

use alloc::string::String;

use serde_json::{Map, Value};

use crate::port::Clock;
use crate::write::line::{Line, LineWriter};
use crate::write::record::Record;
use crate::write::refusal::Refusal;
use crate::write::scrub::Scrub;
use crate::write::withhold::Check;

/// The copies of one event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Copies {
    receipt: Line,
    stream: Option<Line>,
}

impl Copies {
    /// The stream's copy.
    pub fn stream(&self) -> &Line {
        self.stream.as_ref().unwrap_or(&self.receipt)
    }

    /// The receipt's copy.
    pub fn receipt(&self) -> &Line {
        &self.receipt
    }
}

impl LineWriter {
    /// Not built yet.
    ///
    /// # Errors
    ///
    /// Those of [`LineWriter::line_checked`].
    pub fn copies<C: Clock + ?Sized>(
        &mut self,
        clock: &mut C,
        record: &Record,
        _receipt_extra: &Map<String, Value>,
        scrub: &Scrub<'_>,
        document: Option<&Value>,
    ) -> Result<Copies, Refusal> {
        let check = Check {
            document,
            receipt_only: &[],
        };
        let receipt = self.line_checked(clock, record, scrub, &check)?;
        Ok(Copies {
            receipt,
            stream: None,
        })
    }
}
