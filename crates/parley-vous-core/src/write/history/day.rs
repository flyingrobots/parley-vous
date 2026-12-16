//! This module owns the history stream's calendar (spec §8): the UTC day a clock reading falls
//! on, the name of that day's segment, and how many days the stream keeps.
//!
//! A segment is named `YYYY-MM-DD.jsonl`, the UTC date of the reading that chose it, in the
//! proleptic Gregorian calendar. The supported calendar ends at 9999-12-31 (spec §8; the owner's
//! ruling on flyingrobots/parley-vous#369, carried from #207): only a year of four digits has a
//! name, and a reading after that day has none. Such a reading is never clamped, wrapped or
//! truncated to a day that has a name, and no name is fabricated for it: the line it times is not
//! placed on the stream, retention deletes nothing on it, and each is a structured line, while the
//! receipt takes the run as before. Lines carry no `t` before the epoch, so in practice the
//! segments run from 1970-01-01.

use alloc::string::String;

/// Milliseconds in a day.
const DAY_MS: i64 = 86_400_000;

/// `0001-03-01` less `1970-01-01` in days, the shift of the civil algorithm below.
const EPOCH_SHIFT: i64 = 719_468;

/// Days in a 400-year era of the Gregorian calendar.
const ERA_DAYS: i64 = 146_097;

/// The keep window when `PARLEY_VOUS_HISTORY_DAYS` is unset or unusable.
pub const HISTORY_DEFAULT_DAYS: u32 = 14;

/// The widest keep window: a century of daily segments.
pub const HISTORY_MAX_DAYS: u32 = 36_500;

/// The retention safety margin: the UTC day the clock reads when retention runs and the day
/// before it. A segment of either is never deleted, whatever the keep window: a writer whose
/// clock agrees with this one to within a day, or whose append is delayed by less than a day
/// after it read the clock, may still be writing it (spec §8; the owner's ruling on
/// flyingrobots/parley-vous#369). Its clock basis is the core's wall clock, read once per pass; the
/// filesystem's own times are a second, separate guard (the `retain` module).
pub const HISTORY_MARGIN_DAYS: u32 = 2;

/// A UTC day: the days since 1970-01-01.
///
/// Its arithmetic is bounded: a day comes from an `i64` of milliseconds (at most about 1.1e11
/// days from the epoch) or from a parsed four-digit year, so no step below overflows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Day(i64);

impl Day {
    /// The UTC day `millis` milliseconds after the epoch falls on.
    pub(crate) fn of_millis(millis: i64) -> Self {
        Self(millis.div_euclid(DAY_MS))
    }

    /// The day `days` days before this one, or `None` below the calendar's range.
    pub(crate) fn back(self, days: u32) -> Option<Self> {
        self.0.checked_sub(i64::from(days)).map(Self)
    }

    /// The day's date: year, month (1 to 12) and day of the month (1 to 31). Howard Hinnant's
    /// `civil_from_days`.
    fn civil(self) -> (i64, i64, i64) {
        let z = self.0 + EPOCH_SHIFT;
        let era = z.div_euclid(ERA_DAYS);
        let doe = z.rem_euclid(ERA_DAYS);
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / (ERA_DAYS - 1)) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = doy - (153 * mp + 2) / 5 + 1;
        let month = if mp < 10 { mp + 3 } else { mp - 9 };
        let year = yoe + era * 400 + i64::from(month <= 2);
        (year, month, day)
    }

    /// The day of a date, Howard Hinnant's `days_from_civil`. The date is not checked: a caller
    /// that needs a real date compares the result's [`Day::civil`] with what it gave.
    fn from_civil(year: i64, month: i64, day: i64) -> Self {
        let year = year - i64::from(month <= 2);
        let era = year.div_euclid(400);
        let yoe = year.rem_euclid(400);
        let shifted = if month > 2 { month - 3 } else { month + 9 };
        let doy = (153 * shifted + 2) / 5 + day - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        Self(era * ERA_DAYS + doe - EPOCH_SHIFT)
    }

    /// The name of this day's segment, `YYYY-MM-DD.jsonl`, or `None` when its year is not one of
    /// four digits (before year 0 or after 9999).
    pub(crate) fn segment_name(self) -> Option<String> {
        let (year, month, day) = self.civil();
        if !(0..=9999).contains(&year) {
            return None;
        }
        Some(alloc::format!("{year:04}-{month:02}-{day:02}.jsonl"))
    }

    /// The day a segment's name names, or `None` when the name is not exactly one this module
    /// gives: four digits, `-`, two, `-`, two, `.jsonl`, and a real date.
    pub(crate) fn of_segment(name: &str) -> Option<Self> {
        let stem = name.strip_suffix(".jsonl")?;
        let mut parts = stem.split('-');
        let (year, month, day) = (parts.next()?, parts.next()?, parts.next()?);
        if parts.next().is_some() || year.len() != 4 || month.len() != 2 || day.len() != 2 {
            return None;
        }
        let number = |text: &str| -> Option<i64> {
            if !text.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            text.parse().ok()
        };
        let (year, month, day) = (number(year)?, number(month)?, number(day)?);
        if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
            return None;
        }
        let found = Self::from_civil(year, month, day);
        (found.civil() == (year, month, day)).then_some(found)
    }
}

