//! Where runs are kept, and what the session asks to have kept. No database here:
//! `gloam-tui` keeps them in SQLite; [`MemoryStorage`] keeps them in memory.

use crate::save::{LogBrief, RunLog, RunSummary, SAVE_VERSION, SavedRun};
use gloam_core::score::{RunRecord, ScoreEntry};
use std::collections::VecDeque;

/// Why something could not be kept or read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StorageError(pub String);

impl std::fmt::Display for StorageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for StorageError {}

/// Keeps finished runs and the run in progress.
pub trait Storage {
    /// Keep a finished run; its id.
    fn record(&mut self, run: &RunRecord) -> Result<i64, StorageError>;
    /// Keep the run in progress, replacing any earlier one.
    fn save_run(&mut self, saved: &SavedRun) -> Result<(), StorageError>;
    /// The run in progress, if there is one that this version can read.
    fn load_run(&self) -> Result<Option<SavedRun>, StorageError>;
    /// Forget the run in progress (it ended or was abandoned).
    fn clear_run(&mut self) -> Result<(), StorageError>;
    /// The best `n` runs, highest score first (faster first on a tie).
    fn best(&self, n: usize) -> Result<Vec<ScoreEntry>, StorageError>;
    /// Every finished run, newest first.
    fn runs(&self) -> Result<Vec<RunSummary>, StorageError>;
    /// How many runs are kept.
    fn count(&self) -> Result<i64, StorageError>;
    /// The whole log of finished run `id`, if it was kept (a run from before logs, or one
    /// whose log was let go of to make room, has none).
    fn run_log(&self, id: i64) -> Result<Option<RunLog>, StorageError>;
}

/// A thing the session wants done to the storage.
// A saved run is big, but effects are few and short-lived: no box in the way.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Debug)]
pub enum Effect {
    /// Keep this as the run in progress.
    SaveRun(SavedRun),
    /// There is no run in progress any more.
    ClearRun,
    /// Keep a finished run.
    Record(RunRecord),
    /// The run history is wanted: read the runs.
    LoadHistory,
}

/// How many finished runs that could not be kept are held for another try. Past this the
/// oldest is let go (and said so), so a store that never works cannot grow memory.
pub const MAX_PENDING: usize = 20;
/// How many times a finished run is tried in all before it is given up.
pub const MAX_TRIES: u8 = 10;

/// What was last written as the run in progress, so an unchanged one is not written again,
/// and what could not be kept yet.
#[derive(Clone, Debug, Default)]
pub struct Kept {
    /// The run in progress as last written.
    state: Option<String>,
    /// Finished runs the store refused, oldest first, with how many tries each had.
    pending: VecDeque<(RunRecord, u8)>,
    /// The saved run could not be cleared: try again.
    clear_pending: bool,
    /// The error text last handed out, so the same one is not shown again and again.
    reported: Option<String>,
}

impl Kept {
    /// Forget what was written: the next save is written whatever it holds.
    pub fn forget(&mut self) {
        self.state = None;
    }

    /// How many finished runs are still waiting to be kept.
    pub fn pending(&self) -> usize {
        self.pending.len()
    }
}

/// What came of [`keep_effects`].
#[derive(Clone, Debug, Default)]
pub struct Done {
    /// The runs, when the history was asked for and could be read. `None` otherwise, so a
    /// failed read leaves the history as it was.
    pub history: Option<Vec<RunSummary>>,
    /// The last thing that went wrong, unless it is the one reported before.
    pub error: Option<String>,
}

/// Do `effects` in order against `storage`. The runs are returned when the history was
/// asked for (none, if they cannot be read). A failure is never an interruption: the
/// next save tries again.
pub fn run_effects(storage: &mut dyn Storage, effects: Vec<Effect>) -> Option<Vec<RunSummary>> {
    run_effects_kept(storage, effects, &mut Kept::default())
}

/// [`run_effects`] that skips a save of the run in progress when it holds what was
/// written last time (`kept` says what that was).
pub fn run_effects_kept(
    storage: &mut dyn Storage,
    effects: Vec<Effect>,
    kept: &mut Kept,
) -> Option<Vec<RunSummary>> {
    keep_effects(storage, effects, kept).history
}

/// Try a finished run; if the store refuses, hold it for later (within the limits).
fn keep_record(
    storage: &mut dyn Storage,
    kept: &mut Kept,
    record: RunRecord,
    tries: u8,
    error: &mut Option<String>,
    dropped: &mut Option<String>,
) {
    let Err(e) = storage.record(&record) else {
        return;
    };
    let tries = tries + 1;
    if tries >= MAX_TRIES {
        *dropped = Some(format!(
            "a finished run was given up after {tries} tries: {e}"
        ));
        return;
    }
    *error = Some(e.to_string());
    if kept.pending.len() >= MAX_PENDING {
        kept.pending.pop_front();
        *dropped = Some(format!(
            "too many unsaved runs, the oldest was dropped: {e}"
        ));
    }
    kept.pending.push_back((record, tries));
}

