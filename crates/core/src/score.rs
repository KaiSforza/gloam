//! Ending a run and scoring it.
//!
//! A run is won by beating [`BOSSES_TO_WIN`] bosses. The score is a plain sum
//! of a few things, plus small bonuses for how the run was played ([`bonus_rules`]), so the
//! breakdown can be shown line by line. Time is wall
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

// ---- bonuses: moderate extras on top of the base score ----------------------------------

/// A fight won without losing any HP: a plain fight, an elite, a boss.
pub const POINTS_CLEAN_FIGHT: i64 = 2;
pub const POINTS_CLEAN_ELITE: i64 = 15;
pub const POINTS_CLEAN_BOSS: i64 = 40;
/// A fight won by this turn (it counts from 1) is a swift one.
pub const SWIFT_TURNS: u32 = 3;
pub const POINTS_PER_SWIFT_WIN: i64 = 2;
/// A fight won with this share of max HP left (in percent) or less, after losing some.
pub const CLOSE_SHAVE_PERCENT: i32 = 20;
pub const POINTS_PER_CLOSE_SHAVE: i64 = 5;
pub const CLOSE_SHAVE_CAP: u32 = 6;
/// Incense burned, in a fight or out of one.
pub const POINTS_PER_INCENSE: i64 = 4;
pub const INCENSE_CAP: u32 = 8;
/// Relics found on the way (the one you start with does not count).
pub const POINTS_PER_RELIC: i64 = 5;
pub const RELIC_CAP: u32 = 10;
/// Cards removed from the deck, by a shop, an event or the Quick shop.
pub const POINTS_PER_PRUNE: i64 = 6;
pub const PRUNE_CAP: u32 = 5;
/// Gold spent at shops: a point for every this much, up to the cap.
pub const GOLD_PER_SPENDING_POINT: u32 = 20;
pub const SPENDING_CAP: i64 = 40;
/// The most damage dealt in one turn: a point for every [`DAMAGE_PER_HEAVY_POINT`] above
/// the floor, up to the cap.
pub const HEAVY_TURN_FLOOR: u32 = 20;
pub const DAMAGE_PER_HEAVY_POINT: u32 = 4;
pub const HEAVY_TURN_CAP: i64 = 30;
/// The most cards played in one turn: points for each one above the floor, up to the cap.
pub const COMBO_FLOOR: u32 = 4;
pub const POINTS_PER_COMBO_CARD: i64 = 3;
pub const COMBO_CAP: i64 = 30;

/// What a run has done so far. Saves from before the bonuses lack their counters: they read
/// as nothing done.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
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
    /// Plain fights won ending no lower in HP than they began.
    pub clean_fights: u32,
    /// Elite fights won without losing HP.
    pub clean_elites: u32,
    /// Boss fights won without losing HP.
    pub clean_bosses: u32,
    /// Fights won by turn [`SWIFT_TURNS`].
    pub swift_wins: u32,
    /// Fights won on [`CLOSE_SHAVE_PERCENT`] of max HP or less, after losing HP.
    pub close_shaves: u32,
    /// Incense burned.
    pub incense_used: u32,
    /// Relics picked up, not counting the starting one.
    pub relics_found: u32,
    /// Cards removed from the deck.
    pub pruned: u32,
    /// The most damage dealt to enemies in one turn.
    pub best_turn_damage: u32,
    /// The most cards played in one turn.
    pub best_turn_cards: u32,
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

/// Score a run that is won with `bosses_to_win` bosses.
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
    lines.extend(bonus_lines(stats));
    let total = lines.iter().map(|l| l.points).sum();
    Score { lines, total }
}

/// Points for flawless fights.
pub fn clean_bonus(stats: &RunStats) -> i64 {
    stats.clean_fights as i64 * POINTS_CLEAN_FIGHT
        + stats.clean_elites as i64 * POINTS_CLEAN_ELITE
        + stats.clean_bosses as i64 * POINTS_CLEAN_BOSS
}

/// Points for the most damage dealt in one turn.
pub fn heavy_turn_bonus(best: u32) -> i64 {
    ((best.saturating_sub(HEAVY_TURN_FLOOR) / DAMAGE_PER_HEAVY_POINT) as i64).min(HEAVY_TURN_CAP)
}

/// Points for the most cards played in one turn.
pub fn combo_bonus(best: u32) -> i64 {
    (best.saturating_sub(COMBO_FLOOR) as i64 * POINTS_PER_COMBO_CARD).min(COMBO_CAP)
}

/// Points for gold spent at shops.
pub fn spending_bonus(spent: u32) -> i64 {
    ((spent / GOLD_PER_SPENDING_POINT) as i64).min(SPENDING_CAP)
}

