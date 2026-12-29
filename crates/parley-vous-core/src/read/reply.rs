//! This module owns answering a read once its run has started (spec §9): recording the question,
//! the load, the ranking and the digest, with `budget.ms` checked between them, and the decline in
//! place of the digest when the budget cannot be met. [`query_receipts_authorized`](super::query_receipts_authorized)
//! starts the run and hands it here.

use alloc::boxed::Box;
use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use serde_json::json;

use super::accounting::account_load_admitted;
use super::answer::{
    AnswerCounts, QueryAnswer, QueryDeclined, QueryError, QueryId, QueryOptions, QueryOutcome,
};
use super::budget::{BudgetDecline, BudgetPhase, Deadline, Over, decline};
use super::bundle::LoadedRecord;
use super::evidence::build_load_evidence;
use super::lens::{DigestSpec, digest_for_with_evidence, sufficient_bytes_with_evidence};
use super::load::{Load, LoadOptions, load_for_admitted};
use super::locate::LocateOptions;
use super::query::AcceptedQuery;
use super::rank::{Ranking, rank_records};
use super::recorded::{Ports, detail, load_failed, query_message};
use super::respond::{
    decline_on_run, emit_lens, envelope_now, never_fold, warn_held_back, warn_unread,
};
use super::retention::retain_reads;
use crate::messages::{Lens, LensLossBound, QueryWindow};
use crate::port::{Clock, Environment, Filesystem, Randomness, Streams};
use crate::write::{Record, Route, Run};

/// The read in hand: what was asked, its run, its receipt and its recorded query, and its deadline.
struct Asked<'r> {
    accepted: AcceptedQuery,
    opts: &'r QueryOptions,
    deadline: &'r Deadline,
    run: String,
    receipt: String,
    query: QueryId,
    recorded: bool,
    /// The complete npm API emits the decision before the lens and measures a spare sequence digit.
    package_layout: bool,
    source_order: Option<super::lens_order::Sources>,
}

/// Records the query, loads, ranks, answers with the digest or declines, and ends the run. A failure
/// once the query is written says whether the receipt took it ([`QueryError::Unfinished`]).
/// `randomness` names what a retention pass sets aside (`read::retention`).
pub(super) fn answer<F: Filesystem, E: Environment, C: Clock, S: Streams, R: Randomness>(
    ports: &mut Ports<'_, F, C, S>,
    env: &E,
    randomness: &mut R,
    run: &mut Run,
    accepted: AcceptedQuery,
    read: (
        &str,
        &QueryOptions,
        &Deadline,
        super::NumberProfile<'_>,
        bool,
        Option<&super::AdmittedSources>,
    ),
) -> Result<QueryOutcome, QueryError> {
    let record = Record::from_message(&query_message(&accepted, read.1.session.as_deref(), read.5))
        .map_err(QueryError::Write)?;
    let (seq, recorded) = ports
        .emit_recorded(run, Route::Stdout, &record)
        .map_err(|error| QueryError::Unfinished {
            recorded: None,
            status: None,
            error: Box::new(error),
        })?;
    // From here the query is written: a later failure still says whether the receipt took it.
    finish(ports, env, randomness, run, accepted, read, (seq, recorded)).map_err(|error| {
        QueryError::Unfinished {
            recorded: Some(recorded),
            status: None,
            error: Box::new(error),
        }
    })
}

