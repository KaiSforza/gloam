use super::*;
use gloam_core::card::CardId;
use gloam_core::run::{Run, RunMode};
use gloam_middle::save::SAVE_VERSION;

fn a_run() -> Run {
    let mut r = Run::new("K7QM-X2PA".parse().unwrap());
    r.offers.clear();
    let start = r.map.start_nodes()[0];
    r.enter_node(start).unwrap();
    r.gold = 5;
    r.deck.push(CardId::Cut.into());
    r
}

#[test]
fn a_run_is_saved_with_all_its_parts() {
    let mut store = Store::open_in_memory().unwrap();
    let rec = a_run().record(300);
    let id = store.save(&rec).unwrap();
    let q = |sql: &str| -> i64 { store.conn().query_row(sql, [], |r| r.get(0)).unwrap() };
    assert_eq!(q("SELECT COUNT(*) FROM runs"), 1);
    assert_eq!(q("SELECT secs FROM runs"), 300);
    assert_eq!(q("SELECT gold FROM runs"), 5);
    assert_eq!(q("SELECT COUNT(*) FROM deck") as usize, rec.deck.len());
    assert_eq!(q("SELECT COUNT(*) FROM relics"), 1);
    assert_eq!(
        q("SELECT COUNT(*) FROM score_lines") as usize,
        rec.score.lines.len()
    );
    // The `history` table is kept for old databases but no longer written.
    assert!(!rec.history.is_empty());
    assert_eq!(q("SELECT COUNT(*) FROM history"), 0);
    assert_eq!(
        q(&format!("SELECT COUNT(*) FROM deck WHERE run_id = {id}")) as usize,
        rec.deck.len()
    );
}