/// The bonus rows a run has earned, in the order of [`bonus_rules`]. A bonus nothing was
/// earned for has no row.
fn bonus_lines(stats: &RunStats) -> Vec<ScoreLine> {
    let capped = |n: u32, cap: u32, each: i64| n.min(cap) as i64 * each;
    let plural = |n: u32, one: &str, many: &str| format!("{n} {}", if n == 1 { one } else { many });
    let mut lines = Vec::new();
    let mut add = |label: &'static str, detail: String, points: i64| {
        if points > 0 {
            lines.push(ScoreLine {
                label,
                detail,
                points,
            });
        }
    };
    add(
        "Flawless fights",
        format!(
            "{}, {}, {}",
            plural(stats.clean_fights, "fight", "fights"),
            plural(stats.clean_elites, "elite", "elites"),
            plural(stats.clean_bosses, "boss", "bosses"),
        ),
        clean_bonus(stats),
    );
    add(
        "Swift victories",
        format!("{} x {POINTS_PER_SWIFT_WIN}", stats.swift_wins),
        stats.swift_wins as i64 * POINTS_PER_SWIFT_WIN,
    );
    add(
        "Close shaves",
        format!(
            "{} x {POINTS_PER_CLOSE_SHAVE}",
            stats.close_shaves.min(CLOSE_SHAVE_CAP)
        ),
        capped(stats.close_shaves, CLOSE_SHAVE_CAP, POINTS_PER_CLOSE_SHAVE),
    );
    add(
        "Incense burned",
        format!(
            "{} x {POINTS_PER_INCENSE}",
            stats.incense_used.min(INCENSE_CAP)
        ),
        capped(stats.incense_used, INCENSE_CAP, POINTS_PER_INCENSE),
    );
    add(
        "Relics found",
        format!("{} x {POINTS_PER_RELIC}", stats.relics_found.min(RELIC_CAP)),
        capped(stats.relics_found, RELIC_CAP, POINTS_PER_RELIC),
    );
    add(
        "Cards pruned",
        format!("{} x {POINTS_PER_PRUNE}", stats.pruned.min(PRUNE_CAP)),
        capped(stats.pruned, PRUNE_CAP, POINTS_PER_PRUNE),
    );
    add(
        "Gold spent",
        format!("{} gold", stats.spent),
        spending_bonus(stats.spent),
    );
    add(
        "Heavy turn",
        format!("{} damage", stats.best_turn_damage),
        heavy_turn_bonus(stats.best_turn_damage),
    );
    add(
        "Combo turn",
        format!("{} cards", stats.best_turn_cards),
        combo_bonus(stats.best_turn_cards),
    );
    lines
}

/// One bonus, described for a screen that lists what can be earned.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BonusRule {
    /// The label of the breakdown row it earns.
    pub label: &'static str,
    /// What earns it and how much, in one line, built from the constants above.
    pub rule: String,
}

/// Every bonus the score can add, in the order of the breakdown, with its rule.
pub fn bonus_rules() -> Vec<BonusRule> {
    let rule = |label, rule: String| BonusRule { label, rule };
    vec![
        rule(
            "Flawless fights",
            format!(
                "Win a fight without losing HP: {POINTS_CLEAN_FIGHT} points, an elite \
                 {POINTS_CLEAN_ELITE}, a boss {POINTS_CLEAN_BOSS}."
            ),
        ),
        rule(
            "Swift victories",
            format!("{POINTS_PER_SWIFT_WIN} points for each fight won by turn {SWIFT_TURNS}."),
        ),
        rule(
            "Close shaves",
            format!(
                "{POINTS_PER_CLOSE_SHAVE} points for each fight won on {CLOSE_SHAVE_PERCENT}% \
                 of max HP or less after taking a hit (up to {CLOSE_SHAVE_CAP})."
            ),
        ),
        rule(
            "Incense burned",
            format!("{POINTS_PER_INCENSE} points for each incense used (up to {INCENSE_CAP})."),
        ),
        rule(
            "Relics found",
            format!("{POINTS_PER_RELIC} points for each relic you pick up (up to {RELIC_CAP})."),
        ),
        rule(
            "Cards pruned",
            format!("{POINTS_PER_PRUNE} points for each card removed (up to {PRUNE_CAP})."),
        ),
        rule(
            "Gold spent",
            format!(
                "1 point for every {GOLD_PER_SPENDING_POINT} gold spent at shops (up to \
                 {SPENDING_CAP})."
            ),
        ),
        rule(
            "Heavy turn",
            format!(
                "1 point for every {DAMAGE_PER_HEAVY_POINT} damage dealt in your biggest turn \
                 past {HEAVY_TURN_FLOOR} (up to {HEAVY_TURN_CAP})."
            ),
        ),
        rule(
            "Combo turn",
            format!(
                "{POINTS_PER_COMBO_CARD} points for each card played in your longest turn past \
                 {COMBO_FLOOR} (up to {COMBO_CAP})."
            ),
        ),
    ]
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
    /// Who played it: a replay starts from the seed, the character and the mode.
    pub character: crate::character::Character,
    /// Every decision of the run, in order (see [`crate::run::LogEntry`]).
    pub log: Vec<crate::run::LogEntry>,
    /// The log covers the whole run, so it can be played back.
    pub replayable: bool,
    /// The build that made it ([`crate::RULES_VERSION`]); a label.
    pub rules: String,
    /// The rules the log was recorded under ([`crate::RULES_REV`]).
    pub rules_rev: u32,
}

/// The best `n` entries, highest score first.
pub fn best(mut entries: Vec<ScoreEntry>, n: usize) -> Vec<ScoreEntry> {
    entries.sort_by(|a, b| b.score.cmp(&a.score).then(a.secs.cmp(&b.secs)));
    entries.truncate(n);
    entries
}

#[cfg(test)]
mod tests;
