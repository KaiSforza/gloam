//! A [`Storage`] that keeps JSON text under a few keys of a key-value store (the browser's
//! `localStorage`). No browser here: [`KeyValue`] is the seam, so the encoding is tested
//! on the host.
//!
//! Keys:
//! - [`RUN_KEY`]: the run in progress, a [`SavedRun`] (ignored unless its version is
//!   [`crate::save::SAVE_VERSION`]);
//! - [`HISTORY_KEY`]: `{"version": 1, "runs": [...]}`, finished runs, oldest first, at most
//!   [`MAX_RUNS`] of them. Best scores are worked out from it.
//!
//! - [`LOG_KEY`]`.<id>`: the log of a finished run: `2:<character>:<base64>` of the packed log
//!   (about 2 to 3 KB; JSON text of a [`RunLog`], which older versions wrote, is still read).
//!   The logs are kept newest first while they total at most [`LOG_BUDGET`] bytes; the ones
//!   past that are let go of (marked as not replayable in the history), so the 5 MB the
//!   browser allows are not outgrown.
//!
//! Missing or damaged data reads as empty. Damaged data is never thrown away unseen: before
//! the first write over an unreadable [`HISTORY_KEY`] or [`RUN_KEY`], its text is copied to
//! [`HISTORY_BACKUP_KEY`] or [`RUN_BACKUP_KEY`] (only if that key is empty; nothing says so
//! in the game, see `docs/web.md`). A key that cannot be read at all (an error, not a
//! missing key) is never written over.

use crate::save::{LogBrief, Refusal, RunLog, RunSummary, SavedRun};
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
/// Where the text of an unreadable [`HISTORY_KEY`] is copied before it is replaced.
pub const HISTORY_BACKUP_KEY: &str = "gloam.history.bak";
/// Where the text of an unreadable [`RUN_KEY`] is copied before it is replaced.
pub const RUN_BACKUP_KEY: &str = "gloam.run.bak";
/// Why the text in [`RUN_BACKUP_KEY`] was set aside (damaged, another version, or refused by
/// `Run::validate` and with what reason). Written with the copy, if it can be.
pub const RUN_WHY_KEY: &str = "gloam.run.bak.why";
/// The layout of the history.
pub const HISTORY_VERSION: u32 = 1;
/// How many finished runs the browser keeps; the oldest go first. (The SQLite store of the
/// terminal build keeps every run.)
pub const MAX_RUNS: usize = 500;

/// Somewhere to keep text under names.
pub trait KeyValue {
    /// The text under `key`: `Ok(None)` if there is none, an error if it cannot be read
    /// (which is not the same, and must not lead to a write).
    fn get(&self, key: &str) -> Result<Option<String>, StorageError>;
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

/// The history text could not be read: damaged, or of another layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Undecodable;

/// Decode the history text. Empty text is no history; damaged text or another version is
/// [`Undecodable`].
pub fn decode_history(text: &str) -> Result<Vec<RunSummary>, Undecodable> {
    if text.trim().is_empty() {
        return Ok(Vec::new());
    }
    match serde_json::from_str::<History>(text) {
        Ok(h) if h.version == HISTORY_VERSION => Ok(h.runs),
        _ => Err(Undecodable),
    }
}

/// The highest run id that unreadable history text names, as far as it can be told.
fn highest_id(text: &str) -> i64 {
    let parsed = serde_json::from_str::<serde_json::Value>(text).map_or(0, |value| {
        value["runs"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|r| r["id"].as_i64())
            .max()
            .unwrap_or(0)
    });
    // Text cut in the middle does not parse: take every `"id":<digits>` in it.
    let scanned = text
        .split("\"id\":")
        .skip(1)
        .filter_map(|rest| {
            let digits: String = rest
                .trim_start()
                .chars()
                .take_while(char::is_ascii_digit)
                .collect();
            digits.parse::<i64>().ok()
        })
        .max()
        .unwrap_or(0);
    parsed.max(scanned)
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
    SavedRun::read(text).ok()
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
        rules: r.rules.clone(),
        rules_rev: r.rules_rev,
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
        // The stamps are kept in the history, beside the log, not in its text.
        rules: String::new(),
        rules_rev: 0,
    })
}

/// A [`Storage`] over a [`KeyValue`].
pub struct JsonStorage<K: KeyValue> {
    kv: K,
    log_budget: usize,
    /// The run in progress was looked at before it was first written over this session.
    run_checked: bool,
}

