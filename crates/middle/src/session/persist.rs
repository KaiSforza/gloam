//! What the session wants kept: finished runs, the run in progress, the run history.
//! A caller takes these as [`Effect`]s and does them against a [`Storage`].

use super::{Fight, Mode, Screen, Session};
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

impl<C: Fight> Session<C> {
    /// Add the run's result to the score list, once.
    pub fn record_run(&mut self) {
        if self.recorded || !self.run_started {
            return;
        }
        self.recorded = true;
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
        if self.mode == Mode::Run && self.screen() == Screen::Victory {
            self.record_run();
        }
        // Leave the time played up to date.
        self.queue_save();
    }

    /// Note that the saved run should follow the one being played, or go
    /// when it is over.
    pub fn queue_save(&mut self) {
        if self.mode != Mode::Run {
            return;
        }
        self.pending_save = Some(match self.screen() {
            Screen::GameOver | Screen::Victory => SaveOp::Clear,
            _ => SaveOp::Write(Box::new(self.snapshot())),
        });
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

    /// Read what an earlier session kept: the best runs and the saved run in progress.
    /// What can't be read is left out.
    pub fn load(&mut self, storage: &dyn Storage) {
        for entry in storage.best(BEST_RUNS).unwrap_or_default() {
            self.add_score(entry);
        }
        self.resume = storage.load_run().ok().flatten();
    }
}