/// The rest of a read once its query record is written: the step that says so, the load, the
/// ranking, and the digest or the decline.
fn finish<F: Filesystem, E: Environment, C: Clock, S: Streams, R: Randomness>(
    ports: &mut Ports<'_, F, C, S>,
    env: &E,
    randomness: &mut R,
    run: &mut Run,
    accepted: AcceptedQuery,
    (cwd, opts, deadline, numbers, package_layout, admitted): (
        &str,
        &QueryOptions,
        &Deadline,
        super::NumberProfile<'_>,
        bool,
        Option<&super::AdmittedSources>,
    ),
    (seq, recorded): (u64, bool),
) -> Result<QueryOutcome, QueryError> {
    recorded_step(ports, run, &accepted)?;
    let load_options = LoadOptions {
        locate: LocateOptions {
            cwd: Some(String::from(cwd)),
            history: opts.history.clone(),
        },
        sidecars: opts.sidecars,
        validate: opts.validate,
    };
    let javascript = numbers.javascript();
    let source_order = package_layout.then(super::lens_order::Sources::default);
    let numbers = source_order
        .as_ref()
        .map_or(numbers, |order| super::NumberProfile::Ordered {
            javascript: numbers.javascript(),
            validator: numbers.validator(),
            order,
        });
    let load = match load_for_admitted(ports.fs, env, &load_options, numbers, admitted) {
        Ok(load) => load,
        Err(error) => return Err(load_failed(ports, run, error)),
    };
    if let Some(v) = numbers.validator() {
        super::open::finish_validation(ports, run, v)?;
    }
    let own = String::from(run.started().writer.id());
    let asked = Asked {
        accepted,
        opts,
        deadline,
        run: own.clone(),
        receipt: run.started().place.path.clone(),
        query: QueryId { run: own, seq },
        recorded,
        package_layout,
        source_order,
    };
    if let Some(over) = past(ports, &asked) {
        return declined(ports, run, asked, (BudgetPhase::Load, over), load);
    }
    // A line the reader could not hold is said, not passed over (flyingrobots/parley-vous#198).
    warn_held_back(ports, run, &load, admitted)?;
    if javascript {
        super::respond::warn_numbers(ports, run, &load, admitted)?;
    }
    // A source the load could not read may hold records in the window: the lens says `count-only`
    // for it, which cannot say why, so the read warns as well (flyingrobots/parley-vous#532).
    warn_unread(ports, run, &load, admitted)?;
    let (inside, counts) = window_of(&load, &asked.run, asked.accepted.window(), admitted);
    let ranking = rank_records(asked.accepted.view(), &inside);
    ranking_step(ports, run, &asked.accepted, &ranking, &counts)?;
    if let Some(over) = past(ports, &asked) {
        return declined(ports, run, asked, (BudgetPhase::Rank, over), load);
    }
    let never = never_fold(&load, &inside);
    digest_and_end(
        ports,
        randomness,
        run,
        asked,
        (ranking, counts, &never),
        load,
        admitted,
    )
}

/// The step that says the read was recorded.
fn recorded_step<F: Filesystem, C: Clock, S: Streams>(
    ports: &mut Ports<'_, F, C, S>,
    run: &mut Run,
    accepted: &AcceptedQuery,
) -> Result<u64, QueryError> {
    ports.step(
        run,
        String::from("recorded the read before answering it"),
        "spec §9: a query is itself an event, so the store learns what was asked and a result can name the query it answers",
        detail(json!({
            "view": accepted.view().as_str(),
            "window": accepted.window(),
            "budget": accepted.budget(),
            "budget_defaulted": accepted.budget_defaulted(),
        }), accepted.fold()),
    )
}

/// The deadline's check before the digest is built: what passed it, if it did.
fn past<F: Filesystem, C: Clock, S: Streams>(
    ports: &mut Ports<'_, F, C, S>,
    asked: &Asked<'_>,
) -> Option<Over> {
    let reading = asked.deadline.check(ports.clock);
    reading.passed.then_some(Over {
        elapsed: Some(reading.elapsed),
        ..Over::default()
    })
}

