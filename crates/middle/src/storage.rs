//! Where runs are kept, and what the session asks to have kept. No database here:
//! `gloam-tui` keeps them in SQLite; [`MemoryStorage`] keeps them in memory.

use crate::json_storage::summarize;
use crate::save::{RunLog, RunSummary, SAVE_VERSION, SavedRun};
use crate::session::Session;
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
    /// A run in progress is kept but was written under another save version, so
    /// [`Storage::load_run`] leaves it behind. (Damage does not count: that stays silent.)
    fn run_from_other_version(&self) -> Result<bool, StorageError> {
        Ok(false)
    }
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
/// How many timed retries a finished run gets before it is given up (about three minutes).
pub const MAX_TRIES: u8 = 60;
/// How long to wait between tries of what failed, in milliseconds of time the caller
/// reports with [`Kept::tick`]. Input events do not count: only time does.
pub const RETRY_MS: u64 = 3_000;
/// How long a failure that goes on is left alone before it is shown in the notice again,
/// once the notice is gone (the player dismissed it).
pub const RENOTICE_MS: u64 = 30_000;

/// What was last written as the run in progress, so an unchanged one is not written again,
/// and what could not be kept yet.
#[derive(Clone, Debug, Default)]
pub struct Kept {
    /// The run in progress as last written.
    state: Option<String>,
    /// Finished runs the store refused, oldest first, with how many retries each had.
    pending: VecDeque<(RunRecord, u8)>,
    /// The saved run could not be cleared: try again.
    clear_pending: bool,
    /// The last save of the run in progress failed: it is asked for again once the retry
    /// time has passed (not on every key press).
    save_failed: bool,
    /// The error text last handed out, so the same one is not shown again and again.
    reported: Option<String>,
    /// What the last attempt failed with, while something is still not kept.
    failure: Option<String>,
    /// Finished runs given up or dropped for good.
    lost: usize,
    /// Milliseconds since the last retry (or the last failure).
    since_retry: u64,
    /// Milliseconds since a failure was last put in the notice.
    since_notice: u64,
}

impl Kept {
    /// Forget what was written: the next save is written whatever it holds.
    pub fn forget(&mut self) {
        self.state = None;
    }

    /// Let `dt_ms` of time pass: what failed is tried again once [`RETRY_MS`] has.
    pub fn tick(&mut self, dt_ms: u64) {
        self.since_retry = self.since_retry.saturating_add(dt_ms);
        self.since_notice = self.since_notice.saturating_add(dt_ms);
    }

    /// Try what failed again at the next call, whatever the time (on the way out).
    pub fn retry_now(&mut self) {
        self.since_retry = RETRY_MS;
    }

    /// How many finished runs are still waiting to be kept.
    pub fn pending(&self) -> usize {
        self.pending.len()
    }

    /// How many finished runs were given up or dropped, and are gone.
    pub fn lost(&self) -> usize {
        self.lost
    }

    /// What the last attempt failed with, if something is still not kept.
    pub fn failure(&self) -> Option<&str> {
        self.failure.as_deref()
    }

    /// What to tell the player on the way out, one line each (none if all is kept).
    pub fn report(&self) -> Vec<String> {
        let mut lines = Vec::new();
        if self.lost > 0 {
            lines.push(format!("{} finished run(s) were lost.", self.lost));
        }
        if !self.pending.is_empty() {
            lines.push(format!(
                "{} finished run(s) could not be saved.",
                self.pending.len()
            ));
        }
        if let Some(e) = &self.failure {
            lines.push(format!("the last save failed: {e}"));
        }
        lines
    }

    fn retry_due(&self) -> bool {
        (!self.pending.is_empty() || self.clear_pending) && self.since_retry >= RETRY_MS
    }

