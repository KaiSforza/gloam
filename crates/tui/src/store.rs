//! Where finished runs are kept: a SQLite database.
//!
//! One row per run in `runs`, with the score breakdown, the final deck and
//! relics, and the room-by-room history in tables of their own, so any of it
//! can be queried later (`sqlite3 gloam.db`). Opening an old file upgrades it
//! in place.
//!
//! The run in progress, if any, is kept too: a single row in `saved_run`.

use gloam_core::run::{Run, RunMode};
use gloam_core::score::{RunRecord, ScoreEntry};
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// The database version this code writes (`PRAGMA user_version`).
const VERSION: i32 = 3;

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

/// Added in version 2. One row at most: there is only one run to resume.
const SAVED_SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS saved_run (
    id       INTEGER PRIMARY KEY CHECK (id = 1),
    saved_at INTEGER NOT NULL,
    state    TEXT    NOT NULL
);
";

/// Added in version 3: how the run was played (`normal` or `quick`). Older rows
/// are Normal runs.
const MODE_SCHEMA: &str = "
ALTER TABLE runs ADD COLUMN mode TEXT NOT NULL DEFAULT 'normal';
";

fn mode_text(mode: RunMode) -> &'static str {
    match mode {
        RunMode::Normal => "normal",
        RunMode::Quick => "quick",
    }
}

fn mode_from_text(text: &str) -> RunMode {
    match text {
        "quick" => RunMode::Quick,
        _ => RunMode::Normal,
    }
}

const SCHEMA: &str = "
CREATE TABLE runs (
    id          INTEGER PRIMARY KEY,
    finished_at INTEGER NOT NULL,
    seed        TEXT    NOT NULL,
    won         INTEGER NOT NULL,
    endless     INTEGER NOT NULL,
    score       INTEGER NOT NULL,
    secs        INTEGER NOT NULL,
    act         INTEGER NOT NULL,
    rooms       INTEGER NOT NULL,
    enemies     INTEGER NOT NULL,
    elites      INTEGER NOT NULL,
    bosses      INTEGER NOT NULL,
    hp          INTEGER NOT NULL,
    max_hp      INTEGER NOT NULL,
    gold        INTEGER NOT NULL
);
CREATE TABLE score_lines (
    run_id INTEGER NOT NULL REFERENCES runs(id),
    ord    INTEGER NOT NULL,
    label  TEXT    NOT NULL,
    detail TEXT    NOT NULL,
    points INTEGER NOT NULL
);
CREATE TABLE deck (
    run_id   INTEGER NOT NULL REFERENCES runs(id),
    ord      INTEGER NOT NULL,
    card     TEXT    NOT NULL,
    name     TEXT    NOT NULL,
    upgraded INTEGER NOT NULL
);
CREATE TABLE relics (
    run_id INTEGER NOT NULL REFERENCES runs(id),
    ord    INTEGER NOT NULL,
    name   TEXT    NOT NULL
);
CREATE TABLE history (
    run_id INTEGER NOT NULL REFERENCES runs(id),
    seq    INTEGER NOT NULL,
    act    INTEGER NOT NULL,
    floor  INTEGER NOT NULL,
    kind   TEXT    NOT NULL,
    name   TEXT    NOT NULL,
    n1     INTEGER NOT NULL,
    n2     INTEGER NOT NULL,
    n3     INTEGER NOT NULL,
    n4     INTEGER NOT NULL,
    note   TEXT    NOT NULL
);
CREATE INDEX runs_by_score ON runs(score DESC);
CREATE INDEX history_by_run ON history(run_id, seq);
";

/// A finished run as read back from the database, for the run history.
#[derive(Clone, Debug, PartialEq, Eq)]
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

pub struct Store {
    db: Connection,
}

/// The database's file name.
pub const DB_FILE: &str = "gloam.db";

/// Where the database lives, first match wins:
/// 1. the `--db` flag;
/// 2. the `GLOAM_DB` environment variable;
/// 3. `$XDG_DATA_HOME/gloam/gloam.db`;
/// 4. `~/.local/share/gloam/gloam.db`.
///
/// A flag or variable may name a file, or a directory to keep `gloam.db` in.
/// `var` reads the environment, so this can be tested.
pub fn db_path(
    flag: Option<PathBuf>,
    var: impl Fn(&str) -> Option<OsString>,
) -> Result<PathBuf, String> {
    let given = flag.or_else(|| var("GLOAM_DB").filter(|v| !v.is_empty()).map(PathBuf::from));
    if let Some(p) = given {
        return Ok(if p.is_dir() { p.join(DB_FILE) } else { p });
    }
    let data = match var("XDG_DATA_HOME").filter(|v| !v.is_empty()) {
        Some(x) => PathBuf::from(x),
        None => {
            let home = var("HOME")
                .filter(|v| !v.is_empty())
                .ok_or("no place to keep saves: set HOME, or pass --db or GLOAM_DB")?;
            PathBuf::from(home).join(".local/share")
        }
    };
    Ok(data.join("gloam").join(DB_FILE))
}

