//! This module owns rules R7 to R10: the terminal event and the status it gives (spec §3.3,
//! §3.4), the aggregate `redacted` (spec §3.3), the receipt's copies of what the streams carried
//! (spec §5), and the startup failure a discovery run must list (spec §4.2).
//!
//! Only the named run's lines are evidence ([`Named::owns`]): a line of another run is R6's
//! finding and never satisfies or receives the named run's judgements. A stream's last line is
//! its last newline-terminated line, parsed or not (§5.4), and is complete only as an `end` of the
//! named run.

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use serde_json::{Number, Value};

use super::lines::{Findings, Line, count, describe, same};
use super::start::Named;
use super::{Captured, Source};

/// The exact `i64` value of a JSON number when it is a whole number within `i64` range, whatever
/// its spelling (`-0`, `-0.0`, `0.0`, `1.0`, `1e2`, etc.).
pub(super) fn exact_i64(number: &Number) -> Option<i64> {
    let token = number.to_string();
    let decimal = crate::number::decimal(&token)?;
    if decimal.digits.is_empty() {
        return Some(0);
    }
    if decimal.exponent.negative {
        return None;
    }
    let zeros = decimal
        .exponent
        .small()
        .and_then(|power| usize::try_from(power).ok())?;
    // `i64::MIN` and `i64::MAX` have 19 decimal digits; anything longer cannot fit `i64`.
    let total_digits = decimal.digits.len().checked_add(zeros)?;
    if total_digits > 19 {
        return None;
    }
    let mut canonical = String::with_capacity(total_digits.saturating_add(1));
    if decimal.negative {
        canonical.push('-');
    }
    canonical.push_str(&decimal.digits);
    canonical.extend(core::iter::repeat_n('0', zeros));
    canonical.parse::<i64>().ok()
}

/// The status an `end` gives, when it is an integer, normalized to a canonical integer `Number`
/// when it fits `i64` while preserving exact integer statuses outside `i64` range.
pub(super) fn status_of(end: &Line) -> Option<Number> {
    let Value::Number(number) = end.get("status")? else {
        return None;
    };
    if let Some(value) = exact_i64(number) {
        return Some(Number::from(value));
    }
    let token = number.to_string();
    if crate::number::is_integer(&token) != Some(true) {
        return None;
    }
    crate::number::render(&token)
        .ok()
        .and_then(|canonical| canonical.parse::<Number>().ok())
        .or_else(|| Some(number.clone()))
}

/// Whether `status` is the integer `k`.
pub(super) fn status_is(status: Option<&Number>, k: u64) -> bool {
    status.is_some_and(|n| {
        exact_i64(n)
            .and_then(|v| u64::try_from(v).ok())
            .or_else(|| n.as_u64())
            == Some(k)
    })
}

/// The run's final `seq`: the greatest integer `seq` among `lines`, if any has one.
pub(super) fn final_seq<'a>(lines: impl IntoIterator<Item = &'a Line>) -> Option<u64> {
    lines.into_iter().filter_map(Line::seq).max()
}

/// The finding for an `end` whose `seq` is not the run's final one: an `end` that states no
/// integer `seq` never is.
pub(super) fn is_final(end: &Line, final_seq: Option<u64>) -> bool {
    end.seq().is_some() && end.seq() == final_seq
}

pub(super) fn not_final(end: &Line, final_seq: Option<u64>) -> String {
    let last = final_seq.map_or_else(|| String::from("-1"), |s| format!("{s}"));
    format!(
        "end seq {} is not the run's final seq {last}",
        describe(end.get("seq"))
    )
}

