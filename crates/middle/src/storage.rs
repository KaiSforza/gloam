//! Where runs are kept, and what the session asks to have kept. No database here:
//! `gloam-tui` keeps them in SQLite; [`MemoryStorage`] keeps them in memory.

use crate::save::{LogBrief, RunLog, RunSummary, SAVE_VERSION, SavedRun};
use gloam_core::score::{RunRecord, ScoreEntry};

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

/// What was last written as the run in progress, so an unchanged one is not written again.
#[derive(Clone, Debug, Default)]
pub struct Kept(Option<String>);

impl Kept {
    /// Forget it: the next save is written whatever it holds.
    pub fn forget(&mut self) {
        self.0 = None;
    }
}

/// Do `effects` in order against `storage`. The runs are returned when the history was
/// asked for (none, if they cannot be read). A failure is never an interruption: it is
/// ignored, and the next save tries again.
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
    let mut history = None;
    for effect in effects {
        match effect {
            Effect::Record(record) => {
                let _ = storage.record(&record);
            }
            Effect::SaveRun(saved) => {
                let state = serde_json::to_string(&saved.run).ok();
                if state != kept.0 && storage.save_run(&saved).is_ok() {
                    kept.0 = state;
                }
            }
            Effect::ClearRun => {
                if storage.clear_run().is_ok() {
                    kept.0 = None;
                }
            }
            Effect::LoadHistory => history = Some(storage.runs().unwrap_or_default()),
        }
    }
    history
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
            })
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
            }))
    }
}