impl Store {
    /// Open (or create) the database at `path`, making its directory if needed.
    pub fn open(path: impl AsRef<Path>) -> rusqlite::Result<Store> {
        let path = path.as_ref();
        if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
            // If this fails, opening the file reports why.
            let _ = std::fs::create_dir_all(dir);
        }
        Store::init(Connection::open(path)?)
    }

    pub fn open_in_memory() -> rusqlite::Result<Store> {
        Store::init(Connection::open_in_memory()?)
    }

    fn init(db: Connection) -> rusqlite::Result<Store> {
        db.pragma_update(None, "foreign_keys", true)?;
        let version: i32 = db.pragma_query_value(None, "user_version", |r| r.get(0))?;
        if version < 1 {
            db.execute_batch(SCHEMA)?;
        }
        if version < 2 {
            db.execute_batch(SAVED_SCHEMA)?;
        }
        if version < 3 {
            db.execute_batch(MODE_SCHEMA)?;
        }
        db.pragma_update(None, "user_version", VERSION)?;
        Ok(Store { db })
    }

    /// Keep a finished run. Everything about it goes in together or not at all.
    pub fn save(&mut self, run: &RunRecord) -> rusqlite::Result<i64> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs() as i64);
        let tx = self.db.transaction()?;
        // `endless` is a leftover column of older databases (it is NOT NULL there):
        // endless mode is gone, so it is always 0.
        tx.execute(
            "INSERT INTO runs (finished_at, seed, won, endless, score, secs, act, rooms,
                               enemies, elites, bosses, hp, max_hp, gold, mode)
             VALUES (?1, ?2, ?3, 0, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
            params![
                now,
                run.entry.seed,
                run.entry.won,
                run.entry.score,
                run.entry.secs as i64,
                run.act,
                run.stats.rooms,
                run.stats.enemies,
                run.stats.elites,
                run.stats.bosses,
                run.hp,
                run.max_hp,
                run.gold,
                mode_text(run.mode),
            ],
        )?;
        let id = tx.last_insert_rowid();
        {
            let mut stmt = tx.prepare(
                "INSERT INTO score_lines (run_id, ord, label, detail, points)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
            )?;
            for (i, l) in run.score.lines.iter().enumerate() {
                stmt.execute(params![id, i, l.label, l.detail, l.points])?;
            }
            let mut stmt = tx.prepare(
                "INSERT INTO deck (run_id, ord, card, name, upgraded) VALUES (?1, ?2, ?3, ?4, ?5)",
            )?;
            for (i, (card, name, up)) in run.deck.iter().enumerate() {
                stmt.execute(params![id, i, card, name, up])?;
            }
            let mut stmt =
                tx.prepare("INSERT INTO relics (run_id, ord, name) VALUES (?1, ?2, ?3)")?;
            for (i, name) in run.relics.iter().enumerate() {
                stmt.execute(params![id, i, name])?;
            }
            let mut stmt = tx.prepare(
                "INSERT INTO history (run_id, seq, act, floor, kind, name, n1, n2, n3, n4, note)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            )?;
            for (i, e) in run.history.iter().enumerate() {
                stmt.execute(params![
                    id,
                    i,
                    e.act,
                    e.floor,
                    e.kind.as_str(),
                    e.name,
                    e.n1,
                    e.n2,
                    e.n3,
                    e.n4,
                    e.note
                ])?;
            }
        }
        tx.commit()?;
        Ok(id)
    }

    /// Keep the run in progress, replacing any earlier one.
    pub fn save_run(&mut self, saved: &SavedRun) -> rusqlite::Result<()> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs() as i64);
        let state = serde_json::to_string(saved)
            .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
        self.db.execute(
            "INSERT OR REPLACE INTO saved_run (id, saved_at, state) VALUES (1, ?1, ?2)",
            params![now, state],
        )?;
        Ok(())
    }

    /// The run in progress, if there is one that this version can read.
    pub fn load_run(&self) -> rusqlite::Result<Option<SavedRun>> {
        let state: Option<String> = self
            .db
            .query_row("SELECT state FROM saved_run WHERE id = 1", [], |r| r.get(0))
            .map(Some)
            .or_else(|e| match e {
                rusqlite::Error::QueryReturnedNoRows => Ok(None),
                e => Err(e),
            })?;
        // The version is read first, so a save from another layout is told
        // apart from a damaged one without trying to understand it.
        let Some(value) = state.and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
        else {
            return Ok(None);
        };
        if value.get("version").and_then(|v| v.as_u64()) != Some(SAVE_VERSION as u64) {
            return Ok(None);
        }
        Ok(serde_json::from_value(value).ok())
    }

    /// Forget the run in progress (it ended or was abandoned).
    pub fn clear_run(&mut self) -> rusqlite::Result<()> {
        self.db.execute("DELETE FROM saved_run", [])?;
        Ok(())
    }

    /// The best `n` runs, highest score first (faster first on a tie).
    pub fn best(&self, n: usize) -> rusqlite::Result<Vec<ScoreEntry>> {
        let mut stmt = self.db.prepare(
            "SELECT seed, won, score, secs, bosses, rooms, mode FROM runs
             ORDER BY score DESC, secs ASC, id ASC LIMIT ?1",
        )?;
        let rows = stmt.query_map([n as i64], |r| {
            Ok(ScoreEntry {
                seed: r.get(0)?,
                won: r.get(1)?,
                score: r.get(2)?,
                secs: r.get::<_, i64>(3)? as u64,
                bosses: r.get(4)?,
                rooms: r.get(5)?,
                mode: mode_from_text(&r.get::<_, String>(6)?),
            })
        })?;
        rows.collect()
    }

    /// Every finished run with its score breakdown, deck and relics, newest
    /// first.
    pub fn runs(&self) -> rusqlite::Result<Vec<RunSummary>> {
        let mut stmt = self.db.prepare(
            "SELECT id, finished_at, seed, won, score, secs, act, rooms, enemies,
                    elites, bosses, hp, max_hp, gold, mode
             FROM runs ORDER BY id DESC",
        )?;
        let mut runs: Vec<RunSummary> = stmt
            .query_map([], |r| {
                Ok(RunSummary {
                    id: r.get(0)?,
                    finished_at: r.get(1)?,
                    seed: r.get(2)?,
                    won: r.get(3)?,
                    score: r.get(4)?,
                    secs: r.get::<_, i64>(5)? as u64,
                    act: r.get(6)?,
                    rooms: r.get(7)?,
                    enemies: r.get(8)?,
                    elites: r.get(9)?,
                    bosses: r.get(10)?,
                    hp: r.get(11)?,
                    max_hp: r.get(12)?,
                    gold: r.get(13)?,
                    mode: mode_from_text(&r.get::<_, String>(14)?),
                    lines: Vec::new(),
                    deck: Vec::new(),
                    relics: Vec::new(),
                })
            })?
            .collect::<rusqlite::Result<_>>()?;
        let at: std::collections::HashMap<i64, usize> =
            runs.iter().enumerate().map(|(i, r)| (r.id, i)).collect();
        let mut stmt = self.db.prepare(
            "SELECT run_id, label, detail, points FROM score_lines ORDER BY run_id, ord",
        )?;
        for row in stmt.query_map([], |r| {
            Ok((r.get::<_, i64>(0)?, (r.get(1)?, r.get(2)?, r.get(3)?)))
        })? {
            let (id, line) = row?;
            if let Some(&i) = at.get(&id) {
                runs[i].lines.push(line);
            }
        }
        let mut stmt = self
            .db
            .prepare("SELECT run_id, name, upgraded FROM deck ORDER BY run_id, ord")?;
        for row in stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, (r.get(1)?, r.get(2)?))))? {
            let (id, card) = row?;
            if let Some(&i) = at.get(&id) {
                runs[i].deck.push(card);
            }
        }
        let mut stmt = self
            .db
            .prepare("SELECT run_id, name FROM relics ORDER BY run_id, ord")?;
        for row in stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))? {
            let (id, name) = row?;
            if let Some(&i) = at.get(&id) {
                runs[i].relics.push(name);
            }
        }
        Ok(runs)
    }

    /// How many runs are kept.
    pub fn count(&self) -> rusqlite::Result<i64> {
        self.db
            .query_row("SELECT COUNT(*) FROM runs", [], |r| r.get(0))
    }

    #[cfg(test)]
    fn conn(&self) -> &Connection {
        &self.db
    }
}

#[cfg(test)]
mod tests;
