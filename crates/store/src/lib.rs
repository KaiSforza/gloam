//! Where finished runs are kept: a SQLite database.
//!
//! One row per run in `runs`, with the score breakdown, the final deck and
//! relics, and the room-by-room history in tables of their own, so any of it
//! can be queried later (`sqlite3 gloam.db`). Opening an old file upgrades it
//! in place, in one transaction. A file from a newer Gloam is refused and left
//! alone ([`StoreError::Newer`]), as is one that is not a database
//! ([`StoreError::Broken`]); [`Store::open_replacing`] puts such a file aside
//! as a backup and starts a new one.
//!
//! The run in progress, if any, is kept too: a single row in `saved_run`.

use gloam_core::run::RunMode;
use gloam_core::score::{RunRecord, ScoreEntry};
use rusqlite::{Connection, TransactionBehavior, params};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// The database version this code writes (`PRAGMA user_version`).
// Not versioned: `saved_run_backup` and `saved_run_backup_why` are made on first need by
// `back_up_unreadable_run` (`CREATE TABLE IF NOT EXISTS`). A migration that makes them must
// do the same.
const VERSION: i32 = 5;

use gloam_middle::save::{LogBrief, Refusal, RunLog, RunSummary, SavedRun};
use gloam_middle::storage::{Storage, StorageError};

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

/// Added in version 4: a finished run's log (packed bytes; JSON text in rows written before
/// packing, which are still read), with its numbers
/// beside it so the history list never reads the log itself. Runs from before have no row.
const LOG_SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS run_log (
    run_id       INTEGER PRIMARY KEY REFERENCES runs(id),
    character    TEXT    NOT NULL,
    complete     INTEGER NOT NULL,
    entries      INTEGER NOT NULL,
    fights       INTEGER NOT NULL,
    turns        INTEGER NOT NULL,
    cards_played INTEGER NOT NULL,
    top_cards    TEXT    NOT NULL,
    log          TEXT    NOT NULL
);
";

/// Added in version 5: the rules a run was recorded under (`gloam_core::RULES_VERSION` and
/// `RULES_REV`). Older rows say `''` and `0`: unknown, counted as rev 1.
const RULES_SCHEMA: &str = "
ALTER TABLE runs ADD COLUMN rules TEXT NOT NULL DEFAULT '';
ALTER TABLE runs ADD COLUMN rules_rev INTEGER NOT NULL DEFAULT 0;
";

fn json<T: serde::Serialize>(v: &T) -> rusqlite::Result<String> {
    serde_json::to_string(v).map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))
}

/// The saved run in `state`, if this version can read it. The version is read first, so a
/// save from another layout is told apart from a damaged one without trying to understand it.
fn decode_saved_run(state: &str) -> Option<SavedRun> {
    SavedRun::read(state).ok()
}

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

pub struct Store {
    db: Connection,
    /// The saved run was looked at once (and kept aside if this version cannot read it);
    /// from then on only this store writes it, so it is not decoded again on every save.
    run_checked: bool,
}

/// Why a database could not be opened.
#[derive(Debug)]
pub enum StoreError {
    /// Written by a newer Gloam. It is left exactly as it was.
    Newer { found: i32, supported: i32 },
    /// Not a SQLite database, or a damaged one.
    Broken(String),
    /// Anything else: a locked file, a full or read-only disk, ...
    Sql(rusqlite::Error),
    /// The old file could not be put aside.
    Io(std::io::Error),
}

