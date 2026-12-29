//! An explicit constructor attaches to an existing receipt without writing a bootstrap.

use super::{
    History, HistorySelection, LineWriter, Place, ReceiptPaths, Record, RunBootstrap, RunId,
    SchemaRef, Scrub, SecretSet, Started, String,
};
use crate::location::Where;
use crate::port::{Clock, Environment, Filesystem, MonotonicNanos, UnixMillis};
use crate::write::{OutputMode, Refusal};
use serde_json::{Map, Value};

pub(crate) struct DirectBootstrap {
    pub tool: String,
    pub version: String,
    pub hostname: String,
    pub pid: Option<i64>,
    pub instance: Option<String>,
    pub session: Option<String>,
    pub dry_run: bool,
}

impl DirectBootstrap {
    pub(in crate::write) fn record(
        &self,
        place: &Place,
        history: &History,
        inv: Option<&str>,
    ) -> Result<Record, Refusal> {
        let message = RunBootstrap {
            event: "run".into(),
            t: 0,
            seq: 0,
            run: String::new(),
            tool: self.tool.clone(),
            v: self.version.clone(),
            inv: inv.map(String::from),
            inv_derivation: inv.map(|_| String::from(crate::write::inv::INV_DERIVATION)),
            triggered_by: None,
            session: self.session.clone(),
            paths: ReceiptPaths {
                receipt: place.path.clone(),
                extra: history.path().map_or_else(Map::new, |path| {
                    Map::from_iter([("history".into(), Value::String(path.into()))])
                }),
            },
            schema: SchemaRef {
                id: RunBootstrap::SCHEMA_ID.into(),
                version: RunBootstrap::SCHEMA_VERSION.into(),
            },
            producer: crate::write::placeholder_producer(),
            dry_run: self.dry_run.then_some(true),
            extra: Map::new(),
        };
        Record::from_message(&message).map(|record| {
            record.ordered(&[
                "tool",
                "v",
                "inv",
                "inv_derivation",
                "session",
                "paths",
                "dry_run",
            ])
        })
    }
}

struct PlaceholderClock;

impl Clock for PlaceholderClock {
    fn wall(&mut self) -> UnixMillis {
        UnixMillis::new(0)
    }

    fn monotonic(&mut self) -> MonotonicNanos {
        MonotonicNanos::new(0)
    }
}

impl Started {
    #[expect(
        clippy::too_many_arguments,
        reason = "an explicit attachment supplies independent host ports and run state"
    )]
    pub(crate) fn attach<F: Filesystem, E: Environment, C: Clock>(
        fs: &mut F,
        env: &E,
        clock: &mut C,
        id: RunId,
        dir: String,
        path: String,
        secrets: SecretSet,
        output: OutputMode,
        selection: HistorySelection,
        metadata: &DirectBootstrap,
    ) -> Result<Self, Refusal> {
        let mut history = History::open(fs, env, clock, &secrets, selection);
        let place = Place {
            kind: Where::Repo,
            dir,
            path,
            relocated: None,
            left_behind: alloc::vec::Vec::new(),
            ignore_created: None,
            handle: None,
        };
        let mut writer = LineWriter::new(id, secrets);
        writer.set_producer(crate::messages::Producer {
            tool: metadata.tool.clone(),
            v: metadata.version.clone(),
            hostname: metadata.hostname.clone(),
            pid: metadata.pid,
            instance: metadata.instance.clone(),
        });
        let bootstrap = metadata.record(&place, &history, None).and_then(|record| {
            writer.line(
                &mut PlaceholderClock,
                &record,
                &Scrub::Writer { verbatim: &[] },
            )
        });
        let bootstrap = match bootstrap {
            Ok(line) => line,
            Err(error) => {
                history.close(fs);
                return Err(error);
            }
        };
        writer.rewind_to(0);
        let mut place = place;
        place.handle = fs.open_dir(&place.dir).ok();
        Ok(Self {
            output,
            bootstrap_delivered: false,
            writer,
            place,
            bootstrap,
            stdout_failure: None,
            warned: false,
            history,
            triggered_by: None,
        })
    }

    pub(in crate::write) fn publish_direct_bootstrap<C: Clock, S: crate::port::Streams>(
        &mut self,
        clock: &mut C,
        streams: &mut S,
        metadata: &DirectBootstrap,
        inv: Option<&str>,
    ) -> Result<(), Refusal> {
        let record = metadata.record(&self.place, &self.history, inv)?;
        let line = self
            .writer
            .line(clock, &record, &Scrub::Writer { verbatim: &[] })?;
        self.stdout_failure = self
            .output
            .write(
                streams,
                crate::port::StreamName::Stdout,
                &line,
                self.writer.secrets(),
            )
            .err();
        self.bootstrap_delivered = self.output.is_protocol() && self.stdout_failure.is_none();
        self.bootstrap = line;
        Ok(())
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]
mod tests {
    use super::*;
    use crate::memory::{MemoryClock, MemoryEnvironment, MemoryFilesystem};
    use crate::port::{Access, UnixNanos};
    use crate::read::{SchemaRef as ReadSchemaRef, Validation, Validator};
    use crate::write::INV_DERIVATION;
    use alloc::format;
    use alloc::vec::Vec;

