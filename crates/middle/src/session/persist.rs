//! What the session wants kept: finished runs, the run in progress, the run history.
//! A caller takes these as [`Effect`]s and does them against a [`Storage`].

use super::{Mode, Screen, Session};
use crate::save::SavedRun;
use crate::storage::{Effect, Storage};
use gloam_core::score::{ScoreEntry, best};

/// What the caller should do about the saved run.
#[derive(Clone, Debug)]
pub enum SaveOp {
    /// Keep this as the run in progress.
    Write(Box<SavedRun>),
    /// There is no run in progress any more (it ended or was abandoned).
    Clear,
}

/// How many runs the best-scores list holds.
pub const BEST_RUNS: usize = 5;

impl Session {
    /// Add the run's result to the score list, once.
    pub fn record_run(&mut self) {
        if self.recorded || !self.run_started {
            return;
        }
        self.recorded = true;
        self.touch();
        let record = self.run.record(self.run_ms / 1000);
        self.add_score(record.entry.clone());
        self.unsaved.push(record);
    }

    /// Put an entry in the best-scores list (also used to load saved ones).
    pub fn add_score(&mut self, entry: ScoreEntry) {
        let mut all = std::mem::take(&mut self.scores);
        all.push(entry);
        self.scores = best(all, BEST_RUNS);
    }

    /// Call when the game is closing: a win on the victory screen is kept
    /// however you leave.
    pub fn on_exit(&mut self) {
        self.keep_a_win();
        // Leave the time played up to date.
        self.queue_save();
    }

    /// A win on the victory screen is kept however you leave.
    pub(super) fn keep_a_win(&mut self) {
        if self.mode == Mode::Run && self.screen() == Screen::Victory {
            self.record_run();
        }
    }

    /// Note that the saved run should follow the one being played, or go
    /// when it is over.
    pub fn queue_save(&mut self) {
        self.queued_at = Some(self.changes);
        if self.mode != Mode::Run {
            return;
        }
        match self.screen() {
            Screen::GameOver | Screen::Victory => {
                // (The flag stays: leaving the run clears once more, which is harmless
                // and keeps the order of effects a front end has always seen.)
                self.pending_save = Some(SaveOp::Clear);
            }
            _ => {
                self.pending_save = Some(SaveOp::Write(Box::new(self.snapshot())));
                self.saved_on_disk = true;
            }
        }
    }

    /// Ask again for the run waiting behind the menu to be kept, when a save of it failed
    /// (see [`keep_session`](crate::storage::keep_session)). `queue_save` cannot: it does
    /// nothing outside a run. Does nothing in a run or with no run waiting.
    pub fn queue_resume_save(&mut self) {
        if self.mode == Mode::Run {
            return;
        }
        if let Some(saved) = &self.resume {
            self.pending_save = Some(SaveOp::Write(Box::new(saved.clone())));
            self.saved_on_disk = true;
        }
    }

    /// The run was abandoned (or is over): its save goes, if there is one.
    pub(super) fn forget_saved_run(&mut self) {
        self.touch();
        if std::mem::take(&mut self.saved_on_disk) {
            self.pending_save = Some(SaveOp::Clear);
        }
    }

    /// What is to be done about the saved run, if anything, without taking it.
    pub fn pending_save(&self) -> Option<&SaveOp> {
        self.pending_save.as_ref()
    }

    /// Take what is to be done about the saved run (usually [`Session::take_effects`] does).
    pub fn take_pending_save(&mut self) -> Option<SaveOp> {
        self.pending_save.take()
    }

    /// Give up what was to be done about the saved run.
    pub fn drop_pending_save(&mut self) {
        self.pending_save = None;
    }

    /// Whether a saved run may exist for this run (see [`Session::queue_save`]).
    pub fn saved_on_disk(&self) -> bool {
        self.saved_on_disk
    }

    /// A death has not been recorded yet: record it. (A victory is recorded when you
    /// finish.)
    pub fn record_if_ended(&mut self) {
        if self.mode == Mode::Run && self.screen() == Screen::GameOver {
            self.record_run();
        }
    }

    /// Take what is to be kept, in the order it must be done: the finished runs, then
    /// the saved run, then the run history if it was asked for.
    pub fn take_effects(&mut self) -> Vec<Effect> {
        let mut effects: Vec<Effect> = std::mem::take(&mut self.unsaved)
            .into_iter()
            .map(Effect::Record)
            .collect();
        match self.pending_save.take() {
            Some(SaveOp::Write(saved)) => effects.push(Effect::SaveRun(*saved)),
            Some(SaveOp::Clear) => effects.push(Effect::ClearRun),
            None => {}
        }
        if std::mem::take(&mut self.history_wanted) {
            effects.push(Effect::LoadHistory);
        }
        effects
    }

    /// Say, in the red notice line, that storage failed (one line, cut short if long).
    pub fn note_storage_error(&mut self, error: &str) {
        let text: String = error
            .lines()
            .next()
            .unwrap_or_default()
            .chars()
            .take(90)
            .collect();
        self.notice = Some(format!("Storage error: {text}"));
    }

    /// Read what an earlier session kept: the best runs and the saved run in progress.
    /// What can't be read is left out.
    pub fn load(&mut self, storage: &dyn Storage) {
        for entry in storage.best(BEST_RUNS).unwrap_or_default() {
            self.add_score(entry);
        }
        self.touch();
        self.resume = storage.load_run().ok().flatten();
        self.saved_on_disk = self.resume.is_some();
        // A run of another save version is left behind (and copied aside before it is
        // replaced): say so. Damage stays silent.
        if self.resume.is_none() && storage.run_from_other_version().unwrap_or(false) {
            self.notice = Some(crate::save::OLD_RUN_NOTICE.to_string());
        }
    }
}
