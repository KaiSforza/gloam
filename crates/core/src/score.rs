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

/// Score a Normal run. `won` runs also earn the victory, HP-left and speed bonuses.
pub fn score(stats: &RunStats, won: bool, hp_left: i32, secs: u64) -> Score {
    score_for(stats, won, hp_left, secs, BOSSES_TO_WIN)
}

/// Score a run that is won with `bosses_to_win` bosses (fewer in Quick Play).
pub fn score_for(
    stats: &RunStats,
    won: bool,
    hp_left: i32,
    secs: u64,
    bosses_to_win: u32,
) -> Score {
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
            detail: format!(
                "{bosses_to_win} {} beaten",
                if bosses_to_win == 1 { "boss" } else { "bosses" }
            ),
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
    /// How the run was played. Not in the one-line text form (always Normal there).
    pub mode: crate::run::RunMode,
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
            mode: crate::run::RunMode::Normal,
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
    pub act: u32,
    pub hp: i32,
    pub max_hp: i32,
    pub gold: i32,
    /// The final deck: card id, display name, upgraded.
    pub deck: Vec<(String, String, bool)>,
    /// The relics held at the end, by name.
    pub relics: Vec<String>,
    pub history: Vec<HistoryEntry>,
    /// How the run was played.
    pub mode: crate::run::RunMode,
}

/// The best `n` entries, highest score first.
pub fn best(mut entries: Vec<ScoreEntry>, n: usize) -> Vec<ScoreEntry> {
    entries.sort_by(|a, b| b.score.cmp(&a.score).then(a.secs.cmp(&b.secs)));
    entries.truncate(n);
    entries
}

#[cfg(test)]
mod tests;
