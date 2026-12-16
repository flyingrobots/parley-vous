//! This module owns the rules for a receipt read with no streams beside it: the record of a run
//! whose streams were prose under `--human` (spec §1.1), or were not kept. The head is first;
//! every line names the head's run; no event appears twice; `end` is last and carries the final
//! `seq`; its status agrees with the errors the receipt holds, and its `redacted` with the head
//! and the `redaction` events. R4 and R9 need the streams and are not run, so a pass here says
//! less than a pass with them.

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use serde_json::{Number, Value};

use super::Source;
use super::lines::{Findings, Line, describe};
use super::terminal::{agrees, final_seq, is_final, not_final, status_and_errors, status_of};

/// R5 to R8 over `receipt`, which held `count` lines. Returns the run and the status.
pub(super) fn receipt_alone(
    receipt: &[Line],
    count: usize,
    out: &mut Findings,
) -> (Option<String>, Option<Number>) {
    let head = receipt.first();
    if !head.is_some_and(|h| h.is("receipt.head")) {
        out.add(
            ("R5.head_first", "§5"),
            Source::Receipt,
            head.map_or(0, |h| h.n),
            "first receipt line is not receipt.head",
        );
    }
    // The head's run, or the first line's when the head is missing.
    let run = head.and_then(Line::run).map(String::from);
    let mut seen: BTreeSet<(String, u64)> = BTreeSet::new();
    for line in receipt {
        if let Some(run) = &run
            && line.run() != Some(run.as_str())
        {
            out.add(
                ("R6.run", "§1.3"),
                Source::Receipt,
                line.n,
                format!("run {} is not this run's {run}", describe(line.get("run"))),
            );
        }
        if let Some(key) = line.key()
            && !seen.insert(key)
        {
            out.add(
                ("R6.duplicate", "§1.3"),
                Source::Receipt,
                line.n,
                format!("seq {} appears twice on receipt", describe(line.get("seq"))),
            );
        }
    }
    let owns = |l: &Line| run.as_deref().is_none_or(|r| l.run() == Some(r));
    let mine: Vec<&Line> = receipt.iter().filter(|l| owns(l)).collect();
    let last = receipt.last();
    if !last.is_some_and(|l| l.n == count && l.is("end") && owns(l)) {
        out.add(
            ("R7.receipt_no_end", "§3.3"),
            Source::Receipt,
            count,
            "last receipt line is not end: incomplete lifecycle evidence, EOF is not success",
        );
    }
    let Some(end) = mine.iter().copied().find(|l| l.is("end")) else {
        return (run, None);
    };
    let status = status_of(end);
    let last_seq = final_seq(mine.iter().copied());
    if !is_final(end, last_seq) {
        out.add(
            ("R7.end_not_final", "§3.3"),
            Source::Receipt,
            end.n,
            not_final(end, last_seq),
        );
    }
    if let Some(end_seq) = end.seq() {
        for line in mine.iter().filter(|l| l.seq().is_some_and(|s| s > end_seq)) {
            out.add(
                ("R7.after_end", "§3.3"),
                Source::Receipt,
                line.n,
                "event after end",
            );
        }
    }
    let errors = mine.iter().filter(|l| l.is("error")).count();
    status_and_errors(status.as_ref(), errors, (Source::Receipt, end.n), out);
    let head_redacted = head.is_some_and(|h| h.is("receipt.head") && h.get("redacted").is_some());
    let recorded = head_redacted || mine.iter().any(|l| l.is("redaction"));
    if let Some(Value::Bool(said)) = end.get("redacted")
        && !agrees(*said, recorded, status.as_ref())
    {
        out.add(
            ("R8.redacted_aggregate", "§3.3"),
            Source::Receipt,
            end.n,
            format!("end.redacted is {said} but the receipt says {recorded}"),
        );
    }
    (run, status)
}