/// R7 and R9 for a run that bootstrapped: stdout's `end` and the receipt's. Returns the status.
pub(super) fn bootstrapped<'a>(
    c: &'a Captured,
    named: &Named<'_>,
    out: &mut Findings,
) -> Option<Number> {
    let mine: Vec<&Line> = c.all().filter(|l| named.owns(l)).collect();
    let end_of = |last: Option<&'a Line>, n: usize| {
        last.filter(|l| l.n == n && l.is("end") && named.owns(l))
    };
    let last_out = c.stdout.last();
    let last_rec = c.receipt.last();
    let out_end = end_of(last_out, c.counts.stdout);
    let rec_end = end_of(last_rec, c.counts.receipt);
    if c.receipt_given() && rec_end.is_none() {
        out.add(
            ("R7.receipt_no_end", "§3.3"),
            Source::Receipt,
            c.counts.receipt,
            "last receipt line is not end",
        );
    }
    let status = match out_end {
        None => {
            out.add(
                ("R7.no_end", "§3.3"),
                Source::Stdout,
                c.counts.stdout,
                "last stdout line is not end: incomplete lifecycle evidence, EOF is not success",
            );
            None
        }
        Some(end) => {
            let rec_n = last_rec.map_or(0, |l| l.n);
            stdout_end(c, named, &mine, (end, rec_end, rec_n), out)
        }
    };
    if c.receipt_given() {
        retained(c, named, out);
    }
    status
}

fn stdout_end(
    c: &Captured,
    named: &Named<'_>,
    mine: &[&Line],
    (end, rec_end, rec_n): (&Line, Option<&Line>, usize),
    out: &mut Findings,
) -> Option<Number> {
    let status = status_of(end);
    if rec_end.is_some_and(|r| !same(r.get("seq"), end.get("seq"))) {
        out.add(
            ("R7.end_seq", "§3.3"),
            Source::Receipt,
            rec_n,
            "end seq differs between stdout and receipt",
        );
    }
    let last = final_seq(mine.iter().copied());
    if !is_final(end, last) {
        out.add(
            ("R7.end_not_final", "§3.3"),
            Source::Stdout,
            end.n,
            not_final(end, last),
        );
    }
    if let Some(end_seq) = end.seq() {
        for line in mine.iter().filter(|l| l.seq().is_some_and(|s| s > end_seq)) {
            out.add(
                ("R7.after_end", "§3.3"),
                line.source,
                line.n,
                "event after end",
            );
        }
    }
    if c.stderr_present {
        let errors = c
            .stderr
            .iter()
            .filter(|l| l.is("error") && named.owns(l))
            .count();
        status_and_errors(status.as_ref(), errors, (Source::Stdout, end.n), out);
    } else if let Some(receipt_end) =
        rec_end.or_else(|| c.receipt.iter().find(|l| l.is("end") && named.owns(l)))
    {
        let errors = c
            .receipt
            .iter()
            .filter(|l| l.is("error") && named.owns(l))
            .count();
        status_and_errors(
            status_of(receipt_end).as_ref(),
            errors,
            (Source::Receipt, receipt_end.n),
            out,
        );
    }
    if mine.iter().filter(|l| l.is("end")).count() > 2 {
        out.add(
            ("R7.multiple_end", "§3.3"),
            Source::Stdout,
            end.n,
            "more than one end event",
        );
    }
    status
}

/// §3.4: status 2 needs a structured error, and status 0 has none.
pub(super) fn status_and_errors(
    status: Option<&Number>,
    errors: usize,
    (source, n): (Source, usize),
    out: &mut Findings,
) {
    let said = if source == Source::Stdout {
        "emitted"
    } else {
        "recorded"
    };
    if status_is(status, 2) && errors == 0 {
        out.add(
            ("R7.status2_no_error", "§3.4"),
            source,
            n,
            format!("status 2 but no structured error was {said}"),
        );
    }
    if status_is(status, 0) && errors > 0 {
        out.add(
            ("R7.status0_with_error", "§3.4"),
            source,
            n,
            format!("status 0 but an error was {said}; a recovered condition is a warning"),
        );
    }
}

/// R9: each of the named run's lines on the streams, the bootstrap line aside, has a copy in the
/// receipt, or a sidecar standing for it there.
fn retained(c: &Captured, named: &Named<'_>, out: &mut Findings) {
    let copies: BTreeSet<(String, u64)> = c.receipt.iter().filter_map(Line::key).collect();
    let sidecars: BTreeSet<(String, u64)> = c
        .receipt
        .iter()
        .filter(|l| l.is("sidecar"))
        .filter_map(|l| Some((String::from(l.run()?), count(l.get("source"))?)))
        .collect();
    let streams = c.stdout.iter().filter(|l| !l.is("run")).chain(&c.stderr);
    for line in streams.filter(|l| named.owns(l)) {
        let Some(key) = line.key() else { continue };
        if !copies.contains(&key) && !sidecars.contains(&key) {
            out.add(
                ("R9.not_retained", "§5"),
                line.source,
                line.n,
                format!(
                    "{} seq {} has no copy or sidecar in the receipt",
                    describe(line.get("event")),
                    describe(line.get("seq"))
                ),
            );
        }
    }
}

