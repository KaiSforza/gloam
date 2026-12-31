//! What is written down about a run: the saved run in progress and the summary of a
//! finished one. No database here; `gloam-tui`'s store keeps them.

use gloam_core::card::CardRef;
use gloam_core::character::Character;
use gloam_core::run::{LogEntry, Run, RunMode, summarize};
use serde::{Deserialize, Serialize};

/// The layout of a saved run. Raise it whenever the run's data changes in a
/// way an older save can't be read as; such saves are then left behind.
///
/// 8: `Run::rolls` (R9, the intended reseed); a version 7 run would roll differently.
pub const SAVE_VERSION: u32 = 8;

/// The run being played, as it is kept between sessions.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SavedRun {
    /// [`SAVE_VERSION`] when it was written.
    pub version: u32,
    pub run: Run,
    /// Seconds are counted from this, so time away doesn't count.
    pub run_ms: u64,
}

impl SavedRun {
    pub fn new(run: Run, run_ms: u64) -> SavedRun {
        SavedRun {
            version: SAVE_VERSION,
            run,
            run_ms,
        }
    }

    /// `self` if its run is sound ([`Run::validate`]); a save that is not counts as one that
    /// cannot be read, so both stores treat the two alike.
    pub fn checked(self) -> Result<SavedRun, String> {
        self.run.validate().map(|()| self)
    }

    /// The saved run in `text`, or why it cannot be used: damaged, of another layout (the
    /// version is read first, so that is told apart from damage without trying to understand
    /// it), or refused by [`Run::validate`]. Both stores read through this and keep the
    /// reason beside the copy they make of a save they set aside.
    pub fn read(text: &str) -> Result<SavedRun, String> {
        SavedRun::read_typed(text).map_err(|why| why.to_string())
    }

    /// As [`SavedRun::read`], with the reason as a [`Refusal`], so that a save of another
    /// layout can be told apart from a damaged one.
    pub fn read_typed(text: &str) -> Result<SavedRun, Refusal> {
        let value = serde_json::from_str::<serde_json::Value>(text)
            .map_err(|e| Refusal::Damaged(format!("not readable: {e}")))?;
        match value.get("version").and_then(|v| v.as_u64()) {
            Some(v) if v == SAVE_VERSION as u64 => {}
            other => return Err(Refusal::OtherVersion(other)),
        }
        serde_json::from_value::<SavedRun>(value)
            .map_err(|e| Refusal::Damaged(format!("not a saved run: {e}")))?
            .checked()
            .map_err(|e| Refusal::Damaged(format!("refused: {e}")))
    }
}

/// Why a saved run cannot be used.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Written under another [`SAVE_VERSION`] (`None`: it names none). Not damage: the
    /// player is told, and the text is still copied aside before it is replaced.
    OtherVersion(Option<u64>),
    /// Damaged, not a saved run, or refused by [`Run::validate`]. Left silent.
    Damaged(String),
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Refusal::OtherVersion(v) => {
                write!(f, "save version {v:?}, this reads {SAVE_VERSION}")
            }
            Refusal::Damaged(why) => f.write_str(why),
        }
    }
}

/// The one line shown at startup when a saved run was left behind because it is of another
/// save version.
pub const OLD_RUN_NOTICE: &str = "An unfinished run from an older version could not be continued.";

/// A finished run as read back from the database, for the run history.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunSummary {
    pub id: i64,
    /// Seconds since the Unix epoch.
    #[serde(default)]
    pub finished_at: i64,
    pub seed: String,
    #[serde(default)]
    pub won: bool,
    #[serde(default)]
    pub score: i64,
    #[serde(default)]
    pub secs: u64,
    #[serde(default)]
    pub act: u32,
    #[serde(default)]
    pub rooms: u32,
    #[serde(default)]
    pub enemies: u32,
    #[serde(default)]
    pub elites: u32,
    #[serde(default)]
    pub bosses: u32,
    #[serde(default)]
    pub hp: i32,
    #[serde(default)]
    pub max_hp: i32,
    #[serde(default)]
    pub gold: i32,
    /// How the run was played.
    #[serde(default)]
    pub mode: RunMode,
    /// The score breakdown: label, detail, points.
    #[serde(default)]
    pub lines: Vec<(String, String, i64)>,
    /// The final deck: card name, upgraded.
    #[serde(default)]
    pub deck: Vec<(String, bool)>,
    #[serde(default)]
    pub relics: Vec<String>,
    /// What the run's log holds. Runs kept before logs existed have none (`entries` is 0).
    #[serde(default)]
    pub log: LogBrief,
    /// The build the run was recorded by (`gloam_core::RULES_VERSION`); empty when unknown.
    #[serde(default)]
    pub rules: String,
    /// The rules its log was recorded under (`gloam_core::RULES_REV`); 0 when unknown (an
    /// old run, which counts as rev 1).
    #[serde(default)]
    pub rules_rev: u32,
}

impl RunSummary {
    /// `self` with `log.replayable` judged for this build: a log recorded under other rules
    /// is not replayable, however whole it is. Storages apply this when they read.
    pub fn for_this_build(mut self) -> RunSummary {
        self.log.replayable &= gloam_core::replayable_under_this_build(self.rules_rev);
        self
    }
}

/// How many of the most played cards a [`LogBrief`] names.
pub const BRIEF_TOP_CARDS: usize = 3;

/// A run's log in a few numbers, kept with its summary so the history list needs not load
/// the log itself (see [`RunLog`] and `Storage::run_log`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct LogBrief {
    /// How many entries the log has: 0 for a run with no log.
    pub entries: usize,
    pub fights: u32,
    pub turns: u32,
    pub cards_played: u32,
    /// The cards played most, with how many times: name, count.
    pub top_cards: Vec<(String, u32)>,
    /// The log can be played back from the seed. False when it is not kept (an old run, or
    /// one whose log the browser let go of to make room).
    pub replayable: bool,
    /// The whole log is kept and `Storage::run_log` has it.
    pub kept: bool,
    /// How big the kept log is where the store counts its room (the browser's text, in
    /// bytes); 0 if it does not say.
    pub bytes: usize,
}

impl LogBrief {
    /// The numbers of `log`; `replayable` says whether it covers the run.
    pub fn of(log: &[LogEntry], replayable: bool) -> LogBrief {
        let s = summarize(log, BRIEF_TOP_CARDS);
        LogBrief {
            entries: s.entries,
            fights: s.fights,
            turns: s.turns,
            cards_played: s.cards_played,
            top_cards: s
                .top_cards
                .into_iter()
                .map(|(id, n)| (CardRef::new(id).def().display_name(), n))
                .collect(),
            replayable: replayable && !log.is_empty(),
            kept: !log.is_empty(),
            bytes: 0,
        }
    }

    /// The log is no longer kept (only its numbers are), so it can't be played back.
    pub fn forgotten(&self) -> LogBrief {
        LogBrief {
            replayable: false,
            kept: false,
            bytes: 0,
            ..self.clone()
        }
    }
}

/// A finished run's whole log, as `Storage::run_log` gives it back: what a replay needs
/// besides the seed and the mode (which are in the [`RunSummary`]).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunLog {
    pub character: Character,
    pub entries: Vec<LogEntry>,
    /// The build that recorded it; empty when unknown.
    #[serde(default)]
    pub rules: String,
    /// The rules it was recorded under; 0 when unknown (counts as rev 1).
    #[serde(default)]
    pub rules_rev: u32,
}
