//! Filtering and sorting the run history.

use crate::save::RunSummary;

pub const SORTS: [&str; 4] = ["Newest", "Oldest", "Score", "Fastest"];
pub const OUTCOMES: [&str; 3] = ["All", "Won", "Died"];

/// Whether `c` can be part of a seed (or of a search for one): a letter, a digit or a dash.
pub fn is_seed_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '-'
}

/// The longest seed search: a whole seed, with its dash.
const SEARCH_LEN: usize = gloam_core::seed::SEED_CHARS + 1;

/// How the runs on show are narrowed and ordered.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HistoryView {
    /// Index into [`SORTS`].
    pub sort: usize,
    /// Index into [`OUTCOMES`].
    pub outcome: usize,
    /// Part of a seed, if set.
    pub search: String,
}

impl HistoryView {
    /// Step option `which` (0 sort, 1 outcome).
    pub fn cycle(&mut self, which: usize) {
        match which {
            0 => self.sort = (self.sort + 1) % SORTS.len(),
            _ => self.outcome = (self.outcome + 1) % OUTCOMES.len(),
        }
    }

    /// The label for option `which` (2 is the seed search), and whether it
    /// narrows or reorders.
    pub fn label(&self, which: usize) -> (String, bool) {
        match which {
            0 => (format!("Sort: {}", SORTS[self.sort]), self.sort != 0),
            1 => (
                format!("Result: {}", OUTCOMES[self.outcome]),
                self.outcome != 0,
            ),
            _ if self.search.is_empty() => ("Seed: any".to_string(), false),
            _ => (format!("Seed: {}", self.search), true),
        }
    }

    /// Type `c` into the seed search: capitals, and no more than a seed's length. A
    /// character that is not part of a seed is ignored.
    pub fn push_search(&mut self, c: char) {
        if is_seed_char(c) && self.search.len() < SEARCH_LEN {
            self.search.push(c.to_ascii_uppercase());
        }
    }

    /// Back to showing everything, newest first.
    pub fn clear(&mut self) {
        *self = HistoryView::default();
    }

    /// Keep what matches, in the chosen order.
    pub fn apply<'a>(&self, runs: &'a [RunSummary]) -> Vec<&'a RunSummary> {
        let plain = |s: &str| s.replace('-', "").to_ascii_uppercase();
        let wanted = plain(&self.search);
        let mut out: Vec<&RunSummary> = runs
            .iter()
            .filter(|r| match self.outcome {
                1 => r.won,
                2 => !r.won,
                _ => true,
            })
            .filter(|r| plain(&r.seed).contains(&wanted))
            .collect();
        match self.sort {
            0 => out.sort_by_key(|r| std::cmp::Reverse(r.id)),
            1 => out.sort_by_key(|r| r.id),
            2 => out.sort_by_key(|r| (std::cmp::Reverse(r.score), r.secs, r.id)),
            _ => out.sort_by_key(|r| (r.secs, std::cmp::Reverse(r.score), r.id)),
        }
        out
    }
}

/// `2026-12-18 10:02` (UTC) for seconds since the Unix epoch.
pub fn format_date(secs: i64) -> String {
    let days = secs.div_euclid(86_400);
    let rest = secs.rem_euclid(86_400);
    // Days since 1970-01-01 to a calendar date.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02}",
        rest / 3600,
        rest / 60 % 60
    )
}

mod detail;
pub use detail::{RunDetail, RunRow, deck_text, empty_text, position_text, run_detail, run_row};
mod log_text;
pub use log_text::{brief_lines, entry_line, log_lines};

#[cfg(test)]
mod tests;