/// The step that says how the window ranked.
fn ranking_step<F: Filesystem, C: Clock, S: Streams>(
    ports: &mut Ports<'_, F, C, S>,
    run: &mut Run,
    accepted: &AcceptedQuery,
    ranking: &Ranking,
    counts: &AnswerCounts,
) -> Result<u64, QueryError> {
    ports.step(
        run,
        format!(
            "ranked {} record(s) of the window by the {} view",
            counts.in_window,
            accepted.view().as_str()
        ),
        "spec §9's purpose is the ranking function, not a filter: every record in the window is ranked, so a bound cuts the tail of one total order and can say how long that tail was (flyingrobots/parley#49)",
        detail(json!({
            "scanned": counts.scanned,
            "in_window": counts.in_window,
            "undated": counts.undated,
            "own": counts.own,
            "view": accepted.view().as_str(),
            "implies_change": ranking.implies_change,
            "tiers": {
                "failure": ranking.counts.failure,
                "surface": ranking.counts.surface,
                "other": ranking.counts.other,
                "failed_runs": ranking.counts.failed_runs,
                "undetermined_runs": ranking.counts.undetermined_runs,
                "succeeded_runs": ranking.counts.succeeded_runs,
            },
        }), None),
    )
}

/// What the digest named and left out.
struct Tally {
    answered: usize,
    excluded: usize,
    folded: usize,
}

fn tally_for(digested: &super::lens::Digested<'_>) -> (BTreeSet<(String, u64)>, Tally) {
    let named: BTreeSet<(String, u64)> = digested
        .records
        .iter()
        .map(|r| (r.run.clone(), r.seq))
        .collect();
    let tally = Tally {
        answered: named.len(),
        excluded: digested.excluded,
        folded: digested.folded,
    };
    (named, tally)
}

fn record_tally<F: Filesystem, C: Clock, S: Streams>(
    ports: &mut Ports<'_, F, C, S>,
    run: &mut Run,
    query: &AcceptedQuery,
    tally: &Tally,
    in_window: usize,
    lens: &Lens,
    digest_bytes: usize,
) -> Result<u64, QueryError> {
    let mut said = detail(
        json!({
            "records_bound": query.budget().records,
            "named": tally.answered,
            "excluded": tally.excluded,
            "folded": tally.folded,
            "loss_bound": match lens.loss.bound {
                LensLossBound::NoneInScope => "none_in_scope",
                LensLossBound::CountOnly => "count_only",
                LensLossBound::Unknown => "unknown",
            },
            "coverage": &lens.coverage,
            "evidence": {
                "stable": lens.evidence.stable,
                "sources": &lens.evidence.sources,
            },
            "window": &lens.window,
            "authority": &lens.authority,
            "digest_bytes": digest_bytes,
        }),
        None,
    );
    if lens.validation.unvalidated != 0 {
        said.insert(
            String::from("validation"),
            json!({ "unvalidated": lens.validation.unvalidated }),
        );
    }
    if let Some(bytes) = query.budget().bytes {
        said.insert(String::from("bytes_bound"), json!(bytes));
    }
    ports.step(
        run,
        answered_with(tally, in_window),
        "spec §9: a result is bounded and reports what it excluded, at least as a count, so a later reader cannot mistake a digest for the whole (flyingrobots/parley#50)",
        said,
    )
}

fn measured_envelope<F: Filesystem, C: Clock, S: Streams>(
    ports: &mut Ports<'_, F, C, S>,
    run: &mut Run,
    package_layout: bool,
) -> Result<(super::lens::LineEnvelope, crate::port::UnixMillis), QueryError> {
    let (mut envelope, wall) = envelope_now(ports, run)?;
    if package_layout {
        // The npm reader writes its decision before the lens and reserves one sequence digit
        // for a warning the writer may raise between them.
        envelope.seq = envelope.seq.saturating_add(1).saturating_mul(10);
    }
    Ok((envelope, wall))
}