/// How many daily segments the stream keeps, today's included, from the value of
/// `PARLEY_VOUS_HISTORY_DAYS`: a whole number from 1 to [`HISTORY_MAX_DAYS`], written in ASCII
/// decimal digits, with white space around it allowed. Anything else (unset, empty, zero, a sign,
/// a fraction, an exponent, a word, a number past the maximum) is [`HISTORY_DEFAULT_DAYS`]: a
/// retention window is not worth failing a run over.
pub fn history_days(raw: Option<&str>) -> u32 {
    raw.map(str::trim)
        .filter(|text| !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit()))
        .and_then(|text| text.parse::<u32>().ok())
        .filter(|days| (1..=HISTORY_MAX_DAYS).contains(days))
        .unwrap_or(HISTORY_DEFAULT_DAYS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_epoch_and_known_dates_have_their_names() {
        // Oracle: the proleptic Gregorian calendar (ISO 8601), by hand.
        assert_eq!(Day(0).segment_name().as_deref(), Some("1970-01-01.jsonl"));
        assert_eq!(
            Day::of_millis(1_796_181_228_333).segment_name().as_deref(),
            Some("2026-12-02.jsonl")
        );
        assert_eq!(
            Day::of_millis(951_782_400_000).segment_name().as_deref(),
            Some("2000-02-29.jsonl")
        );
        assert_eq!(
            Day::of_millis(253_402_300_799_999)
                .segment_name()
                .as_deref(),
            Some("9999-12-31.jsonl")
        );
        assert_eq!(Day::of_millis(253_402_300_800_000).segment_name(), None);
        assert_eq!(
            Day::of_millis(-1).segment_name().as_deref(),
            Some("1969-12-31.jsonl")
        );
    }

    #[test]
    fn every_name_parses_back_to_its_day() {
        // A relational oracle: naming and parsing are inverse over 0000-01-01 to 9999-12-31.
        let first = Day::from_civil(0, 1, 1);
        let last = Day::from_civil(9999, 12, 31);
        let mut day = first;
        let mut count = 0_u32;
        while day <= last {
            let name = day.segment_name().expect("a four-digit year");
            assert_eq!(Day::of_segment(&name), Some(day), "{name}");
            day = Day(day.0 + 1);
            count += 1;
        }
        assert_eq!(count, 3_652_425, "every day of ten thousand years");
    }

    #[test]
    fn a_name_that_is_not_a_real_date_of_this_grammar_is_no_segment() {
        for name in [
            "2026-02-30.jsonl",
            "2026-13-01.jsonl",
            "2026-00-10.jsonl",
            "2026-1-01.jsonl",
            "+10000-01-01.jsonl",
            "2026-12-04.json",
            "2026-12-04.jsonl.bak",
            "2026-12-0a.jsonl",
            "notes.txt",
            "",
        ] {
            assert_eq!(Day::of_segment(name), None, "{name}");
        }
        assert!(Day::of_segment("2024-02-29.jsonl").is_some());
    }
}