/// Do `effects` in order against `storage`, after trying again what failed before (the
/// finished runs first, in the order they came, then the clearing of the saved run). With
/// no effects nothing is tried, so a caller may call this every frame.
pub fn keep_effects(storage: &mut dyn Storage, effects: Vec<Effect>, kept: &mut Kept) -> Done {
    if effects.is_empty() {
        return Done::default();
    }
    let mut history = None;
    let mut error: Option<String> = None;
    // A run lost for good is worth more to say than a plain failure.
    let mut dropped: Option<String> = None;
    for (record, tries) in std::mem::take(&mut kept.pending) {
        keep_record(storage, kept, record, tries, &mut error, &mut dropped);
    }
    if kept.clear_pending {
        match storage.clear_run() {
            Ok(()) => {
                kept.clear_pending = false;
                kept.state = None;
            }
            Err(e) => error = Some(e.to_string()),
        }
    }
    for effect in effects {
        match effect {
            Effect::Record(record) => {
                keep_record(storage, kept, record, 0, &mut error, &mut dropped)
            }
            Effect::SaveRun(saved) => {
                let state = serde_json::to_string(&saved.run).ok();
                if state != kept.state {
                    match storage.save_run(&saved) {
                        Ok(()) => {
                            kept.state = state;
                            // A newer save stands in for the clearing.
                            kept.clear_pending = false;
                        }
                        Err(e) => error = Some(e.to_string()),
                    }
                }
            }
            Effect::ClearRun => match storage.clear_run() {
                Ok(()) => {
                    kept.state = None;
                    kept.clear_pending = false;
                }
                Err(e) => {
                    kept.clear_pending = true;
                    error = Some(e.to_string());
                }
            },
            Effect::LoadHistory => match storage.runs() {
                Ok(rows) => history = Some(rows),
                Err(e) => error = Some(e.to_string()),
            },
        }
    }
    error = dropped.or(error);
    // The same text is said once; a clean call lets it be said again.
    if error.is_some() && error == kept.reported {
        error = None;
    } else {
        kept.reported = error.clone();
    }
    Done { history, error }
}

/// A [`Storage`] that keeps everything in memory.
#[derive(Clone, Debug, Default)]
pub struct MemoryStorage {
    saved: Option<SavedRun>,
    /// Finished runs, oldest first, with their ids.
    records: Vec<(i64, RunRecord)>,
}

impl MemoryStorage {
    pub fn new() -> MemoryStorage {
        MemoryStorage::default()
    }
}

impl Storage for MemoryStorage {
    fn record(&mut self, run: &RunRecord) -> Result<i64, StorageError> {
        let id = self.records.len() as i64 + 1;
        self.records.push((id, run.clone()));
        Ok(id)
    }

    fn save_run(&mut self, saved: &SavedRun) -> Result<(), StorageError> {
        self.saved = Some(saved.clone());
        Ok(())
    }

    fn load_run(&self) -> Result<Option<SavedRun>, StorageError> {
        Ok(self
            .saved
            .clone()
            .filter(|saved| saved.version == SAVE_VERSION))
    }

    fn clear_run(&mut self) -> Result<(), StorageError> {
        self.saved = None;
        Ok(())
    }

    fn best(&self, n: usize) -> Result<Vec<ScoreEntry>, StorageError> {
        let mut rows: Vec<(i64, &ScoreEntry)> =
            self.records.iter().map(|(id, r)| (*id, &r.entry)).collect();
        rows.sort_by_key(|(id, e)| (std::cmp::Reverse(e.score), e.secs, *id));
        Ok(rows.into_iter().take(n).map(|(_, e)| e.clone()).collect())
    }

    fn runs(&self) -> Result<Vec<RunSummary>, StorageError> {
        Ok(self
            .records
            .iter()
            .rev()
            .map(|(id, r)| RunSummary {
                id: *id,
                finished_at: 0,
                seed: r.entry.seed.clone(),
                won: r.entry.won,
                score: r.entry.score,
                secs: r.entry.secs,
                act: r.act,
                rooms: r.stats.rooms,
                enemies: r.stats.enemies,
                elites: r.stats.elites,
                bosses: r.stats.bosses,
                hp: r.hp,
                max_hp: r.max_hp,
                gold: r.gold,
                mode: r.mode,
                lines: r
                    .score
                    .lines
                    .iter()
                    .map(|l| (l.label.to_string(), l.detail.clone(), l.points))
                    .collect(),
                deck: r
                    .deck
                    .iter()
                    .map(|(_, name, up)| (name.clone(), *up))
                    .collect(),
                relics: r.relics.clone(),
                log: LogBrief::of(&r.log, r.replayable),
                rules: r.rules.clone(),
                rules_rev: r.rules_rev,
            })
            .map(RunSummary::for_this_build)
            .collect())
    }

    fn count(&self) -> Result<i64, StorageError> {
        Ok(self.records.len() as i64)
    }

    fn run_log(&self, id: i64) -> Result<Option<RunLog>, StorageError> {
        Ok(self
            .records
            .iter()
            .find(|(i, r)| *i == id && !r.log.is_empty())
            .map(|(_, r)| RunLog {
                character: r.character,
                entries: r.log.clone(),
                rules: r.rules.clone(),
                rules_rev: r.rules_rev,
            }))
    }
}
