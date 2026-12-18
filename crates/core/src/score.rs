//! Ending a run and scoring it.
//!
//! A run is won by beating [`BOSSES_TO_WIN`] bosses. The score is a plain sum
//! of a few things, so the breakdown can be shown line by line. Time is wall
//! clock time and so is not known to the engine: whoever shows the score
//! passes it in.

use crate::history::HistoryEntry;

pub const BOSSES_TO_WIN: u32 = 3;

pub const POINTS_PER_ROOM: i64 = 10;
pub const POINTS_PER_ENEMY: i64 = 3;
pub const POINTS_PER_ELITE: i64 = 30;
pub const POINTS_PER_BOSS: i64 = 100;
pub const VICTORY_BONUS: i64 = 200;
pub const POINTS_PER_HP_LEFT: i64 = 1;
/// A won run earns up to this much for speed, losing a point every
/// [`SECONDS_PER_TIME_POINT`] seconds (so nothing after 100 minutes).
pub const TIME_BONUS_MAX: i64 = 200;
pub const SECONDS_PER_TIME_POINT: u64 = 30;

/// What a run has done so far.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct RunStats {
    /// Rooms entered: fights, elites, rests, shops and bosses.
    pub rooms: u32,
    /// Enemies killed, of any kind.
    pub enemies: u32,
    /// Elite fights won.
    pub elites: u32,
    /// Boss fights won.
    pub bosses: u32,
    /// Gold spent at shops: cards, relics and card removal.
    pub spent: u32,
}

/// One row of the breakdown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScoreLine {
    pub label: &'static str,
    /// How many of them (or a note such as the time), for display.
    pub detail: String,
    pub points: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Score {
    pub lines: Vec<ScoreLine>,
    pub total: i64,
}

/// The speed bonus for a won run that took `secs` seconds.
pub fn time_bonus(secs: u64) -> i64 {
    (TIME_BONUS_MAX - (secs / SECONDS_PER_TIME_POINT) as i64).max(0)
}

/// `mm:ss`, or `h:mm:ss` past an hour.
pub fn format_time(secs: u64) -> String {
    let (h, m, s) = (secs / 3600, secs / 60 % 60, secs % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

/// Score a run. `won` runs also earn the victory, HP-left and speed bonuses.
pub fn score(stats: &RunStats, won: bool, hp_left: i32, secs: u64) -> Score {
    let mut lines = vec![
        ScoreLine {
            label: "Rooms climbed",
            detail: format!("{} x {POINTS_PER_ROOM}", stats.rooms),
            points: stats.rooms as i64 * POINTS_PER_ROOM,
        },
        ScoreLine {
            label: "Enemies killed",
            detail: format!("{} x {POINTS_PER_ENEMY}", stats.enemies),
            points: stats.enemies as i64 * POINTS_PER_ENEMY,
        },
        ScoreLine {
            label: "Elites killed",
            detail: format!("{} x {POINTS_PER_ELITE}", stats.elites),
            points: stats.elites as i64 * POINTS_PER_ELITE,
        },
        ScoreLine {
            label: "Bosses killed",
            detail: format!("{} x {POINTS_PER_BOSS}", stats.bosses),
            points: stats.bosses as i64 * POINTS_PER_BOSS,
        },
    ];
    if won {
        lines.push(ScoreLine {
            label: "Victory",
            detail: format!("{BOSSES_TO_WIN} bosses beaten"),
            points: VICTORY_BONUS,
        });
        lines.push(ScoreLine {
            label: "HP left",
            detail: format!("{} x {POINTS_PER_HP_LEFT}", hp_left.max(0)),
            points: hp_left.max(0) as i64 * POINTS_PER_HP_LEFT,
        });
        lines.push(ScoreLine {
            label: "Speed",
            detail: format_time(secs),
            points: time_bonus(secs),
        });
    }
    let total = lines.iter().map(|l| l.points).sum();
    Score { lines, total }
}

/// A finished run, as kept in the high score list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScoreEntry {
    pub seed: String,
    pub won: bool,
    pub score: i64,
    pub secs: u64,
    pub bosses: u32,
    pub rooms: u32,
}

impl ScoreEntry {
    /// One tab-separated line.
    pub fn to_line(&self) -> String {
        format!(
            "{}\t{}\t{}\t{}\t{}\t{}",
            self.seed,
            if self.won { "won" } else { "lost" },
            self.score,
            self.secs,
            self.bosses,
            self.rooms
        )
    }

    /// The inverse of [`ScoreEntry::to_line`]; `None` for anything malformed.
    pub fn parse(line: &str) -> Option<ScoreEntry> {
        let mut f = line.split('\t');
        let seed = f.next()?.to_string();
        let won = match f.next()? {
            "won" => true,
            "lost" => false,
            _ => return None,
        };
        let entry = ScoreEntry {
            seed,
            won,
            score: f.next()?.parse().ok()?,
            secs: f.next()?.parse().ok()?,
            bosses: f.next()?.parse().ok()?,
            rooms: f.next()?.parse().ok()?,
        };
        f.next().is_none().then_some(entry)
    }
}

/// Everything worth keeping about a finished run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunRecord {
    pub entry: ScoreEntry,
    pub score: Score,
    pub stats: RunStats,
    /// The player kept going after winning.
    pub endless: bool,
    pub act: u32,
    pub hp: i32,
    pub max_hp: i32,
    pub gold: i32,
    /// The final deck: card id, display name, upgraded.
    pub deck: Vec<(String, String, bool)>,
    /// The relics held at the end, by name.
    pub relics: Vec<String>,
    pub history: Vec<HistoryEntry>,
}