impl std::fmt::Display for StoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StoreError::Newer { found, supported } => write!(
                f,
                "the database is from a newer Gloam (v{found}; this build knows v{supported})"
            ),
            StoreError::Broken(why) => write!(f, "the database is unreadable ({why})"),
            StoreError::Sql(e) => e.fmt(f),
            StoreError::Io(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for StoreError {}

impl From<rusqlite::Error> for StoreError {
    fn from(e: rusqlite::Error) -> StoreError {
        use rusqlite::ErrorCode::{DatabaseCorrupt, NotADatabase};
        match &e {
            rusqlite::Error::SqliteFailure(f, _)
                if matches!(f.code, NotADatabase | DatabaseCorrupt) =>
            {
                StoreError::Broken(e.to_string())
            }
            _ => StoreError::Sql(e),
        }
    }
}

impl From<std::io::Error> for StoreError {
    fn from(e: std::io::Error) -> StoreError {
        StoreError::Io(e)
    }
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

/// Move the database file and its side files to `target`. If a side file cannot be
/// moved, everything already moved goes back, so the old database is not left
/// half-way (gone from `path` with no new one made).
fn move_aside(
    path: &Path,
    target: &Path,
    rename: &dyn Fn(&Path, &Path) -> std::io::Result<()>,
) -> std::io::Result<()> {
    rename(path, target)?;
    let mut moved: Vec<(PathBuf, PathBuf)> = vec![(path.to_owned(), target.to_owned())];
    // Leftovers of the old file must not be applied to the new one.
    for suffix in ["-journal", "-wal", "-shm"] {
        let mut side = path.as_os_str().to_owned();
        side.push(suffix);
        let side = PathBuf::from(side);
        if side.exists() {
            let mut to = target.as_os_str().to_owned();
            to.push(suffix);
            let to = PathBuf::from(to);
            if let Err(e) = rename(&side, &to) {
                for (from, to) in moved.iter().rev() {
                    let _ = rename(to, from);
                }
                return Err(e);
            }
            moved.push((side, to));
        }
    }
    Ok(())
}

impl Store {
    /// Open (or create) the database at `path`, making its directory if needed.
    pub fn open(path: impl AsRef<Path>) -> Result<Store, StoreError> {
        let path = path.as_ref();
        if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
            // If this fails, opening the file reports why.
            let _ = std::fs::create_dir_all(dir);
        }
        Store::init(Connection::open(path)?)
    }

    pub fn open_in_memory() -> Result<Store, StoreError> {
        Store::init(Connection::open_in_memory()?)
    }

    /// Put the old file aside as `<name>.bak-<unix seconds>` (a number is added
    /// if that name is taken: a backup is never overwritten) and open a new
    /// database in its place. Returns the backup's path, if there was a file.
    pub fn open_replacing(path: impl AsRef<Path>) -> Result<(Store, Option<PathBuf>), StoreError> {
        let path = path.as_ref();
        let mut backup = None;
        if path.exists() {
            let secs = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_secs());
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            let target = (0u32..)
                .map(|n| match n {
                    0 => path.with_file_name(format!("{name}.bak-{secs}")),
                    n => path.with_file_name(format!("{name}.bak-{secs}-{n}")),
                })
                .find(|p| std::fs::symlink_metadata(p).is_err())
                .expect("an unused name");
            move_aside(path, &target, &|from, to| std::fs::rename(from, to))?;
            backup = Some(target);
        }
        Ok((Store::open(path)?, backup))
    }

    /// Bring the database to `VERSION`: every step and the version write in one
    /// transaction, so an interrupted upgrade leaves the old file as it was.
    /// A database from a newer build is refused and not written to.
    fn init(mut db: Connection) -> Result<Store, StoreError> {
        // Not changeable inside a transaction, so before the migrations. A second copy
        // waits up to 2 s for a lock instead of failing (set first: the journal mode
        // change itself may need a lock). `rusqlite` already waits 5 s by default; 2 s is
        // deliberately shorter, so a stuck game does not hang for long.
        db.busy_timeout(std::time::Duration::from_millis(2000))?;
        db.pragma_update(None, "foreign_keys", true)?;
        let read = |db: &Connection| -> rusqlite::Result<i32> {
            db.pragma_query_value(None, "user_version", |r| r.get(0))
        };
        let newer = |found: i32| StoreError::Newer {
            found,
            supported: VERSION,
        };
        let seen = read(&db)?;
        if seen > VERSION {
            return Err(newer(seen));
        }
        // After the newer-file refusal, which must leave the file byte for byte as it was.
        // WAL keeps `-wal` and `-shm` files beside the database; an in-memory database
        // answers "memory" and stays as it is.
        db.pragma_update_and_check(None, "journal_mode", "WAL", |_| Ok(()))?;
        db.pragma_update(None, "synchronous", "NORMAL")?;
        if seen < VERSION {
            let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
            // Another copy may have upgraded the file since the first look.
            let version = read(&tx)?;
            if version > VERSION {
                return Err(newer(version));
            }
            if version < 1 {
                tx.execute_batch(SCHEMA)?;
            }
            if version < 2 {
                tx.execute_batch(SAVED_SCHEMA)?;
            }
            if version < 3 {
                tx.execute_batch(MODE_SCHEMA)?;
            }
            if version < 4 {
                tx.execute_batch(LOG_SCHEMA)?;
            }
            if version < 5 {
                tx.execute_batch(RULES_SCHEMA)?;
            }
            if version < VERSION {
                tx.pragma_update(None, "user_version", VERSION)?;
            }
            tx.commit()?;
        }
        Ok(Store {
            db,
            run_checked: false,
        })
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
                               enemies, elites, bosses, hp, max_hp, gold, mode, rules, rules_rev)
             VALUES (?1, ?2, ?3, 0, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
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
                run.rules,
                run.rules_rev,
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
            // The `history` table is no longer written (nothing reads it; the run log holds
            // the same story). It stays in the schema so old databases open.
        }
        if !run.log.is_empty() {
            let brief = LogBrief::of(&run.log, run.replayable);
            tx.execute(
                "INSERT INTO run_log (run_id, character, complete, entries, fights, turns,
                                      cards_played, top_cards, log)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![
                    id,
                    json(&run.character)?,
                    brief.replayable,
                    brief.entries,
                    brief.fights,
                    brief.turns,
                    brief.cards_played,
                    json(&brief.top_cards)?,
                    // The log is packed bytes (a BLOB); rows from before were JSON text.
                    gloam_core::run::pack_log(&run.log),
                ],
            )?;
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
        self.back_up_unreadable_run()?;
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
        Ok(state.and_then(|s| decode_saved_run(&s)))
    }

    /// A saved run is kept that was written under another save version (not a damaged one).
    pub fn run_from_other_version(&self) -> rusqlite::Result<bool> {
        let state: Option<String> = self
            .db
            .query_row("SELECT state FROM saved_run WHERE id = 1", [], |r| r.get(0))
            .map(Some)
            .or_else(|e| match e {
                rusqlite::Error::QueryReturnedNoRows => Ok(None),
                e => Err(e),
            })?;
        Ok(
            state
                .is_some_and(|s| matches!(SavedRun::read_typed(&s), Err(Refusal::OtherVersion(_)))),
        )
    }

    /// Forget the run in progress (it ended or was abandoned).
    pub fn clear_run(&mut self) -> rusqlite::Result<()> {
        self.back_up_unreadable_run()?;
        self.db.execute("DELETE FROM saved_run", [])?;
        Ok(())
    }

    /// Before the saved run is replaced or deleted: if it is there and this version cannot
    /// read it (damaged, or another save version), keep its text in `saved_run_backup`,
    /// which is made now, not by a migration. Only the first such text is kept (the table
    /// has one row, and an old one is not replaced: a choice, so that a version bump with a
    /// run in progress cannot push out an earlier copy). A failure to keep it, or to look, is an
    /// error: nothing is written over text that could not be kept. Done once per store.
    fn back_up_unreadable_run(&mut self) -> rusqlite::Result<()> {
        if self.run_checked {
            return Ok(());
        }
        let state: Option<String> = self
            .db
            .query_row("SELECT state FROM saved_run WHERE id = 1", [], |r| r.get(0))
            .map(Some)
            .or_else(|e| match e {
                rusqlite::Error::QueryReturnedNoRows => Ok(None),
                e => Err(e),
            })?;
        let why = match state.as_deref().map(SavedRun::read) {
            None | Some(Ok(_)) => {
                self.run_checked = true;
                return Ok(());
            }
            Some(Err(why)) => why,
        };
        self.db.execute_batch(
            "CREATE TABLE IF NOT EXISTS saved_run_backup (
                 id       INTEGER PRIMARY KEY CHECK (id = 1),
                 saved_at INTEGER NOT NULL,
                 state    TEXT    NOT NULL
             )",
        )?;
        let kept = self.db.execute(
            "INSERT OR IGNORE INTO saved_run_backup (id, saved_at, state)
             SELECT 1, saved_at, state FROM saved_run WHERE id = 1",
            [],
        )?;
        // Why it was set aside, beside the copy, and only for a text that was kept now: an
        // earlier copy keeps its own reason (or none, when an older build made it). Not
        // worth stopping a save for.
        if kept > 0 {
            let _ = self.db.execute_batch(
                "CREATE TABLE IF NOT EXISTS saved_run_backup_why (
                     id  INTEGER PRIMARY KEY CHECK (id = 1),
                     why TEXT    NOT NULL
                 )",
            );
            let _ = self.db.execute(
                "INSERT OR REPLACE INTO saved_run_backup_why (id, why) VALUES (1, ?1)",
                params![why],
            );
        }
        self.run_checked = true;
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
    /// first. (`RunSummary` and the `Storage` trait carry the parts, so this reads them
    /// for every run; the list is not lazy. That would need a trait change in `middle`.)
    pub fn runs(&self) -> rusqlite::Result<Vec<RunSummary>> {
        let mut stmt = self.db.prepare(
            "SELECT id, finished_at, seed, won, score, secs, act, rooms, enemies,
                    elites, bosses, hp, max_hp, gold, mode, rules, rules_rev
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
                    log: LogBrief::default(),
                    rules: r.get(15)?,
                    rules_rev: r.get(16)?,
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
        let mut stmt = self.db.prepare(
            "SELECT run_id, complete, entries, fights, turns, cards_played, top_cards FROM run_log",
        )?;
        for row in stmt.query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                LogBrief {
                    replayable: r.get(1)?,
                    kept: true,
                    bytes: 0,
                    entries: r.get(2)?,
                    fights: r.get(3)?,
                    turns: r.get(4)?,
                    cards_played: r.get(5)?,
                    top_cards: serde_json::from_str(&r.get::<_, String>(6)?).unwrap_or_default(),
                },
            ))
        })? {
            let (id, brief) = row?;
            if let Some(&i) = at.get(&id) {
                runs[i].log = brief;
            }
        }
        Ok(runs.into_iter().map(RunSummary::for_this_build).collect())
    }

    /// The whole log of run `id`, if it has one.
    pub fn run_log(&self, id: i64) -> rusqlite::Result<Option<RunLog>> {
        use rusqlite::types::Value;
        let row: Option<(String, Value, String, u32)> = self
            .db
            .query_row(
                "SELECT l.character, l.log, r.rules, r.rules_rev FROM run_log l
                 JOIN runs r ON r.id = l.run_id WHERE l.run_id = ?1",
                [id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .map(Some)
            .or_else(|e| match e {
                rusqlite::Error::QueryReturnedNoRows => Ok(None),
                e => Err(e),
            })?;
        // A log this version can't read is no log.
        Ok(row.and_then(|(character, log, rules, rules_rev)| {
            Some(RunLog {
                character: serde_json::from_str(&character).ok()?,
                entries: match log {
                    Value::Blob(bytes) => gloam_core::run::unpack_log(&bytes).ok()?,
                    Value::Text(json) => serde_json::from_str(&json).ok()?,
                    _ => return None,
                },
                rules,
                rules_rev,
            })
        }))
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

fn failed(e: rusqlite::Error) -> StorageError {
    StorageError(e.to_string())
}

impl Storage for Store {
    fn record(&mut self, run: &RunRecord) -> Result<i64, StorageError> {
        self.save(run).map_err(failed)
    }

    fn save_run(&mut self, saved: &SavedRun) -> Result<(), StorageError> {
        Store::save_run(self, saved).map_err(failed)
    }

    fn load_run(&self) -> Result<Option<SavedRun>, StorageError> {
        Store::load_run(self).map_err(failed)
    }

    fn run_from_other_version(&self) -> Result<bool, StorageError> {
        Store::run_from_other_version(self).map_err(failed)
    }

    fn clear_run(&mut self) -> Result<(), StorageError> {
        Store::clear_run(self).map_err(failed)
    }

    fn best(&self, n: usize) -> Result<Vec<ScoreEntry>, StorageError> {
        Store::best(self, n).map_err(failed)
    }

    fn runs(&self) -> Result<Vec<RunSummary>, StorageError> {
        Store::runs(self).map_err(failed)
    }

    fn count(&self) -> Result<i64, StorageError> {
        Store::count(self).map_err(failed)
    }

    fn run_log(&self, id: i64) -> Result<Option<RunLog>, StorageError> {
        Store::run_log(self, id).map_err(failed)
    }
}

#[cfg(test)]
mod tests;
