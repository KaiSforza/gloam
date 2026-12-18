//! Filtering and sorting the run history.

use crate::store::RunSummary;

pub const SORTS: [&str; 4] = ["Newest", "Oldest", "Score", "Fastest"];
pub const OUTCOMES: [&str; 3] = ["All", "Won", "Died"];
pub const MODES: [&str; 3] = ["All", "Normal", "Endless"];

/// How the runs on show are narrowed and ordered.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HistoryView {
    /// Index into [`SORTS`].
    pub sort: usize,
    /// Index into [`OUTCOMES`].
    pub outcome: usize,
    /// Index into [`MODES`].
    pub mode: usize,
    /// Part of a seed, if set.
    pub search: String,
}

impl HistoryView {
    /// Step option `which` (0 sort, 1 outcome, 2 mode).
    pub fn cycle(&mut self, which: usize) {
        match which {
            0 => self.sort = (self.sort + 1) % SORTS.len(),
            1 => self.outcome = (self.outcome + 1) % OUTCOMES.len(),
            _ => self.mode = (self.mode + 1) % MODES.len(),
        }
    }

    /// The label for option `which` (3 is the seed search), and whether it
    /// narrows or reorders.
    pub fn label(&self, which: usize) -> (String, bool) {
        match which {
            0 => (format!("Sort: {}", SORTS[self.sort]), self.sort != 0),
            1 => (
                format!("Result: {}", OUTCOMES[self.outcome]),
                self.outcome != 0,
            ),
            2 => (format!("Mode: {}", MODES[self.mode]), self.mode != 0),
            _ if self.search.is_empty() => ("Seed: any".to_string(), false),
            _ => (format!("Seed: {}", self.search), true),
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
            .filter(|r| match self.mode {
                1 => !r.endless,
                2 => r.endless,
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

#[cfg(test)]
mod tests {
    use super::*;

    fn run(id: i64, seed: &str, won: bool, endless: bool, score: i64, secs: u64) -> RunSummary {
        RunSummary {
            id,
            finished_at: 0,
            seed: seed.to_string(),
            won,
            endless,
            score,
            secs,
            act: 1,
            rooms: 1,
            enemies: 0,
            elites: 0,
            bosses: 0,
            hp: 0,
            max_hp: 70,
            gold: 0,
            lines: Vec::new(),
            deck: Vec::new(),
            relics: Vec::new(),
        }
    }

    fn sample() -> Vec<RunSummary> {
        vec![
            run(1, "AAAA-1111", false, false, 50, 300),
            run(2, "BBBB-2222", true, false, 900, 1200),
            run(3, "AAAA-3333", true, true, 700, 600),
        ]
    }

    fn ids(v: &HistoryView, runs: &[RunSummary]) -> Vec<i64> {
        v.apply(runs).iter().map(|r| r.id).collect()
    }

    #[test]
    fn newest_first_by_default() {
        assert_eq!(ids(&HistoryView::default(), &sample()), vec![3, 2, 1]);
    }

    #[test]
    fn sorts_reorder() {
        let runs = sample();
        let mut v = HistoryView::default();
        v.cycle(0);
        assert_eq!(ids(&v, &runs), vec![1, 2, 3]);
        v.cycle(0);
        assert_eq!(ids(&v, &runs), vec![2, 3, 1]);
        v.cycle(0);
        assert_eq!(ids(&v, &runs), vec![1, 3, 2]);
    }

    #[test]
    fn filters_narrow() {
        let runs = sample();
        let mut v = HistoryView::default();
        v.cycle(1);
        assert_eq!(ids(&v, &runs), vec![3, 2]);
        v.cycle(1);
        assert_eq!(ids(&v, &runs), vec![1]);
        v.clear();
        v.cycle(2);
        assert_eq!(ids(&v, &runs), vec![2, 1]);
        v.cycle(2);
        assert_eq!(ids(&v, &runs), vec![3]);
    }

    #[test]
    fn the_seed_search_ignores_case_and_the_dash() {
        let runs = sample();
        let mut v = HistoryView {
            search: "aaaa".to_string(),
            ..HistoryView::default()
        };
        assert_eq!(ids(&v, &runs), vec![3, 1]);
        v.search = "A-1".to_string();
        assert_eq!(ids(&v, &runs), vec![1]);
        v.search = "zzz".to_string();
        assert!(ids(&v, &runs).is_empty());
    }

    #[test]
    fn labels_say_what_is_set() {
        let mut v = HistoryView::default();
        assert_eq!(v.label(1), ("Result: All".to_string(), false));
        v.cycle(1);
        assert_eq!(v.label(1), ("Result: Won".to_string(), true));
        assert_eq!(v.label(3), ("Seed: any".to_string(), false));
    }

    #[test]
    fn dates_are_calendar_dates() {
        assert_eq!(format_date(0), "1970-01-01 00:00");
        assert_eq!(
            format_date(951_782_400 + 3600 * 13 + 60 * 5),
            "2000-02-29 13:05"
        );
        assert_eq!(format_date(1_766_052_120), "2025-12-18 10:02");
    }
}
