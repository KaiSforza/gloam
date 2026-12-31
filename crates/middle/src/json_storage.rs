//! A [`Storage`] that keeps JSON text under a few keys of a key-value store (the browser's
//! `localStorage`). No browser here: [`KeyValue`] is the seam, so the encoding is tested
//! on the host.
//!
//! Keys:
//! - [`RUN_KEY`]: the run in progress, a [`SavedRun`] (ignored unless its version is
//!   [`SAVE_VERSION`]);
//! - [`HISTORY_KEY`]: `{"version": 1, "runs": [...]}`, finished runs, oldest first, at most
//!   [`MAX_RUNS`] of them. Best scores are worked out from it.
//!
//! - [`LOG_KEY`]`.<id>`: the log of a finished run: `2:<character>:<base64>` of the packed log
//!   (about 2 to 3 KB; JSON text of a [`RunLog`], which older versions wrote, is still read).
//!   The logs are kept newest first while they total at most [`LOG_BUDGET`] bytes; the ones
//!   past that are let go of (marked as not replayable in the history), so the 5 MB the
//!   browser allows are not outgrown.
//!
//! Missing or damaged data reads as empty.

use crate::save::{LogBrief, RunLog, RunSummary, SAVE_VERSION, SavedRun};
use crate::storage::{Storage, StorageError};
use gloam_core::score::{RunRecord, ScoreEntry};
use serde::{Deserialize, Serialize};

/// Key of the run in progress.
pub const RUN_KEY: &str = "gloam.run";
/// Key of the finished runs.
pub const HISTORY_KEY: &str = "gloam.history";
/// Key of a finished run's log, followed by `.` and the run's id.
pub const LOG_KEY: &str = "gloam.log";
/// The most the kept logs may come to, in bytes of text: the newest runs keep theirs while they
/// fit. A packed log is 2 to 3 KB, so this is all of the [`MAX_RUNS`] runs and more.
pub const LOG_BUDGET: usize = 1_500_000;
/// The layout of the history.
pub const HISTORY_VERSION: u32 = 1;
/// How many finished runs are kept; the oldest go first.
pub const MAX_RUNS: usize = 200;

/// Somewhere to keep text under names.
pub trait KeyValue {
    fn get(&self, key: &str) -> Option<String>;
    fn set(&mut self, key: &str, value: &str) -> Result<(), StorageError>;
    fn remove(&mut self, key: &str) -> Result<(), StorageError>;
    /// Seconds since the Unix epoch (0 if unknown).
    fn now_secs(&self) -> i64 {
        0
    }
}

#[derive(Serialize, Deserialize)]
struct History {
    version: u32,
    runs: Vec<RunSummary>,
}

/// Decode the history text; anything unreadable is no history.
pub fn decode_history(text: &str) -> Vec<RunSummary> {
    match serde_json::from_str::<History>(text) {
        Ok(h) if h.version == HISTORY_VERSION => h.runs,
        _ => Vec::new(),
    }
}

/// Encode the history (oldest first), keeping the newest [`MAX_RUNS`].
pub fn encode_history(runs: &[RunSummary]) -> Result<String, StorageError> {
    let from = runs.len().saturating_sub(MAX_RUNS);
    let history = History {
        version: HISTORY_VERSION,
        runs: runs[from..].to_vec(),
    };
    serde_json::to_string(&history).map_err(|e| StorageError(e.to_string()))
}

/// Decode a saved run; `None` for damaged text or another layout (as the SQLite store does).
pub fn decode_run(text: &str) -> Option<SavedRun> {
    let value: serde_json::Value = serde_json::from_str(text).ok()?;
    if value.get("version").and_then(|v| v.as_u64()) != Some(SAVE_VERSION as u64) {
        return None;
    }
    serde_json::from_value(value).ok()
}

/// What the run history shows of a finished run.
pub fn summarize(id: i64, finished_at: i64, r: &RunRecord) -> RunSummary {
    RunSummary {
        id,
        finished_at,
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
    }
}

fn log_key(id: i64) -> String {
    format!("{LOG_KEY}.{id}")
}

/// The text a log is kept as.
pub fn encode_log(log: &RunLog) -> String {
    let who = serde_json::to_string(&log.character).unwrap_or_default();
    format!(
        "2:{}:{}",
        who.trim_matches('"'),
        gloam_core::run::log_to_text(&log.entries)
    )
}