/// The best `n` entries, highest score first.
pub fn best(mut entries: Vec<ScoreEntry>, n: usize) -> Vec<ScoreEntry> {
    entries.sort_by(|a, b| b.score.cmp(&a.score).then(a.secs.cmp(&b.secs)));
    entries.truncate(n);
    entries
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stats() -> RunStats {
        RunStats {
            rooms: 30,
            enemies: 60,
            elites: 4,
            bosses: 3,
            spent: 0,
        }
    }

    #[test]
    fn a_lost_run_scores_only_what_it_did() {
        let s = score(&stats(), false, 0, 9999);
        assert_eq!(s.lines.len(), 4);
        assert_eq!(s.total, 300 + 180 + 120 + 300);
    }

    #[test]
    fn a_won_run_adds_victory_hp_and_speed() {
        let s = score(&stats(), true, 40, 600);
        let by = |l: &str| s.lines.iter().find(|x| x.label == l).unwrap().points;
        assert_eq!(by("Victory"), VICTORY_BONUS);
        assert_eq!(by("HP left"), 40);
        assert_eq!(by("Speed"), TIME_BONUS_MAX - 20);
        assert_eq!(s.total, s.lines.iter().map(|l| l.points).sum::<i64>());
    }

    #[test]
    fn faster_is_better_and_slow_runs_earn_no_speed_bonus() {
        assert!(time_bonus(300) > time_bonus(1200));
        assert_eq!(time_bonus(0), TIME_BONUS_MAX);
        assert_eq!(time_bonus(100 * 60), 0);
        assert_eq!(time_bonus(10_000_000), 0);
    }

    #[test]
    fn more_of_everything_never_scores_less() {
        let base = score(&RunStats::default(), false, 0, 0).total;
        assert_eq!(base, 0);
        let more = RunStats {
            rooms: 1,
            ..RunStats::default()
        };
        assert!(score(&more, false, 0, 0).total > base);
    }

    #[test]
    fn times_are_formatted() {
        assert_eq!(format_time(65), "1:05");
        assert_eq!(format_time(3725), "1:02:05");
    }

    #[test]
    fn entries_round_trip_and_reject_junk() {
        let e = ScoreEntry {
            seed: "K7QM-X2PA".into(),
            won: true,
            score: 9001,
            secs: 1234,
            bosses: 3,
            rooms: 31,
        };
        assert_eq!(ScoreEntry::parse(&e.to_line()), Some(e));
        for junk in [
            "",
            "a\tb",
            "S\tmaybe\t1\t2\t3\t4",
            "S\twon\tx\t2\t3\t4",
            "S\twon\t1\t2\t3\t4\t5",
        ] {
            assert_eq!(ScoreEntry::parse(junk), None, "{junk:?}");
        }
    }

    #[test]
    fn the_best_list_is_sorted_and_trimmed() {
        let mk = |score, secs| ScoreEntry {
            seed: "S".into(),
            won: false,
            score,
            secs,
            bosses: 0,
            rooms: 0,
        };
        let top = best(vec![mk(5, 9), mk(50, 9), mk(50, 3), mk(7, 1)], 3);
        assert_eq!(
            top.iter().map(|e| (e.score, e.secs)).collect::<Vec<_>>(),
            vec![(50, 3), (50, 9), (7, 1)]
        );
    }
}