    fn save_retry_due(&self) -> bool {
        self.save_failed && self.since_retry >= RETRY_MS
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
/// asked for (none, if they cannot be read). A failure is never an interruption: it is
/// tried again later.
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

/// Try a finished run; if the store refuses, hold it for later (within the limits). True
/// when it was kept.
fn keep_record(
    storage: &mut dyn Storage,
    kept: &mut Kept,
    record: RunRecord,
    tries: u8,
    error: &mut Option<String>,
    dropped: &mut Option<String>,
) -> bool {
    let Err(e) = storage.record(&record) else {
        return true;
    };
    kept.since_retry = 0;
    *error = Some(e.to_string());
    if tries >= MAX_TRIES {
        kept.lost += 1;
        *dropped = Some(format!(
            "a finished run was given up after {tries} retries: {e}"
        ));
        return false;
    }
    if kept.pending.len() >= MAX_PENDING {
        kept.pending.pop_front();
        kept.lost += 1;
        *dropped = Some(format!(
            "too many unsaved runs, the oldest was dropped: {e}"
        ));
    }
    // (`tries` is 0 for a fresh record: the count starts when the timer retries it.)
    kept.pending.push_back((record, tries));
    false
}

/// Do `effects` in order against `storage`. What failed before is tried again (the finished
/// runs first, in the order they came, then the clearing of the saved run) when
/// [`RETRY_MS`] of [`Kept::tick`] time has passed since the last try, and only then: a
/// key press does not count. With no effects and nothing due, nothing is done, so a caller
/// may call this every frame.
pub fn keep_effects(storage: &mut dyn Storage, effects: Vec<Effect>, kept: &mut Kept) -> Done {
    let due = kept.retry_due();
    if effects.is_empty() && !due {
        return Done::default();
    }
    let mut history = None;
    let mut error: Option<String> = None;
    // A failed read loses nothing: it is said, but is not a save that failed.
    let mut read_error: Option<String> = None;
    // A run lost for good is worth more to say than a plain failure.
    let mut dropped: Option<String> = None;
    if due {
        kept.since_retry = 0;
        // A round ends at the first failure: a store that refuses (or blocks) is asked once,
        // not once per record. The rest wait in their order, their tries not spent.
        let mut waiting = std::mem::take(&mut kept.pending).into_iter();
        let mut stopped = false;
        for (record, tries) in waiting.by_ref() {
            if !keep_record(storage, kept, record, tries + 1, &mut error, &mut dropped) {
                stopped = true;
                break;
            }
        }
        kept.pending.extend(waiting);
        if kept.clear_pending && !stopped {
            match storage.clear_run() {
                Ok(()) => {
                    kept.clear_pending = false;
                    kept.state = None;
                }
                Err(e) => error = Some(e.to_string()),
            }
        }
    }
    for effect in effects {
        match effect {
            Effect::Record(record) => {
                keep_record(storage, kept, record, 0, &mut error, &mut dropped);
            }
            Effect::SaveRun(saved) => {
                let state = serde_json::to_string(&saved.run).ok();
                if state != kept.state {
                    match storage.save_run(&saved) {
                        Ok(()) => {
                            kept.state = state;
                            kept.save_failed = false;
                            // A newer save stands in for the clearing.
                            kept.clear_pending = false;
                        }
                        Err(e) => {
                            kept.save_failed = true;
                            kept.since_retry = 0;
                            error = Some(e.to_string());
                        }
                    }
                }
            }
            Effect::ClearRun => match storage.clear_run() {
                Ok(()) => {
                    kept.state = None;
                    kept.save_failed = false;
                    kept.clear_pending = false;
                }
                Err(e) => {
                    kept.clear_pending = true;
                    error = Some(e.to_string());
                }
            },
            Effect::LoadHistory => match storage.runs() {
                Ok(rows) => history = Some(rows),
                Err(e) => read_error = Some(e.to_string()),
            },
        }
    }
    error = dropped.or(error);
    // What is said at exit: the failure stays while something is still not kept.
    if error.is_some() {
        kept.failure = error.clone();
    } else if kept.pending.is_empty() && !kept.clear_pending {
        kept.failure = None;
    }
    error = error.or(read_error);
    // The same text is said once; a clean call lets it be said again.
    if error.is_some() && error == kept.reported {
        error = None;
    } else {
        kept.reported = error.clone();
    }
    Done { history, error }
}

/// [`keep_effects`] for what `session` has asked to have kept since last time, then the
/// history it was given back and the failure in its notice line: when it is new, and again
/// (once the notice is gone) every [`RENOTICE_MS`] while it goes on. With no `storage`
/// nothing is kept, and an asked-for history is empty. A failure never interrupts the game.
pub fn keep_session(session: &mut Session, storage: Option<&mut dyn Storage>, kept: &mut Kept) {
    // A save that failed is asked for again on the timer, whatever the player did since.
    if storage.is_some() && kept.save_retry_due() {
        session.queue_save();
        if session.pending_save().is_none() {
            // At the menu the run that waits there is the one to keep.
            session.queue_resume_save();
        }
        if session.pending_save().is_none() {
            kept.save_failed = false; // nothing is in progress: nothing to save
        }
    }
    let effects = session.take_effects();
    let done = match storage {
        Some(s) => keep_effects(s, effects, kept),
        None => Done {
            history: effects
                .iter()
                .any(|e| matches!(e, Effect::LoadHistory))
                .then(Vec::new),
            error: None,
        },
    };
    if let Some(rows) = done.history {
        session.set_history(rows);
    }
    let again = match (&done.error, &kept.failure) {
        (None, Some(f)) if session.notice.is_none() && kept.since_notice >= RENOTICE_MS => {
            Some(f.clone())
        }
        _ => None,
    };
    if let Some(error) = done.error.or(again) {
        session.note_storage_error(&error);
        kept.since_notice = 0;
    }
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

    fn run_from_other_version(&self) -> Result<bool, StorageError> {
        Ok(self
            .saved
            .as_ref()
            .is_some_and(|s| s.version != SAVE_VERSION))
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
            .map(|(id, r)| RunSummary::for_this_build(summarize(*id, 0, r)))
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