/// The log in text made by [`encode_log`], or by older versions (JSON). `None` if it is
/// neither.
pub fn decode_log(text: &str) -> Option<RunLog> {
    if text.starts_with('{') {
        return serde_json::from_str(text).ok();
    }
    let rest = text.strip_prefix("2:")?;
    let (who, data) = rest.split_once(':')?;
    Some(RunLog {
        character: serde_json::from_str(&format!("\"{who}\"")).ok()?,
        entries: gloam_core::run::log_from_text(data).ok()?,
    })
}

/// A [`Storage`] over a [`KeyValue`].
pub struct JsonStorage<K: KeyValue> {
    kv: K,
    log_budget: usize,
}

impl<K: KeyValue> JsonStorage<K> {
    pub fn new(kv: K) -> JsonStorage<K> {
        JsonStorage {
            kv,
            log_budget: LOG_BUDGET,
        }
    }

    /// Keep logs up to `bytes` in all instead of [`LOG_BUDGET`].
    pub fn with_log_budget(mut self, bytes: usize) -> JsonStorage<K> {
        self.log_budget = bytes;
        self
    }

    /// The backing store.
    pub fn kv(&self) -> &K {
        &self.kv
    }

    fn history(&self) -> Vec<RunSummary> {
        self.kv
            .get(HISTORY_KEY)
            .map(|t| decode_history(&t))
            .unwrap_or_default()
    }
}

impl<K: KeyValue> Storage for JsonStorage<K> {
    fn record(&mut self, run: &RunRecord) -> Result<i64, StorageError> {
        let mut runs = self.history();
        let id = runs.iter().map(|r| r.id).max().unwrap_or(0) + 1;
        let mut summary = summarize(id, self.kv.now_secs(), run);
        // The log first: a history that says a log is there must not be a lie.
        if summary.log.entries > 0 {
            let log = RunLog {
                character: run.character,
                entries: run.log.clone(),
            };
            let text = encode_log(&log);
            summary.log.bytes = text.len();
            if self.kv.set(&log_key(id), &text).is_err() {
                // No room for it: the run is kept without.
                summary.log = summary.log.forgotten();
            }
        }
        runs.push(summary);
        // A run that falls off the history takes its log with it.
        while runs.len() > MAX_RUNS {
            let old = runs.remove(0);
            if old.log.kept {
                let _ = self.kv.remove(&log_key(old.id));
            }
        }
        // The newest logs are kept while they fit; the oldest make room.
        let mut total = 0;
        for run in runs.iter_mut().rev().filter(|r| r.log.kept) {
            let size = match run.log.bytes {
                0 => self.kv.get(&log_key(run.id)).map_or(0, |t| t.len()),
                n => n,
            };
            total += size;
            if total > self.log_budget {
                total -= size;
                let _ = self.kv.remove(&log_key(run.id));
                run.log = run.log.forgotten();
            }
        }
        let text = encode_history(&runs)?;
        self.kv.set(HISTORY_KEY, &text)?;
        Ok(id)
    }

    fn save_run(&mut self, saved: &SavedRun) -> Result<(), StorageError> {
        let text = serde_json::to_string(saved).map_err(|e| StorageError(e.to_string()))?;
        self.kv.set(RUN_KEY, &text)
    }

    fn load_run(&self) -> Result<Option<SavedRun>, StorageError> {
        Ok(self.kv.get(RUN_KEY).and_then(|t| decode_run(&t)))
    }

    fn clear_run(&mut self) -> Result<(), StorageError> {
        self.kv.remove(RUN_KEY)
    }

    fn best(&self, n: usize) -> Result<Vec<ScoreEntry>, StorageError> {
        let mut runs = self.history();
        runs.sort_by_key(|r| (std::cmp::Reverse(r.score), r.secs, r.id));
        Ok(runs
            .into_iter()
            .take(n)
            .map(|r| ScoreEntry {
                seed: r.seed,
                won: r.won,
                score: r.score,
                secs: r.secs,
                bosses: r.bosses,
                rooms: r.rooms,
                mode: r.mode,
            })
            .collect())
    }

    fn runs(&self) -> Result<Vec<RunSummary>, StorageError> {
        let mut runs = self.history();
        runs.reverse();
        Ok(runs)
    }

    fn count(&self) -> Result<i64, StorageError> {
        Ok(self.history().len() as i64)
    }

    fn run_log(&self, id: i64) -> Result<Option<RunLog>, StorageError> {
        Ok(self.kv.get(&log_key(id)).and_then(|t| decode_log(&t)))
    }
}

#[cfg(test)]
mod tests;
