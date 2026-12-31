//! What is written down about a run: the saved run in progress and the summary of a
//! finished one. No database here; `gloam-tui`'s store keeps them.

use gloam_core::run::{Run, RunMode};
use serde::{Deserialize, Serialize};

/// The layout of a saved run. Raise it whenever the run's data changes in a
/// way an older save can't be read as; such saves are then left behind.
pub const SAVE_VERSION: u32 = 7;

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
}

/// A finished run as read back from the database, for the run history.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunSummary {
    pub id: i64,
    /// Seconds since the Unix epoch.
    pub finished_at: i64,
    pub seed: String,
    pub won: bool,
    pub score: i64,
    pub secs: u64,
    pub act: u32,
    pub rooms: u32,
    pub enemies: u32,
    pub elites: u32,
    pub bosses: u32,
    pub hp: i32,
    pub max_hp: i32,
    pub gold: i32,
    /// How the run was played.
    pub mode: RunMode,
    /// The score breakdown: label, detail, points.
    pub lines: Vec<(String, String, i64)>,
    /// The final deck: card name, upgraded.
    pub deck: Vec<(String, bool)>,
    pub relics: Vec<String>,
}
