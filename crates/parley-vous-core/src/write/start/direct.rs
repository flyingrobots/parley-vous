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
            inv_derivation: None,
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
        Record::from_message(&message)
            .map(|record| record.ordered(&["tool", "v", "inv", "session", "paths", "dry_run"]))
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