impl<K: KeyValue> JsonStorage<K> {
    pub fn new(kv: K) -> JsonStorage<K> {
        JsonStorage {
            kv,
            log_budget: LOG_BUDGET,
            run_checked: false,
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

    /// The history as it reads; unreadable text reads as empty, a failed read is an error.
    fn history(&self) -> Result<Vec<RunSummary>, StorageError> {
        Ok(match self.kv.get(HISTORY_KEY)? {
            Some(text) => decode_history(&text).unwrap_or_default(),
            None => Vec::new(),
        })
    }

    /// Copy `text` to `backup` unless something is kept there already. If the copy cannot
    /// be made (or the backup key cannot be read) that is an error, and the caller must not
    /// write over `text`.
    fn back_up(&mut self, backup: &str, text: &str) -> Result<(), StorageError> {
        if self.kv.get(backup)?.is_none_or(|b| b.is_empty()) {
            self.kv.set(backup, text)?;
        }
        Ok(())
    }

    /// Write the history; if there is no room, let go of the logs of runs that are no longer in
    /// it (ids below the oldest run's), oldest first, and try again. A text no longer than
    /// the one it replaces needs no more room: a failure then is not about room, and no
    /// log is let go of for it.
    fn write_history(&mut self, runs: &[RunSummary], text: &str) -> Result<(), StorageError> {
        let Err(first) = self.kv.set(HISTORY_KEY, text) else {
            return Ok(());
        };
        if let Ok(Some(old)) = self.kv.get(HISTORY_KEY)
            && text.len() <= old.len()
        {
            return Err(first);
        }
        let below = runs.first().map_or(0, |r| r.id);
        for id in 1..below {
            if matches!(self.kv.get(&log_key(id)), Ok(Some(_))) {
                let _ = self.kv.remove(&log_key(id));
                if self.kv.set(HISTORY_KEY, text).is_ok() {
                    return Ok(());
                }
            }
        }
        Err(first)
    }
}

impl<K: KeyValue> Storage for JsonStorage<K> {
    fn record(&mut self, run: &RunRecord) -> Result<i64, StorageError> {
        // A history that cannot be read is replaced (after a copy), but one that cannot be
        // fetched is not: the error ends the write.
        let mut floor = 0;
        let mut runs = match self.kv.get(HISTORY_KEY)? {
            None => Vec::new(),
            Some(text) => match decode_history(&text) {
                Ok(runs) => runs,
                Err(Undecodable) => {
                    // No copy, no write: the text must stay where it is.
                    self.back_up(HISTORY_BACKUP_KEY, &text)?;
                    // The logs of the runs lost from the list are still there: ids must
                    // not reach them, so that a restored history shows its own logs.
                    floor = highest_id(&text);
                    if let Ok(Some(old)) = self.kv.get(HISTORY_BACKUP_KEY) {
                        floor = floor.max(highest_id(&old));
                    }
                    Vec::new()
                }
            },
        };
        let mut id = runs.iter().map(|r| r.id).max().unwrap_or(0).max(floor) + 1;
        // The ids read from the history may fall short of the logs that are there (cut text,
        // or logs the text no longer names, and a trim that took the oldest first): never take
        // an id whose log key is there, on every record, not on the one that found the damage.
        while self.kv.get(&log_key(id))?.is_some() {
            id += 1;
        }
        let mut summary = summarize(id, self.kv.now_secs(), run);
        // The log first: a history that says a log is there must not be a lie.
        if summary.log.entries > 0 {
            let log = RunLog {
                character: run.character,
                entries: run.log.clone(),
                rules: run.rules.clone(),
                rules_rev: run.rules_rev,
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
                0 => match self.kv.get(&log_key(run.id)) {
                    Ok(Some(t)) => t.len(),
                    _ => 0,
                },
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
        if let Err(e) = self.write_history(&runs, &text) {
            // The history does not say this run: its log must not stay behind, or the next
            // try would step over it and leave one more key each time.
            let _ = self.kv.remove(&log_key(id));
            return Err(e);
        }
        Ok(id)
    }

    fn save_run(&mut self, saved: &SavedRun) -> Result<(), StorageError> {
        let text = serde_json::to_string(saved).map_err(|e| StorageError(e.to_string()))?;
        // Once per session, before the first write: what is there and cannot be read is
        // copied aside. (Later writes replace what this session wrote.)
        if !self.run_checked {
            if let Some(old) = self.kv.get(RUN_KEY)?
                && let Err(why) = SavedRun::read(&old)
            {
                let fresh = self.kv.get(RUN_BACKUP_KEY)?.is_none_or(|b| b.is_empty());
                self.back_up(RUN_BACKUP_KEY, &old)?;
                if fresh {
                    // Beside the copy, why it was set aside; losing this is no reason to
                    // keep the run from being saved.
                    let _ = self.kv.set(RUN_WHY_KEY, &why);
                }
            }
            self.run_checked = true;
        }
        self.kv.set(RUN_KEY, &text)
    }

    fn load_run(&self) -> Result<Option<SavedRun>, StorageError> {
        Ok(self.kv.get(RUN_KEY)?.and_then(|t| decode_run(&t)))
    }

    fn run_from_other_version(&self) -> Result<bool, StorageError> {
        Ok(self
            .kv
            .get(RUN_KEY)?
            .is_some_and(|t| matches!(SavedRun::read_typed(&t), Err(Refusal::OtherVersion(_)))))
    }

    fn clear_run(&mut self) -> Result<(), StorageError> {
        self.kv.remove(RUN_KEY)
    }

    fn best(&self, n: usize) -> Result<Vec<ScoreEntry>, StorageError> {
        let mut runs = self.history()?;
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
        let mut runs: Vec<RunSummary> = self
            .history()?
            .into_iter()
            .map(RunSummary::for_this_build)
            .collect();
        runs.reverse();
        Ok(runs)
    }

    fn count(&self) -> Result<i64, StorageError> {
        Ok(self.history()?.len() as i64)
    }

    fn run_log(&self, id: i64) -> Result<Option<RunLog>, StorageError> {
        let Some(mut log) = self.kv.get(&log_key(id))?.and_then(|t| decode_log(&t)) else {
            return Ok(None);
        };
        // The log's own text has no stamps; the history entry has them.
        if let Some(run) = self.history()?.into_iter().find(|r| r.id == id) {
            log.rules = run.rules;
            log.rules_rev = run.rules_rev;
        }
        Ok(Some(log))
    }
}

#[cfg(test)]
mod tests;