/// Builds the digest at the envelope its line will take, checks the deadline and the byte bound a
/// last time, then writes the digest and the step that says what it named, applies the reader's
/// retention to its own receipts (`read::retention`), and ends the run, or declines.
#[allow(
    clippy::too_many_lines,
    reason = "digest building, byte-bound retry measurement, and run ending share the same envelope and evidence"
)]
fn digest_and_end<F: Filesystem, C: Clock, S: Streams, R: Randomness>(
    ports: &mut Ports<'_, F, C, S>,
    randomness: &mut R,
    run: &mut Run,
    asked: Asked<'_>,
    (ranking, counts, never): (Ranking, AnswerCounts, &BTreeSet<String>),
    load: Load,
    admitted: Option<&super::AdmittedSources>,
) -> Result<QueryOutcome, QueryError> {
    let (envelope, wall) = measured_envelope(ports, run, asked.package_layout)?;
    let evidence = admitted.map(|admitted| {
        build_load_evidence(
            &load,
            admitted,
            admitted.identity_mode(),
            Some(&asked.receipt),
        )
    });
    let lens_evidence = evidence.as_ref().map(|e| &e.evidence);
    let authority = admitted.map(super::AdmittedSources::to_effective_authority);
    let unread = load
        .defects
        .iter()
        .any(|d| !admitted.is_some_and(|a| a.is_defect_withheld(d)));
    let spec = DigestSpec {
        query: &asked.accepted,
        answers: &asked.query,
        session: asked.opts.session.as_deref(),
        envelope: &envelope,
        unread,
    };
    let accounting = account_load_admitted(&load, &asked.run, asked.accepted.window(), admitted);
    let producer = run.producer().clone();
    let ranked = ranking.records();
    let digested = digest_for_with_evidence(
        &spec,
        Some(&accounting),
        &producer,
        &ranked,
        Some(&ranking.outcomes),
        never,
        lens_evidence,
        authority.as_ref(),
    )
    .map_err(QueryError::Write)?;
    // The last check: the digest is built and only writing it is left. A byte bound that even an
    // empty digest is over declines here too, beside the deadline when both fail.
    let reading = asked.deadline.check(ports.clock);
    if reading.passed || !digested.fits {
        let total = ranked.len();
        let smallest = |query: &AcceptedQuery| {
            let spec = DigestSpec { query, ..spec };
            sufficient_bytes_with_evidence(
                &spec,
                Some(&accounting),
                &producer,
                total,
                digested.folded,
                lens_evidence,
                authority.as_ref(),
            )
            .map_err(QueryError::Write)
        };
        // When the stated `bytes` cannot hold an empty digest, the digest `digest_for` returned is
        // that empty digest, rendered and checked under the budget as the read stated it.
        let measured_bytes =
            (!digested.fits).then(|| u64::try_from(digested.bytes).unwrap_or(u64::MAX));
        // The decline names an `ms` when the deadline passed, and the line states the budget, so
        // what a retry needs is measured with that `ms` in it: against a stated `bytes` it may be
        // more than this read's empty digest, or more than the `bytes` that held it.
        let sufficient_bytes = match (reading.passed, asked.accepted.budget().bytes) {
            (true, Some(stated)) => {
                let needed = smallest(&asked.accepted.with_ms(reading.elapsed))?;
                let over = u64::try_from(stated).map_or(true, |stated| needed > stated);
                (measured_bytes.is_some() || over).then_some(needed)
            }
            // What a retry needs is the smallest `bytes` that holds the empty digest, the line
            // then stating that very bound: more digits than the `bytes` that could not.
            _ if measured_bytes.is_some() => Some(smallest(&asked.accepted)?),
            _ => None,
        };
        let over = Over {
            elapsed: reading.passed.then_some(reading.elapsed),
            measured_bytes: if asked.package_layout && measured_bytes.is_some() {
                sufficient_bytes
            } else {
                measured_bytes
            },
            sufficient_bytes,
        };
        return declined(ports, run, asked, (BudgetPhase::Digest, over), load);
    }
    let (named, tally) = tally_for(&digested);
    let lens = digested.lens;
    let decision = |ports: &mut Ports<'_, F, C, S>, run: &mut Run, bytes| {
        record_tally(
            ports,
            run,
            &asked.accepted,
            &tally,
            counts.in_window,
            &lens,
            bytes,
        )
    };
    if asked.package_layout {
        decision(ports, run, digested.bytes)?;
    }
    let (emitted, digest_bytes) = emit_lens(
        ports,
        run,
        &lens,
        wall,
        asked
            .source_order
            .as_ref()
            .map(|s| s.lens(&lens, &load, asked.accepted.window())),
    )?;
    let digest_line = String::from(emitted.line.text());
    if !asked.package_layout {
        decision(ports, run, digest_bytes)?;
    }
    // The answer is built: retention now cannot delete beneath this read's evaluation.
    retain_reads(ports, randomness, run, asked.opts.retention, &load)?;
    let ended = run
        .end(ports.fs, ports.clock, ports.streams, 0)
        .map_err(QueryError::Write)?;
    // The ranking stops where the digest does; its outcomes and counts stay the window's.
    let mut ranking = ranking;
    ranking
        .ranked
        .retain(|r| named.contains(&(r.record.run.clone(), r.record.seq)));
    Ok(QueryOutcome::Answered(Box::new(QueryAnswer {
        run: asked.run,
        receipt: asked.receipt,
        query: asked.query,
        accepted: asked.accepted,
        ranking,
        digest: lens,
        digest_bytes,
        digest_line,
        counts: AnswerCounts {
            answered: tally.answered,
            excluded: tally.excluded,
            folded: tally.folded,
            ..counts
        },
        load,
        status: ended.status,
        recorded: asked.recorded,
    })))
}