    fn sample_context() -> (DirectBootstrap, Place, History, LineWriter, MemoryClock) {
        let mut fs = MemoryFilesystem::new(UnixNanos::new(0));
        fs.create_dir_all("/work", Access::Default).unwrap();
        let env = MemoryEnvironment::new("/work");
        let mut clock =
            MemoryClock::new(UnixMillis::new(1_796_181_228_333), MonotonicNanos::new(0));
        let history = History::open(
            &mut fs,
            &env,
            &mut clock,
            &SecretSet::none(),
            HistorySelection::Off,
        );
        let place = Place {
            kind: Where::Repo,
            dir: String::from("/work"),
            path: String::from("/work/receipt.jsonl"),
            relocated: None,
            left_behind: Vec::new(),
            ignore_created: None,
            handle: None,
        };
        let metadata = DirectBootstrap {
            tool: String::from("count"),
            version: String::from("0.1.0"),
            hostname: String::from("test-host"),
            pid: Some(42),
            instance: None,
            session: Some(String::from("ses-direct")),
            dry_run: true,
        };
        let id = RunId::parse("01M81NYC9E28S33150VJB8ZP7E").unwrap();
        let mut writer = LineWriter::new(id, SecretSet::none());
        writer.set_producer(crate::messages::Producer {
            tool: metadata.tool.clone(),
            v: metadata.version.clone(),
            hostname: metadata.hostname.clone(),
            pid: metadata.pid,
            instance: metadata.instance.clone(),
        });
        (metadata, place, history, writer, clock)
    }

    #[test]
    fn direct_bootstrap_record_with_inv_emits_inv_derivation_in_canonical_order_and_validates() {
        // Oracle: RFC 0001 Table 5 (`inv` and `inv_derivation` paired) and standard bootstrap order.
        let (metadata, place, history, mut writer, mut clock) = sample_context();
        let inv = "a".repeat(64);
        let record = metadata.record(&place, &history, Some(&inv)).unwrap();
        let line = writer
            .line(&mut clock, &record, &Scrub::Writer { verbatim: &[] })
            .unwrap();
        let raw = line.text();
        let parsed: Value = serde_json::from_str(raw).unwrap();

        assert_eq!(parsed["inv"].as_str(), Some(inv.as_str()));
        assert_eq!(parsed["inv_derivation"].as_str(), Some(INV_DERIVATION));

        let positions: Vec<usize> = [
            "event",
            "t",
            "seq",
            "run",
            "producer",
            "tool",
            "v",
            "inv",
            "inv_derivation",
            "session",
            "paths",
            "dry_run",
            "_schema",
        ]
        .iter()
        .map(|key| {
            raw.find(&format!("\"{key}\":"))
                .unwrap_or_else(|| panic!("missing key {key:?} in {raw}"))
        })
        .collect();
        assert!(
            positions.windows(2).all(|pair| pair[0] < pair[1]),
            "bootstrap keys out of canonical order: {raw}"
        );

        assert_eq!(
            Validator::shipped().validate(&parsed),
            Validation::Validated {
                schema: ReadSchemaRef {
                    id: String::from("parley-vous.run.bootstrap"),
                    version: String::from("1.0.0"),
                },
            }
        );
    }

    #[test]
    fn direct_bootstrap_record_without_inv_omits_inv_and_inv_derivation_and_validates() {
        // Oracle: RFC 0001 Table 5: when `inv` is absent, both `inv` and `inv_derivation` are absent.
        let (metadata, place, history, mut writer, mut clock) = sample_context();
        let record = metadata.record(&place, &history, None).unwrap();
        let line = writer
            .line(&mut clock, &record, &Scrub::Writer { verbatim: &[] })
            .unwrap();
        let raw = line.text();
        let parsed: Value = serde_json::from_str(raw).unwrap();

        assert!(parsed.get("inv").is_none(), "unexpected inv in {raw}");
        assert!(
            parsed.get("inv_derivation").is_none(),
            "unexpected inv_derivation in {raw}"
        );
        assert_eq!(
            Validator::shipped().validate(&parsed),
            Validation::Validated {
                schema: ReadSchemaRef {
                    id: String::from("parley-vous.run.bootstrap"),
                    version: String::from("1.0.0"),
                },
            }
        );
    }
}