#[test]
fn two_stores_on_one_file_can_both_write() {
    let dir = scratch("two");
    let path = dir.join("two.db");
    let mut a = Store::open(&path).unwrap();
    let mut b = Store::open(&path).unwrap();
    a.save(&a_run().record(60)).unwrap();
    b.save(&a_run().record(70)).unwrap();
    a.save(&a_run().record(80)).unwrap();
    assert_eq!(a.count().unwrap(), 3);
    assert_eq!(b.count().unwrap(), 3);
    let mode: String = a
        .conn()
        .pragma_query_value(None, "journal_mode", |r| r.get(0))
        .unwrap();
    assert_eq!(mode, "wal");

    // A reader with a transaction open does not block a writer in WAL mode. In rollback
    // mode the commit needs the reader gone, and with no wait it fails at once.
    a.conn().busy_timeout(std::time::Duration::ZERO).unwrap();
    b.conn().execute_batch("BEGIN").unwrap();
    assert_eq!(b.count().unwrap(), 3);
    a.save(&a_run().record(90))
        .expect("a writer is not blocked by an open reader");
    assert_eq!(b.count().unwrap(), 3, "the reader keeps its snapshot");
    b.conn().execute_batch("COMMIT").unwrap();
    assert_eq!(b.count().unwrap(), 4);

    // A writer that finds the file locked by another writer waits for it.
    a.conn().execute_batch("BEGIN IMMEDIATE").unwrap();
    let waiter = std::thread::spawn(move || {
        b.save(&a_run().record(100)).unwrap();
        b
    });
    std::thread::sleep(std::time::Duration::from_millis(150));
    a.conn().execute_batch("COMMIT").unwrap();
    let b = waiter.join().expect("the second writer waited and saved");
    assert_eq!(a.count().unwrap(), 5);
    drop((a, b));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_best_runs_come_back_sorted_and_limited() {
    let mut store = Store::open_in_memory().unwrap();
    for rooms in [3, 9, 1, 6] {
        let mut r = a_run();
        r.stats.rooms = rooms;
        store.save(&r.record(60)).unwrap();
    }
    let best = store.best(3).unwrap();
    assert_eq!(
        best.iter().map(|e| e.rooms).collect::<Vec<_>>(),
        vec![9, 6, 3]
    );
    assert_eq!(store.count().unwrap(), 4);
    assert!(!best[0].won);
}

#[test]
fn the_history_reads_every_run_back_newest_first() {
    let mut store = Store::open_in_memory().unwrap();
    assert!(store.runs().unwrap().is_empty());
    for rooms in [3, 9] {
        let mut r = a_run();
        r.stats.rooms = rooms;
        store.save(&r.record(60 * rooms as u64)).unwrap();
    }
    let runs = store.runs().unwrap();
    assert_eq!(runs.len(), 2);
    assert_eq!(runs[0].rooms, 9, "newest first");
    assert_eq!(runs[1].secs, 180);
    let rec = a_run().record(1);
    assert_eq!(runs[0].lines.len(), rec.score.lines.len());
    assert_eq!(runs[0].deck.len(), rec.deck.len());
    assert_eq!(runs[0].relics, rec.relics);
    assert_eq!(runs[0].seed, "K7QM-X2PA");
    assert!(runs[0].finished_at > 0);
}

#[test]
fn the_run_in_progress_is_kept_replaced_and_cleared() {
    let mut store = Store::open_in_memory().unwrap();
    assert!(store.load_run().unwrap().is_none());
    let mut run = a_run();
    store.save_run(&SavedRun::new(run.clone(), 5_000)).unwrap();
    run.gold = 77;
    store.save_run(&SavedRun::new(run.clone(), 9_000)).unwrap();
    let q = |sql: &str| -> i64 { store.conn().query_row(sql, [], |r| r.get(0)).unwrap() };
    assert_eq!(
        q("SELECT COUNT(*) FROM saved_run"),
        1,
        "only one run is kept"
    );
    let back = store.load_run().unwrap().unwrap();
    assert_eq!(back.run_ms, 9_000);
    assert_eq!(back.run.gold, 77);
    assert_eq!(back.run.seed, run.seed);
    assert_eq!(back.run.deck, run.deck);
    assert_eq!(back.run.map, run.map);
    assert_eq!(back.run.position, run.position);
    store.clear_run().unwrap();
    assert!(store.load_run().unwrap().is_none());
}

#[test]
fn a_witch_save_keeps_her_new_card_and_relic_ids() {
    use gloam_core::card::CardRef;
    use gloam_core::character::Character;
    use gloam_core::relic::RelicId;

    let mut store = Store::open_in_memory().unwrap();
    let mut run = Run::with_character("K7QM-X2PA".parse().unwrap(), Character::Witch);
    run.deck.push(CardRef::upgraded(CardId::Sporeglass));
    run.relics.push(RelicId::HollowAcorn);
    store.save_run(&SavedRun::new(run.clone(), 500)).unwrap();
    let saved = store.load_run().unwrap().unwrap();
    assert_eq!(saved.run.character, Character::Witch);
    assert_eq!(saved.run.deck, run.deck);
    assert_eq!(saved.run.relics, run.relics);
}

#[test]
fn a_save_from_another_layout_is_left_behind() {
    let mut store = Store::open_in_memory().unwrap();
    let mut saved = SavedRun::new(a_run(), 1);
    store.save_run(&saved).unwrap();
    assert!(store.load_run().unwrap().is_some());
    saved.version = SAVE_VERSION + 1;
    store.save_run(&saved).unwrap();
    assert!(store.load_run().unwrap().is_none());
    assert!(store.run_from_other_version().unwrap());
}

#[test]
fn a_damaged_save_is_not_told_as_another_version() {
    let store = Store::open_in_memory().unwrap();
    store
        .conn()
        .execute(
            "INSERT INTO saved_run (id, saved_at, state) VALUES (1, 0, '{not json')",
            [],
        )
        .unwrap();
    assert!(!store.run_from_other_version().unwrap());
}

#[test]
fn a_saved_run_this_version_cannot_read_is_ignored() {
    let mut store = Store::open_in_memory().unwrap();
    store
        .conn()
        .execute(
            "INSERT INTO saved_run (id, saved_at, state) VALUES (1, 0, '{\"old\":1}')",
            [],
        )
        .unwrap();
    assert!(store.load_run().unwrap().is_none());
    store.clear_run().unwrap();
}

#[test]
fn a_saved_run_this_version_cannot_read_is_kept_aside_before_it_goes() {
    let backup = |store: &Store| -> Vec<String> {
        let mut stmt = store
            .conn()
            .prepare("SELECT state FROM saved_run_backup")
            .unwrap();
        stmt.query_map([], |r| r.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect()
    };
    let put = |store: &Store, text: &str| {
        store
            .conn()
            .execute(
                "INSERT OR REPLACE INTO saved_run (id, saved_at, state) VALUES (1, 0, ?1)",
                [text],
            )
            .unwrap();
    };
    // Replaced by a save.
    let mut store = Store::open_in_memory().unwrap();
    put(&store, "{\"old\":1}");
    store.save_run(&SavedRun::new(a_run(), 1)).unwrap();
    assert_eq!(backup(&store), ["{\"old\":1}"]);
    assert!(store.load_run().unwrap().is_some());
    // Saving again, and a later unreadable text, keep the first copy.
    store.save_run(&SavedRun::new(a_run(), 2)).unwrap();
    put(&store, "{\"newer\":2}");
    store.save_run(&SavedRun::new(a_run(), 3)).unwrap();
    assert_eq!(backup(&store), ["{\"old\":1}"]);
    // Deleted by a clear.
    let mut store = Store::open_in_memory().unwrap();
    put(&store, "damaged");
    store.clear_run().unwrap();
    assert_eq!(backup(&store), ["damaged"]);
    assert!(store.load_run().unwrap().is_none());
    // A save that reads leaves no copy (the table is not even made).
    let mut store = Store::open_in_memory().unwrap();
    store.save_run(&SavedRun::new(a_run(), 1)).unwrap();
    store.save_run(&SavedRun::new(a_run(), 2)).unwrap();
    store.clear_run().unwrap();
    let tables: i64 = store
        .conn()
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE name = 'saved_run_backup'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(tables, 0);
}

#[test]
fn a_backup_that_fails_leaves_the_unreadable_run_where_it_is() {
    let mut store = Store::open_in_memory().unwrap();
    store
        .conn()
        .execute_batch(
            "INSERT INTO saved_run (id, saved_at, state) VALUES (1, 0, 'damaged');
             CREATE VIEW saved_run_backup AS SELECT 1 AS id, 0 AS saved_at, 'x' AS state;",
        )
        .unwrap();
    assert!(store.save_run(&SavedRun::new(a_run(), 1)).is_err());
    assert!(store.clear_run().is_err());
    let kept: String = store
        .conn()
        .query_row("SELECT state FROM saved_run WHERE id = 1", [], |r| r.get(0))
        .unwrap();
    assert_eq!(kept, "damaged");
}

#[test]
fn the_saved_run_is_checked_once_per_store() {
    let mut store = Store::open_in_memory().unwrap();
    store.save_run(&SavedRun::new(a_run(), 1)).unwrap();
    // Text put there behind the store's back is not looked at again.
    store
        .conn()
        .execute("UPDATE saved_run SET state = 'damaged'", [])
        .unwrap();
    store.save_run(&SavedRun::new(a_run(), 2)).unwrap();
    let tables: i64 = store
        .conn()
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE name = 'saved_run_backup'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(tables, 0);
}

#[test]
fn a_side_file_that_cannot_move_puts_the_database_back() {
    let dir = scratch("move-aside");
    let path = dir.join("gloam.db");
    let target = dir.join("gloam.db.bak-1");
    std::fs::write(&path, b"main").unwrap();
    std::fs::write(dir.join("gloam.db-journal"), b"journal").unwrap();
    std::fs::write(dir.join("gloam.db-wal"), b"wal").unwrap();
    let failing = |from: &Path, to: &Path| {
        if from.to_string_lossy().ends_with("-wal") {
            Err(std::io::Error::other("no"))
        } else {
            std::fs::rename(from, to)
        }
    };
    assert!(move_aside(&path, &target, &failing).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), b"main");
    assert_eq!(
        std::fs::read(dir.join("gloam.db-journal")).unwrap(),
        b"journal"
    );
    assert_eq!(std::fs::read(dir.join("gloam.db-wal")).unwrap(), b"wal");
    assert!(!target.exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_save_that_does_not_hold_together_reads_as_no_save_and_is_kept_aside() {
    let mut value = serde_json::to_value(SavedRun::new(a_run(), 1)).unwrap();
    value["run"]["position"] = 99_999.into();
    let text = value.to_string();
    let mut store = Store::open_in_memory().unwrap();
    store
        .conn()
        .execute(
            "INSERT INTO saved_run (id, saved_at, state) VALUES (1, 0, ?1)",
            [&text],
        )
        .unwrap();
    assert!(store.load_run().unwrap().is_none());
    store.save_run(&SavedRun::new(a_run(), 2)).unwrap();
    let kept: String = store
        .conn()
        .query_row("SELECT state FROM saved_run_backup", [], |r| r.get(0))
        .unwrap();
    assert_eq!(kept, text);
    let why: String = store
        .conn()
        .query_row("SELECT why FROM saved_run_backup_why", [], |r| r.get(0))
        .unwrap();
    assert!(why.starts_with("refused: position 99999"), "{why}");
    assert!(store.load_run().unwrap().is_some());
}

#[test]
fn no_reason_is_stored_for_a_text_that_was_not_kept() {
    let mut store = Store::open_in_memory().unwrap();
    // A copy from an earlier build: it has a row, and no reason table.
    store
        .conn()
        .execute_batch(
            "CREATE TABLE saved_run_backup (
                 id INTEGER PRIMARY KEY CHECK (id = 1),
                 saved_at INTEGER NOT NULL,
                 state TEXT NOT NULL);
             INSERT INTO saved_run_backup VALUES (1, 0, 'first');
             INSERT INTO saved_run (id, saved_at, state) VALUES (1, 0, 'second');",
        )
        .unwrap();
    store.save_run(&SavedRun::new(a_run(), 1)).unwrap();
    let tables: i64 = store
        .conn()
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE name = 'saved_run_backup_why'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(tables, 0);
    let kept: String = store
        .conn()
        .query_row("SELECT state FROM saved_run_backup", [], |r| r.get(0))
        .unwrap();
    assert_eq!(kept, "first");
}

#[test]
fn a_file_keeps_its_runs_between_openings() {
    let dir = std::env::temp_dir().join(format!("gloam-store-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("gloam.db");
    let _ = std::fs::remove_file(&path);
    {
        let mut s = Store::open(&path).unwrap();
        s.save(&a_run().record(10)).unwrap();
    }
    let s = Store::open(&path).unwrap();
    assert_eq!(s.count().unwrap(), 1);
    assert_eq!(s.best(5).unwrap()[0].secs, 10);
    let _ = std::fs::remove_dir_all(&dir);
}

fn env<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<OsString> + 'a {
    move |k| {
        pairs
            .iter()
            .find(|(name, _)| *name == k)
            .map(|(_, v)| OsString::from(v))
    }
}

#[test]
fn the_database_goes_where_the_flag_then_the_variable_then_the_data_dir_say() {
    let all = [
        ("GLOAM_DB", "/var/g.db"),
        ("XDG_DATA_HOME", "/x"),
        ("HOME", "/h"),
    ];
    let flag = Some(PathBuf::from("/flag.db"));
    assert_eq!(db_path(flag, env(&all)).unwrap(), Path::new("/flag.db"));
    assert_eq!(db_path(None, env(&all)).unwrap(), Path::new("/var/g.db"));
    assert_eq!(
        db_path(None, env(&all[1..])).unwrap(),
        Path::new("/x/gloam/gloam.db")
    );
    assert_eq!(
        db_path(None, env(&all[2..])).unwrap(),
        Path::new("/h/.local/share/gloam/gloam.db")
    );
    // Empty values count as unset.
    let empty = [("GLOAM_DB", ""), ("XDG_DATA_HOME", ""), ("HOME", "/h")];
    assert_eq!(
        db_path(None, env(&empty)).unwrap(),
        Path::new("/h/.local/share/gloam/gloam.db")
    );
    assert!(db_path(None, env(&[])).is_err());
}

#[test]
fn a_directory_is_given_a_database_file_and_missing_ones_are_made() {
    let dir = std::env::temp_dir().join(format!("gloam-dir-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let got = db_path(Some(dir.clone()), env(&[])).unwrap();
    assert_eq!(got, dir.join("gloam.db"));
    // A directory that doesn't exist yet is created on opening.
    let deep = dir.join("a/b/saves.db");
    let s = Store::open(&deep).unwrap();
    assert_eq!(s.count().unwrap(), 0);
    assert!(deep.exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_quick_run_keeps_its_mode_in_the_records() {
    use gloam_core::run::RunMode;
    let mut store = Store::open_in_memory().unwrap();
    let mut quick = Run::with_mode(
        "K7QM-X2PA".parse().unwrap(),
        gloam_core::character::Character::Haunter,
        RunMode::Quick,
    );
    quick.offers.clear();
    store.save(&quick.record(30)).unwrap();
    store.save(&a_run().record(60)).unwrap();
    let runs = store.runs().unwrap();
    assert_eq!(runs[0].mode, RunMode::Normal, "newest first");
    assert_eq!(runs[1].mode, RunMode::Quick);
    let modes: Vec<RunMode> = store.best(5).unwrap().iter().map(|e| e.mode).collect();
    assert!(modes.contains(&RunMode::Quick) && modes.contains(&RunMode::Normal));
    let text: String = store
        .conn()
        .query_row("SELECT mode FROM runs WHERE id = 1", [], |r| r.get(0))
        .unwrap();
    assert_eq!(text, "quick");
}

#[test]
fn a_database_from_before_modes_opens_and_reads_as_normal() {
    use gloam_core::run::RunMode;
    let dir = std::env::temp_dir().join(format!("gloam-mode-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("old.db");
    {
        let old = Connection::open(&path).unwrap();
        old.execute_batch(SCHEMA).unwrap();
        old.execute_batch(SAVED_SCHEMA).unwrap();
        old.execute_batch(
            "INSERT INTO runs (finished_at, seed, won, endless, score, secs, act, rooms,
                               enemies, elites, bosses, hp, max_hp, gold)
             VALUES (1, 'K7QM-X2PA', 0, 0, 50, 60, 1, 5, 2, 0, 0, 10, 60, 7);",
        )
        .unwrap();
        old.pragma_update(None, "user_version", 2).unwrap();
    }
    let mut store = Store::open(&path).unwrap();
    assert_eq!(store.runs().unwrap()[0].mode, RunMode::Normal);
    assert_eq!(store.best(1).unwrap()[0].mode, RunMode::Normal);
    store.save(&a_run().record(9)).unwrap();
    assert_eq!(store.count().unwrap(), 2);
    drop(store);
    let _ = std::fs::remove_dir_all(&dir);
}

fn a_run_with_a_log() -> gloam_core::score::RunRecord {
    use gloam_core::run::{Act, LogEntry};
    let mut rec = a_run().record(60);
    rec.log.push(LogEntry::Fight {
        k: gloam_core::rewards::RoomKind::Normal,
        e: Some(gloam_core::encounter::EncounterId::LeechPair),
        a: vec![Act::Play(0, CardId::Cut, Some(0)), Act::EndTurn],
        t: 1,
    });
    rec
}

#[test]
fn a_finished_runs_log_is_kept_beside_it() {
    let mut store = Store::open_in_memory().unwrap();
    let rec = a_run_with_a_log();
    assert!(rec.replayable && rec.log.len() == 2);
    let id = store.save(&rec).unwrap();
    let runs = store.runs().unwrap();
    let brief = &runs[0].log;
    assert_eq!(
        (brief.entries, brief.fights, brief.turns, brief.cards_played),
        (2, 1, 1, 1)
    );
    assert_eq!(brief.top_cards, vec![("Cut".to_string(), 1)]);
    assert!(brief.replayable && brief.kept);
    let log = store.run_log(id).unwrap().expect("the log");
    assert_eq!(log.entries, rec.log);
    assert_eq!(log.character, rec.character);
    // The history list does not read the log text.
    let n: i64 = store
        .conn()
        .query_row(
            "SELECT COUNT(*) FROM run_log WHERE run_id = ?1",
            [id],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(n, 1);
    assert!(store.run_log(id + 1).unwrap().is_none());
}

#[test]
fn a_run_without_a_log_has_no_log_row_and_a_log_that_is_not_whole_is_not_replayable() {
    let mut store = Store::open_in_memory().unwrap();
    let mut none = a_run().record(1);
    none.log.clear();
    let a = store.save(&none).unwrap();
    let mut partial = a_run_with_a_log();
    partial.replayable = false;
    let b = store.save(&partial).unwrap();
    assert!(store.run_log(a).unwrap().is_none());
    assert!(store.run_log(b).unwrap().is_some());
    let runs = store.runs().unwrap();
    assert_eq!(runs[1].log, gloam_middle::save::LogBrief::default());
    assert!(runs[0].log.kept && !runs[0].log.replayable);
}

#[test]
fn a_database_from_before_logs_opens_upgrades_and_keeps_its_runs() {
    let dir = std::env::temp_dir().join(format!("gloam-log-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("v3.db");
    {
        // The layout of version 3: runs with a mode, the saved run, and no run_log.
        let old = Connection::open(&path).unwrap();
        old.execute_batch(SCHEMA).unwrap();
        old.execute_batch(SAVED_SCHEMA).unwrap();
        old.execute_batch(MODE_SCHEMA).unwrap();
        old.execute_batch(
            "INSERT INTO runs (finished_at, seed, won, endless, score, secs, act, rooms,
                               enemies, elites, bosses, hp, max_hp, gold, mode)
             VALUES (1, 'K7QM-X2PA', 1, 0, 50, 60, 1, 5, 2, 0, 0, 10, 60, 7, 'quick');",
        )
        .unwrap();
        old.pragma_update(None, "user_version", 3).unwrap();
        let has: i64 = old
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE name = 'run_log'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(has, 0);
    }
    let mut store = Store::open(&path).unwrap();
    let version: i32 = store
        .conn()
        .pragma_query_value(None, "user_version", |r| r.get(0))
        .unwrap();
    assert_eq!(version, VERSION);
    let runs = store.runs().unwrap();
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].mode, RunMode::Quick);
    assert!(
        !runs[0].log.kept && runs[0].log.entries == 0,
        "an old run has no log"
    );
    assert!(store.run_log(runs[0].id).unwrap().is_none());
    let id = store.save(&a_run_with_a_log()).unwrap();
    assert!(store.run_log(id).unwrap().is_some());
    drop(store);
    // Opened again, nothing is upgraded twice.
    let store = Store::open(&path).unwrap();
    assert_eq!(store.count().unwrap(), 2);
    drop(store);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_log_is_stored_packed_and_an_old_json_row_still_reads() {
    let mut store = Store::open_in_memory().unwrap();
    let rec = a_run_with_a_log();
    let id = store.save(&rec).unwrap();
    let kind: String = store
        .conn()
        .query_row(
            "SELECT typeof(log) FROM run_log WHERE run_id = ?1",
            [id],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(kind, "blob");
    let json = serde_json::to_string(&rec.log).unwrap();
    let packed: i64 = store
        .conn()
        .query_row(
            "SELECT length(log) FROM run_log WHERE run_id = ?1",
            [id],
            |r| r.get(0),
        )
        .unwrap();
    assert!(
        (packed as usize) * 2 < json.len(),
        "{packed} of {}",
        json.len()
    );
    // A row as version 4 wrote it: the log as JSON text.
    store
        .conn()
        .execute(
            "UPDATE run_log SET log = ?1 WHERE run_id = ?2",
            params![json, id],
        )
        .unwrap();
    assert_eq!(store.run_log(id).unwrap().unwrap().entries, rec.log);
    // A log that can not be read is no log, not an error.
    store
        .conn()
        .execute(
            "UPDATE run_log SET log = ?1 WHERE run_id = ?2",
            params![vec![0xA1u8, 9, 9], id],
        )
        .unwrap();
    assert!(store.run_log(id).unwrap().is_none());
    store
        .conn()
        .execute(
            "UPDATE run_log SET log = ?1 WHERE run_id = ?2",
            params!["{not json", id],
        )
        .unwrap();
    assert!(store.run_log(id).unwrap().is_none());
}

#[test]
fn a_version_4_database_upgrades_to_5_and_keeps_its_runs_with_unknown_rules() {
    let dir = std::env::temp_dir().join(format!("gloam-rules-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("v4.db");
    {
        let old = Connection::open(&path).unwrap();
        old.execute_batch(SCHEMA).unwrap();
        old.execute_batch(SAVED_SCHEMA).unwrap();
        old.execute_batch(MODE_SCHEMA).unwrap();
        old.execute_batch(LOG_SCHEMA).unwrap();
        old.execute(
            "INSERT INTO runs (finished_at, seed, won, endless, score, secs, act, rooms, enemies,
                               elites, bosses, hp, max_hp, gold)
             VALUES (1, 'K7QM-X2PA', 0, 0, 10, 20, 1, 2, 0, 0, 0, 5, 70, 9)",
            [],
        )
        .unwrap();
        old.pragma_update(None, "user_version", 4).unwrap();
    }
    let mut store = Store::open(&path).unwrap();
    assert_eq!(version_of(&path), 5);
    let runs = store.runs().unwrap();
    assert_eq!((runs.len(), runs[0].score), (1, 10));
    assert_eq!((runs[0].rules.as_str(), runs[0].rules_rev), ("", 0));
    // A new run carries the stamps, and its log's read back with them.
    let rec = a_run_with_a_log();
    assert_eq!(rec.rules_rev, gloam_core::RULES_REV);
    let id = store.save(&rec).unwrap();
    let runs = store.runs().unwrap();
    assert_eq!(runs[0].rules, gloam_core::RULES_VERSION);
    assert_eq!(runs[0].rules_rev, gloam_core::RULES_REV);
    assert!(runs[0].log.replayable);
    let log = store.run_log(id).unwrap().unwrap();
    assert_eq!(
        (log.rules, log.rules_rev),
        (rec.rules.clone(), rec.rules_rev)
    );
    // A log of other rules is whole, kept, and not replayable.
    let mut other = rec;
    other.rules_rev += 1;
    store.save(&other).unwrap();
    let runs = store.runs().unwrap();
    assert!(runs[0].log.kept && !runs[0].log.replayable);
    assert!(runs[1].log.replayable);
    drop(store);
    let _ = std::fs::remove_dir_all(&dir);
}

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("gloam-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn version_of(path: &Path) -> i32 {
    Connection::open(path)
        .unwrap()
        .pragma_query_value(None, "user_version", |r| r.get(0))
        .unwrap()
}

fn tables_of(path: &Path) -> Vec<String> {
    let db = Connection::open(path).unwrap();
    let mut stmt = db
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name")
        .unwrap();
    stmt.query_map([], |r| r.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

#[test]
fn a_newer_database_is_refused_and_left_alone() {
    let dir = scratch("newer");
    let path = dir.join("n.db");
    {
        let db = Connection::open(&path).unwrap();
        db.execute_batch(SCHEMA).unwrap();
        db.execute_batch(SAVED_SCHEMA).unwrap();
        db.pragma_update(None, "user_version", 99).unwrap();
    }
    let before = std::fs::read(&path).unwrap();
    let tables = tables_of(&path);
    match Store::open(&path) {
        Err(StoreError::Newer { found, supported }) => {
            assert_eq!((found, supported), (99, VERSION))
        }
        other => panic!("expected Newer, got {:?}", other.map(|_| ())),
    }
    assert_eq!(version_of(&path), 99);
    assert_eq!(tables_of(&path), tables);
    assert_eq!(std::fs::read(&path).unwrap(), before);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_version_3_database_opens_twice() {
    let dir = scratch("v3twice");
    let path = dir.join("v3.db");
    {
        let old = Connection::open(&path).unwrap();
        old.execute_batch(SCHEMA).unwrap();
        old.execute_batch(SAVED_SCHEMA).unwrap();
        old.execute_batch(MODE_SCHEMA).unwrap();
        old.execute_batch(
            "INSERT INTO runs (finished_at, seed, won, endless, score, secs, act, rooms,
                               enemies, elites, bosses, hp, max_hp, gold, mode)
             VALUES (1, 'K7QM-X2PA', 1, 0, 50, 60, 1, 5, 2, 0, 0, 10, 60, 7, 'quick');",
        )
        .unwrap();
        old.pragma_update(None, "user_version", 3).unwrap();
    }
    drop(Store::open(&path).unwrap());
    assert_eq!(version_of(&path), VERSION);
    let store = Store::open(&path).unwrap();
    assert_eq!(store.count().unwrap(), 1);
    assert_eq!(version_of(&path), VERSION);
    drop(store);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_failed_migration_rolls_back_all_of_it() {
    let dir = scratch("rollback");
    let path = dir.join("half.db");
    {
        // Version 1, but the mode column is already there: the step to
        // version 3 fails, after the step to version 2 has made `saved_run`.
        let old = Connection::open(&path).unwrap();
        old.execute_batch(SCHEMA).unwrap();
        old.execute_batch(MODE_SCHEMA).unwrap();
        old.pragma_update(None, "user_version", 1).unwrap();
    }
    assert!(Store::open(&path).is_err());
    assert_eq!(version_of(&path), 1);
    let tables = tables_of(&path);
    assert!(!tables.contains(&"saved_run".to_string()), "{tables:?}");
    assert!(!tables.contains(&"run_log".to_string()), "{tables:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn user_version_is_rolled_back_with_the_transaction() {
    let dir = scratch("uvtx");
    let path = dir.join("v.db");
    let mut db = Connection::open(&path).unwrap();
    {
        let tx = db.transaction().unwrap();
        tx.pragma_update(None, "user_version", 7).unwrap();
        let inside: i32 = tx
            .pragma_query_value(None, "user_version", |r| r.get(0))
            .unwrap();
        assert_eq!(inside, 7);
    }
    let after: i32 = db
        .pragma_query_value(None, "user_version", |r| r.get(0))
        .unwrap();
    assert_eq!(after, 0);
    drop(db);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_file_that_is_not_a_database_is_an_error_and_untouched() {
    let dir = scratch("notdb");
    let path = dir.join("junk.db");
    let junk = b"this is not a database, it is a note to self. ".repeat(20);
    std::fs::write(&path, &junk).unwrap();
    match Store::open(&path) {
        Err(StoreError::Broken(_)) => {}
        other => panic!("expected Broken, got {:?}", other.map(|_| ())),
    }
    assert_eq!(std::fs::read(&path).unwrap(), junk);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_fresh_file_is_made_at_the_current_version() {
    let dir = scratch("fresh");
    let path = dir.join("f.db");
    drop(Store::open(&path).unwrap());
    assert_eq!(version_of(&path), VERSION);
    let tables = tables_of(&path);
    for t in ["runs", "saved_run", "run_log", "history"] {
        assert!(tables.contains(&t.to_string()), "{t} in {tables:?}");
    }
    // Opened again at the current version, nothing changes.
    drop(Store::open(&path).unwrap());
    assert_eq!(version_of(&path), VERSION);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn replacing_a_database_keeps_the_old_bytes_and_never_overwrites_a_backup() {
    let dir = scratch("replace");
    let path = dir.join("gloam.db");
    {
        let db = Connection::open(&path).unwrap();
        db.execute_batch(SCHEMA).unwrap();
        db.pragma_update(None, "user_version", 99).unwrap();
    }
    let old = std::fs::read(&path).unwrap();
    let (store, backup) = Store::open_replacing(&path).unwrap();
    let backup = backup.expect("a backup");
    assert_eq!(store.count().unwrap(), 0);
    drop(store);
    assert_eq!(version_of(&path), VERSION);
    assert_eq!(std::fs::read(&backup).unwrap(), old);
    assert!(
        backup
            .file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("gloam.db.bak-")
    );
    // A second time: the first backup stays as it was, the new one is another file.
    let first = std::fs::read(&backup).unwrap();
    let (store, again) = Store::open_replacing(&path).unwrap();
    drop(store);
    let again = again.expect("a second backup");
    assert_ne!(again, backup);
    assert_eq!(std::fs::read(&backup).unwrap(), first);
    assert_eq!(version_of(&again), VERSION);
    // No file, no backup.
    let (store, none) = Store::open_replacing(dir.join("new.db")).unwrap();
    drop(store);
    assert!(none.is_none());
    let _ = std::fs::remove_dir_all(&dir);
}
