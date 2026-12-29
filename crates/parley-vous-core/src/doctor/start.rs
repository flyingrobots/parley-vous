//! This module owns rules R4 and R5: how the run began, with its bootstrap line or its startup
//! failure (spec §3.1, §3.2), which run the capture is about, and the receipt's head (spec §5).

use alloc::format;
use alloc::string::String;

use super::lines::{Findings, Line, count, describe, same};
use super::{Captured, Source};

/// How the run began, and the run every later rule judges: the named run.
#[derive(Debug)]
pub(super) struct Named<'a> {
    /// The bootstrap line, stdout's first protocol line, when there is no startup failure.
    pub(super) boot: Option<&'a Line>,
    /// The startup failure on stderr.
    pub(super) startup: Option<&'a Line>,
    /// A receipt beside no bootstrap line and no startup failure: a failed bootstrap write (§3.4).
    pub(super) unbootstrapped: bool,
    /// The run the capture is about: the bootstrap's, or the receipt head's with no bootstrap.
    pub(super) run: Option<String>,
}

impl Named<'_> {
    /// Whether `line` is evidence about the named run. With no run named, every line is.
    pub(super) fn owns(&self, line: &Line) -> bool {
        !(self.boot.is_some() || self.unbootstrapped)
            || self
                .run
                .as_deref()
                .is_none_or(|run| line.run() == Some(run))
    }

    /// Whether the rules that judge a run apply: a bootstrap line or a receipt without one.
    pub(super) fn judges_a_run(&self) -> bool {
        self.boot.is_some() || self.unbootstrapped
    }
}

/// R4: the bootstrap line or the startup failure, and the named run.
pub(super) fn begin<'a>(c: &'a Captured, out: &mut Findings) -> Named<'a> {
    let mut named = Named {
        boot: None,
        startup: c.stderr.iter().find(|l| l.is("startup.failed")),
        unbootstrapped: false,
        run: None,
    };
    if let Some(startup) = named.startup {
        let run = startup
            .get("run")
            .cloned()
            .unwrap_or(serde_json::Value::String(String::new()));
        named.run = Some(describe(Some(&run)));
        if !c.stdout.is_empty() || !c.receipt.is_empty() || c.stderr.len() > 1 {
            out.add(
                ("R4.startup_alone", "§3.2"),
                Source::Stderr,
                startup.n,
                "startup.failed must be the only line the run emits",
            );
        }
        if startup.seq() != Some(0) {
            out.add(
                ("R4.startup_seq", "§3.2"),
                Source::Stderr,
                startup.n,
                "startup.failed is seq 0",
            );
        }
    } else if let Some(first) = c.stdout.first() {
        bootstrap(c, first, out);
        named.boot = Some(first);
        named.run = first.run().map(String::from);
    } else if c.stdout_present {
        out.add(
            ("R4.no_bootstrap", "§3.1"),
            Source::Stdout,
            0,
            "no stdout lines; a run that bootstrapped has at least the bootstrap line and end",
        );
    }
    if named.boot.is_none() && named.startup.is_none() && c.receipt_given() {
        named.unbootstrapped = true;
        named.run = c.receipt.first().and_then(Line::run).map(String::from);
    }
    named
}

fn bootstrap(c: &Captured, first: &Line, out: &mut Findings) {
    if !first.is("run") {
        out.add(
            ("R4.first_not_bootstrap", "§3.1"),
            Source::Stdout,
            first.n,
            format!(
                "first stdout line is {}, not the bootstrap line",
                describe(first.get("event"))
            ),
        );
    }
    if first.seq() != Some(0) {
        out.add(
            ("R4.bootstrap_seq", "§1.3"),
            Source::Stdout,
            first.n,
            "bootstrap line is seq 0",
        );
    }
    if let Some(mirrored) = c.receipt.iter().find(|l| l.is("run")) {
        out.add(
            ("R4.bootstrap_mirrored", "§3.1"),
            Source::Receipt,
            mirrored.n,
            "bootstrap line is stdout only",
        );
    }
}

/// R5: the receipt's head, first in the receipt and naming the bootstrap's run, tool and version.
pub(super) fn head(c: &Captured, named: &Named<'_>, out: &mut Findings) {
    if named.judges_a_run() && c.receipt_given() {
        let first = c.receipt.first();
        let Some(head) = first.filter(|l| l.is("receipt.head")) else {
            out.add(
                ("R5.head_first", "§5"),
                Source::Receipt,
                first.map_or(0, |l| l.n),
                "first receipt line is not receipt.head",
            );
            return;
        };
        if let Some(boot) = named.boot {
            if !same(head.get("run"), boot.get("run")) {
                out.add(
                    ("R5.head_run", "§5"),
                    Source::Receipt,
                    head.n,
                    "receipt head run differs from bootstrap",
                );
            }
            if !same(head.get("tool"), boot.get("tool")) || !same(head.get("v"), boot.get("v")) {
                out.add(
                    ("R5.head_tool", "§5"),
                    Source::Receipt,
                    head.n,
                    "receipt head tool/v differ from bootstrap",
                );
            }
        }
        if head.get("seq").is_some() && count(head.get("seq")).is_none_or(|seq| seq < 1) {
            out.add(
                ("R5.head_seq", "§1.3"),
                Source::Receipt,
                head.n,
                "receipt head seq is at least 1",
            );
        }
    } else if let Some(boot) = named.boot
        && c.receipt_absent()
    {
        let announced = boot.get("paths").and_then(|p| p.get("receipt"));
        out.add(
            ("R5.receipt_missing", "§3.1"),
            Source::Receipt,
            0,
            format!(
                "receipt announced at {} does not exist",
                describe(announced)
            ),
        );
    }
}