/// R7's receipt part with no bootstrap: the receipt ends with `end`, which carries the run's final
/// `seq`; nothing follows its first `end`; its status agrees with the errors on stderr and in the
/// receipt, a copy of one error counted once. Returns the status.
pub(super) fn unbootstrapped(
    c: &Captured,
    named: &Named<'_>,
    out: &mut Findings,
) -> Option<Number> {
    let mine: Vec<&Line> = c.all().filter(|l| named.owns(l)).collect();
    let last = c.receipt.last();
    if !last.is_some_and(|l| l.n == c.counts.receipt && l.is("end") && named.owns(l)) {
        out.add(
            ("R7.receipt_no_end", "§3.3"),
            Source::Receipt,
            c.counts.receipt,
            "last receipt line is not end: incomplete lifecycle evidence, EOF is not success",
        );
    }
    let end = c.receipt.iter().find(|l| l.is("end") && named.owns(l))?;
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
    for line in &mine {
        let below = line.source == Source::Receipt && line.n > end.n;
        let later = matches!((end.seq(), line.seq()), (Some(e), Some(s)) if s > e);
        if below || later {
            out.add(
                ("R7.after_end", "§3.3"),
                line.source,
                line.n,
                "event after end",
            );
        }
    }
    let errors: BTreeSet<Option<u64>> = mine
        .iter()
        .filter(|l| l.source != Source::Stdout && l.is("error"))
        .map(|l| l.seq())
        .collect();
    status_and_errors(status.as_ref(), errors.len(), (Source::Receipt, end.n), out);
    status
}

/// R8: every `end` present, on stdout and in the receipt, says `redacted` as the receipt does.
/// Copies of one event are judged once, stdout's first.
pub(super) fn redacted(c: &Captured, named: &Named<'_>, out: &mut Findings) {
    let head_redacted = c
        .receipt
        .first()
        .is_some_and(|h| h.is("receipt.head") && named.owns(h) && h.get("redacted").is_some());
    let any_redaction = c.receipt.iter().any(|l| l.is("redaction") && named.owns(l));
    let recorded = head_redacted || any_redaction;
    let mut judged: BTreeSet<(String, u64)> = BTreeSet::new();
    for line in c.stdout.iter().chain(&c.receipt) {
        let Some(Value::Bool(said)) = line.get("redacted") else {
            continue;
        };
        if !line.is("end") || !named.owns(line) {
            continue;
        }
        if let Some(key) = line.key()
            && !judged.insert(key)
        {
            continue;
        }
        if !agrees(*said, recorded, status_of(line).as_ref()) {
            out.add(
                ("R8.redacted_aggregate", "§3.3"),
                line.source,
                line.n,
                format!("end.redacted is {said} but the receipt says {recorded}"),
            );
        }
    }
}

/// Whether `end.redacted` agrees with the redactions the receipt records. A recorded one always
/// needs `true`; `true` with none recorded is the fail-closed case of §3.3, which only a run that
/// closed with status 4 can have.
pub(super) fn agrees(redacted: bool, recorded: bool, status: Option<&Number>) -> bool {
    if recorded {
        redacted
    } else {
        !redacted || status_is(status, 4)
    }
}

/// R10: a discovery run that succeeded has a `schema` line for `parley-vous.startup.failed`, an
/// error type every command can produce (§4.2).
pub(super) fn discovery(c: &Captured, status: Option<&Number>, out: &mut Findings) {
    let Some(command) = c.stdout.iter().find(|l| l.is("command")) else {
        return;
    };
    let listed = c.stdout.iter().any(|l| {
        l.is("schema") && l.get("id").and_then(Value::as_str) == Some("parley-vous.startup.failed")
    });
    if status_is(status, 0) && !listed {
        out.add(
            ("R10.help_startup_failed", "§4.2"),
            Source::Stdout,
            command.n,
            "a discovery run has no schema line for parley-vous.startup.failed, an error type every command can produce",
        );
    }
}