/// The decision of the step that follows the digest.
fn answered_with(tally: &Tally, in_window: usize) -> String {
    if tally.excluded == 0 {
        return format!(
            "answered with all {} ranked record(s): the budget cut nothing",
            tally.answered
        );
    }
    let folded = if tally.folded == 0 {
        String::new()
    } else {
        format!(
            ", {} of them folded into a run of the same invocation and result",
            tally.folded
        )
    };
    format!(
        "answered with {} of {in_window} ranked record(s) and excluded {}{folded}",
        tally.answered, tally.excluded
    )
}

/// Reports the decline of what could not be met at a phase on the run, ends it, and says what the
/// read came to.
fn declined<F: Filesystem, C: Clock, S: Streams>(
    ports: &mut Ports<'_, F, C, S>,
    run: &mut Run,
    asked: Asked<'_>,
    (phase, over): (BudgetPhase, Over),
    load: Load,
) -> Result<QueryOutcome, QueryError> {
    let last = phase == BudgetPhase::Digest;
    let refusal: BudgetDecline = decline(asked.accepted.budget(), phase, last, over);
    let status = decline_on_run(ports, run, &refusal)?;
    Ok(QueryOutcome::Declined(Box::new(QueryDeclined {
        run: asked.run,
        receipt: asked.receipt,
        query: asked.query,
        accepted: asked.accepted,
        decline: refusal,
        load,
        status,
        recorded: asked.recorded,
    })))
}

/// The records of other runs the window holds, and the counts of what it was drawn from: a read
/// does not answer itself, a record with no usable `t` is in no window, and a withheld run
/// (contracts Table 3d rows 1 to 4, 7) is excluded before counting, ranking, folding, or cutting.
fn window_of<'l>(
    load: &'l Load,
    own_run: &str,
    window: &QueryWindow,
    admitted: Option<&super::AdmittedSources>,
) -> (Vec<&'l LoadedRecord>, AnswerCounts) {
    let (from, to) = bounds(window);
    let mut counts = AnswerCounts::default();
    let mut inside: Vec<&LoadedRecord> = Vec::new();
    for record in load.bundles.iter().flat_map(|b| b.records.iter()) {
        if admitted.is_some_and(|a| a.is_run_withheld(&record.run)) {
            continue;
        }
        counts.scanned += 1;
        if record.run == own_run {
            counts.own += 1;
        } else if let Some(t) = record.t {
            if (from..=to).contains(&t) {
                inside.push(record);
            }
        } else {
            counts.undated += 1;
        }
    }
    counts.in_window = inside.len();
    (inside, counts)
}

/// The window's bounds as the `t` they are compared with. A planned window is 0 to 2^53-1, so
/// neither conversion fails.
fn bounds(window: &QueryWindow) -> (u64, u64) {
    (
        window.from.and_then(|v| u64::try_from(v).ok()).unwrap_or(0),
        window.to.and_then(|v| u64::try_from(v).ok()).unwrap_or(0),
    )
}
