use super::*;
use crate::save::SAVE_VERSION;
use gloam_core::run::{Run, RunMode};
use std::collections::HashMap;

#[derive(Default)]
struct Map(HashMap<String, String>);

impl KeyValue for Map {
    fn get(&self, key: &str) -> Result<Option<String>, StorageError> {
        Ok(self.0.get(key).cloned())
    }
    fn set(&mut self, key: &str, value: &str) -> Result<(), StorageError> {
        self.0.insert(key.into(), value.into());
        Ok(())
    }
    fn remove(&mut self, key: &str) -> Result<(), StorageError> {
        self.0.remove(key);
        Ok(())
    }
    fn now_secs(&self) -> i64 {
        1234
    }
}

fn a_run(rooms: u32) -> Run {
    let mut r = Run::new("K7QM-X2PA".parse().unwrap());
    r.stats.rooms = rooms;
    r
}

#[test]
fn a_saved_run_comes_back() {
    let mut s = JsonStorage::new(Map::default());
    assert!(s.load_run().unwrap().is_none());
    s.save_run(&SavedRun::new(a_run(2), 4000)).unwrap();
    let back = s.load_run().unwrap().unwrap();
    assert_eq!(back.run_ms, 4000);
    assert_eq!(back.run.seed, a_run(2).seed);
    s.clear_run().unwrap();
    assert!(s.load_run().unwrap().is_none());
}

#[test]
fn another_version_or_damage_reads_as_nothing() {
    let mut s = JsonStorage::new(Map::default());
    s.save_run(&SavedRun::new(a_run(1), 1)).unwrap();
    let text = s.kv().get(RUN_KEY).unwrap().unwrap();
    let old = text.replacen(&format!("\"version\":{SAVE_VERSION}"), "\"version\":1", 1);
    assert_ne!(old, text);
    s.kv.set(RUN_KEY, &old).unwrap();
    assert!(s.load_run().unwrap().is_none());
    // Another version is told to the player; damage is not.
    assert!(s.run_from_other_version().unwrap());
    s.kv.set(RUN_KEY, "{not json").unwrap();
    assert!(s.load_run().unwrap().is_none());
    assert!(!s.run_from_other_version().unwrap());
    s.kv.set(RUN_KEY, &text).unwrap();
    assert!(!s.run_from_other_version().unwrap());
    s.kv.set(RUN_KEY, "{not json").unwrap();
    s.kv.set(HISTORY_KEY, "[[[").unwrap();
    assert_eq!(s.count().unwrap(), 0);
    assert!(s.runs().unwrap().is_empty());
    // A damaged history does not stop the next run from being kept.
    s.record(&a_run(1).record(5)).unwrap();
    assert_eq!(s.count().unwrap(), 1);
}

#[test]
fn finished_runs_are_listed_newest_first_and_best_is_derived() {
    let mut s = JsonStorage::new(Map::default());
    for rooms in [3, 9, 1, 6] {
        s.record(&a_run(rooms).record(60)).unwrap();
    }
    let runs = s.runs().unwrap();
    assert_eq!(runs.iter().map(|r| r.id).collect::<Vec<_>>(), [4, 3, 2, 1]);
    assert_eq!(runs[0].rooms, 6);
    assert_eq!(runs[0].finished_at, 1234);
    assert!(!runs[0].deck.is_empty());
    let best = s.best(3).unwrap();
    assert_eq!(best.iter().map(|e| e.rooms).collect::<Vec<_>>(), [9, 6, 3]);
    assert_eq!(s.count().unwrap(), 4);
}

#[test]
fn the_oldest_runs_go_past_the_cap() {
    let mut s = JsonStorage::new(Map::default());
    for _ in 0..MAX_RUNS + 5 {
        s.record(&a_run(1).record(1)).unwrap();
    }
    assert_eq!(s.count().unwrap(), MAX_RUNS as i64);
    let runs = s.runs().unwrap();
    assert_eq!(runs[0].id, MAX_RUNS as i64 + 5);
    assert_eq!(runs.last().unwrap().id, 6);
}

fn a_run_with_a_log(rooms: u32) -> RunRecord {
    let mut r = a_run(rooms);
    r.offers.clear();
    let start = r.map.start_nodes()[0];
    r.enter_node(start).unwrap();
    r.record(60)
}

#[test]
fn a_finished_runs_log_is_kept_under_its_own_key() {
    let mut s = JsonStorage::new(Map::default());
    let rec = a_run_with_a_log(2);
    assert!(!rec.log.is_empty() && rec.replayable);
    let id = s.record(&rec).unwrap();
    let log = s.run_log(id).unwrap().expect("a log");
    assert_eq!(log.entries, rec.log);
    assert_eq!(log.character, rec.character);
    let runs = s.runs().unwrap();
    assert!(runs[0].log.kept && runs[0].log.replayable);
    assert_eq!(runs[0].log.entries, rec.log.len());
    // The list itself carries no log, only the numbers.
    assert!(
        !s.kv()
            .get(HISTORY_KEY)
            .unwrap()
            .unwrap()
            .contains("\"fight\"")
    );
    assert!(s.kv().get(&format!("{LOG_KEY}.{id}")).unwrap().is_some());
    // A run with no log has none.
    let mut bare = a_run(1).record(5);
    bare.log.clear();
    let id = s.record(&bare).unwrap();
    assert!(s.run_log(id).unwrap().is_none());
    assert!(!s.runs().unwrap()[0].log.kept);
}

#[test]
fn only_the_newest_logs_that_fit_the_budget_are_kept() {
    let probe = {
        let mut s = JsonStorage::new(Map::default());
        s.record(&a_run_with_a_log(0)).unwrap();
        s.runs().unwrap()[0].log.bytes
    };
    assert!(probe > 0);
    // Room for three and a half logs.
    let mut s = JsonStorage::new(Map::default()).with_log_budget(probe * 7 / 2);
    for rooms in 0..6 {
        s.record(&a_run_with_a_log(rooms)).unwrap();
    }
    let runs = s.runs().unwrap(); // newest first
    assert_eq!(runs.len(), 6);
    for (n, r) in runs.iter().enumerate() {
        let kept = n < 3;
        assert_eq!(r.log.kept, kept, "run {n}");
        assert_eq!(r.log.replayable, kept, "run {n}");
        assert_eq!(s.run_log(r.id).unwrap().is_some(), kept, "run {n}");
        // What the log held is still told.
        assert!(r.log.entries > 0);
    }
    let keys = s.kv().0.keys().filter(|k| k.starts_with(LOG_KEY)).count();
    assert_eq!(keys, 3);
}

#[test]
fn a_log_that_is_bigger_than_the_whole_budget_is_not_kept() {
    let mut s = JsonStorage::new(Map::default()).with_log_budget(10);
    let id = s.record(&a_run_with_a_log(1)).unwrap();
    assert!(s.run_log(id).unwrap().is_none());
    assert!(!s.runs().unwrap()[0].log.kept);
    assert_eq!(
        s.kv().0.keys().filter(|k| k.starts_with(LOG_KEY)).count(),
        0
    );
}

#[test]
fn the_default_budget_keeps_the_logs_of_every_run_the_history_holds() {
    // A packed log of a long run is 2 to 3 KB of text, and the budget holds that for every run.
    const { assert!(LOG_BUDGET / MAX_RUNS >= 3000) };
    let mut s = JsonStorage::new(Map::default());
    for rooms in 0..(MAX_RUNS as u32 + 5) {
        s.record(&a_run_with_a_log(rooms)).unwrap();
    }
    let runs = s.runs().unwrap();
    assert_eq!(runs.len(), MAX_RUNS);
    assert!(runs.iter().all(|r| r.log.kept && r.log.replayable));
    // A run that falls off the history takes its log along.
    let keys = s.kv().0.keys().filter(|k| k.starts_with(LOG_KEY)).count();
    assert_eq!(keys, MAX_RUNS);
}

#[test]
fn a_log_is_kept_packed_and_the_old_json_kind_still_reads() {
    use gloam_core::card::CardId;
    use gloam_core::rewards::RoomKind;
    use gloam_core::run::{Act, LogEntry};
    let entries = vec![
        LogEntry::Node(1),
        LogEntry::Fight {
            k: RoomKind::Normal,
            e: Some(gloam_core::encounter::EncounterId::LeechPair),
            a: (0..40)
                .map(|i| Act::Play(i % 5, CardId::Cut, Some(0)))
                .collect(),
            t: 8,
        },
    ];
    let log = RunLog {
        character: gloam_core::character::Character::Keeper,
        entries,
        rules: String::new(),
        rules_rev: 0,
    };
    let text = encode_log(&log);
    assert!(text.starts_with("2:Keeper:") && text.is_ascii());
    assert!(text.len() * 4 < serde_json::to_string(&log).unwrap().len());
    assert_eq!(decode_log(&text), Some(log.clone()));
    // What older versions wrote.
    let old = serde_json::to_string(&log).unwrap();
    assert!(old.starts_with('{'));
    assert_eq!(decode_log(&old), Some(log));
    // Damage reads as no log.
    for bad in [
        "",
        "2:",
        "2:Keeper",
        "2:Nobody:AAAA",
        "2:Keeper:!!!",
        "2:Keeper:AAAA",
        "3:x",
        "{",
    ] {
        assert_eq!(decode_log(bad), None, "{bad:?}");
    }
    // An old entry in the store is read, and counts toward the budget by its text.
    let mut s = JsonStorage::new(Map::default());
    let id = s.record(&a_run_with_a_log(1)).unwrap();
    let mut rec = a_run_with_a_log(1);
    rec.log = decode_log(&old).unwrap().entries;
    s.kv.set(&format!("{LOG_KEY}.{id}"), &old).unwrap();
    assert_eq!(s.run_log(id).unwrap().unwrap().entries, rec.log);
}

#[test]
fn a_history_from_before_logs_still_reads() {
    let mut s = JsonStorage::new(Map::default());
    s.record(&a_run(4).record(5)).unwrap();
    // Take the log brief out of the stored text, as an older version wrote it.
    let text = s.kv().get(HISTORY_KEY).unwrap().unwrap();
    let mut value: serde_json::Value = serde_json::from_str(&text).unwrap();
    value["runs"][0]
        .as_object_mut()
        .unwrap()
        .remove("log")
        .unwrap();
    s.kv.set(HISTORY_KEY, &value.to_string()).unwrap();
    let runs = s.runs().unwrap();
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].rooms, 4);
    assert_eq!(runs[0].log, crate::save::LogBrief::default());
    assert!(s.run_log(runs[0].id).unwrap().is_none());
}

#[test]
fn a_log_that_does_not_fit_leaves_the_run_kept_without_it() {
    struct Full(Map);
    impl KeyValue for Full {
        fn get(&self, key: &str) -> Result<Option<String>, StorageError> {
            self.0.get(key)
        }
        fn set(&mut self, key: &str, value: &str) -> Result<(), StorageError> {
            if key.starts_with(LOG_KEY) {
                return Err(StorageError("quota".into()));
            }
            self.0.set(key, value)
        }
        fn remove(&mut self, key: &str) -> Result<(), StorageError> {
            self.0.remove(key)
        }
    }
    let mut s = JsonStorage::new(Full(Map::default()));
    let id = s.record(&a_run_with_a_log(1)).unwrap();
    assert_eq!(s.count().unwrap(), 1);
    assert!(s.run_log(id).unwrap().is_none());
    assert!(!s.runs().unwrap()[0].log.kept);
}

#[test]
fn history_text_that_is_empty_is_no_history_and_damage_is_not() {
    assert_eq!(decode_history(""), Ok(Vec::new()));
    assert_eq!(decode_history("  \n"), Ok(Vec::new()));
    assert_eq!(decode_history("[[["), Err(Undecodable));
    assert_eq!(
        decode_history("{\"version\":2,\"runs\":[]}"),
        Err(Undecodable)
    );
    assert_eq!(
        decode_history("{\"version\":1,\"runs\":[]}"),
        Ok(Vec::new())
    );
}

#[test]
fn a_damaged_history_is_copied_aside_before_the_first_write() {
    let mut s = JsonStorage::new(Map::default());
    s.kv.set(HISTORY_KEY, "{garbage").unwrap();
    assert_eq!(s.count().unwrap(), 0);
    // Reading it does not touch it.
    assert_eq!(s.kv().get(HISTORY_BACKUP_KEY).unwrap(), None);
    s.record(&a_run(1).record(5)).unwrap();
    let bak = s.kv().get(HISTORY_BACKUP_KEY).unwrap();
    assert_eq!(bak.as_deref(), Some("{garbage"));
    assert_eq!(s.count().unwrap(), 1);
    // Another version is unreadable too, but the first copy stays.
    s.kv.set(HISTORY_KEY, "{\"version\":2,\"runs\":[]}")
        .unwrap();
    s.record(&a_run(1).record(5)).unwrap();
    let bak = s.kv().get(HISTORY_BACKUP_KEY).unwrap();
    assert_eq!(bak.as_deref(), Some("{garbage"));
    assert_eq!(s.count().unwrap(), 1);
}

#[test]
fn a_history_that_reads_is_not_copied_and_a_missing_one_is_no_damage() {
    let mut s = JsonStorage::new(Map::default());
    s.record(&a_run(1).record(5)).unwrap();
    s.record(&a_run(2).record(5)).unwrap();
    assert_eq!(s.kv().get(HISTORY_BACKUP_KEY).unwrap(), None);
    assert_eq!(s.kv().get(RUN_BACKUP_KEY).unwrap(), None);
}

#[test]
fn history_cut_in_the_middle_still_names_its_ids_and_logs_are_not_reused() {
    let mut s = JsonStorage::new(Map::default());
    for _ in 0..3 {
        s.record(&a_run_with_a_log(1)).unwrap();
    }
    let log_3 = s.kv().get("gloam.log.3").unwrap().unwrap();
    let text = s.kv().get(HISTORY_KEY).unwrap().unwrap();
    let cut = &text[..text.rfind("\"id\":3").unwrap() + 8];
    assert!(decode_history(cut).is_err());
    assert_eq!(highest_id(cut), 3);
    s.kv.set(HISTORY_KEY, cut).unwrap();
    assert_eq!(s.record(&a_run_with_a_log(1)).unwrap(), 4);
    assert_eq!(s.kv().get("gloam.log.3").unwrap().unwrap(), log_3);
    // Text that names no id at all: the logs that are there are still not reused.
    s.kv.set(HISTORY_KEY, "{trunc").unwrap();
    s.kv.remove(HISTORY_BACKUP_KEY).unwrap();
    assert_eq!(s.record(&a_run_with_a_log(1)).unwrap(), 5);
    s.kv.set(HISTORY_KEY, "{trunc").unwrap();
    s.kv.set(&format!("{LOG_KEY}.8"), "x").unwrap();
    s.kv.set(&format!("{LOG_KEY}.6"), "x").unwrap();
    s.kv.set(&format!("{LOG_KEY}.7"), "x").unwrap();
    s.kv.set(HISTORY_BACKUP_KEY, "").unwrap();
    assert_eq!(s.record(&a_run_with_a_log(1)).unwrap(), 9);
}

#[test]
fn logs_of_a_replaced_history_make_room_when_the_history_does_not_fit() {
    struct Tight(Map);
    impl KeyValue for Tight {
        fn get(&self, key: &str) -> Result<Option<String>, StorageError> {
            self.0.get(key)
        }
        fn set(&mut self, key: &str, value: &str) -> Result<(), StorageError> {
            // Room for the history only once the orphan log is gone.
            if key == HISTORY_KEY && self.0.0.contains_key("gloam.log.1") {
                return Err(StorageError("quota".into()));
            }
            self.0.set(key, value)
        }
        fn remove(&mut self, key: &str) -> Result<(), StorageError> {
            self.0.remove(key)
        }
    }
    let mut s = JsonStorage::new(Tight(Map::default()));
    s.kv.0.set(HISTORY_KEY, "{trunc\"id\":1").unwrap();
    s.kv.0.set("gloam.log.1", "x").unwrap();
    s.kv.0.set("gloam.log.2", "x").unwrap();
    let id = s.record(&a_run(1).record(5)).unwrap();
    assert_eq!(id, 3);
    assert!(!s.kv().0.0.contains_key("gloam.log.1"));
    assert_eq!(s.count().unwrap(), 1);
}

#[test]
fn a_failed_backup_stops_the_write_and_the_old_text_stays() {
    struct NoBackup(Map);
    impl KeyValue for NoBackup {
        fn get(&self, key: &str) -> Result<Option<String>, StorageError> {
            self.0.get(key)
        }
        fn set(&mut self, key: &str, value: &str) -> Result<(), StorageError> {
            if key.ends_with(".bak") {
                return Err(StorageError("quota".into()));
            }
            self.0.set(key, value)
        }
        fn remove(&mut self, key: &str) -> Result<(), StorageError> {
            self.0.remove(key)
        }
    }
    let mut s = JsonStorage::new(NoBackup(Map::default()));
    s.kv.0.set(HISTORY_KEY, "{garbage").unwrap();
    s.kv.0.set(RUN_KEY, "{garbage").unwrap();
    assert!(s.record(&a_run(1).record(5)).is_err());
    assert!(s.save_run(&SavedRun::new(a_run(1), 1)).is_err());
    assert_eq!(s.kv().0.0[HISTORY_KEY], "{garbage");
    assert_eq!(s.kv().0.0[RUN_KEY], "{garbage");
    // Where the copy is already there, nothing needs making: the write goes on.
    s.kv.0.set(HISTORY_BACKUP_KEY, "first").unwrap();
    s.kv.0.set(RUN_BACKUP_KEY, "first").unwrap();
    s.record(&a_run(1).record(5)).unwrap();
    s.save_run(&SavedRun::new(a_run(1), 1)).unwrap();
    assert_eq!(s.count().unwrap(), 1);
    assert!(s.load_run().unwrap().is_some());
}

#[test]
fn a_read_error_is_never_written_over() {
    struct Broken(Map, &'static str);
    impl KeyValue for Broken {
        fn get(&self, key: &str) -> Result<Option<String>, StorageError> {
            if key == self.1 {
                return Err(StorageError("denied".into()));
            }
            self.0.get(key)
        }
        fn set(&mut self, key: &str, value: &str) -> Result<(), StorageError> {
            self.0.set(key, value)
        }
        fn remove(&mut self, key: &str) -> Result<(), StorageError> {
            self.0.remove(key)
        }
    }
    let good = {
        let mut s = JsonStorage::new(Map::default());
        s.record(&a_run(1).record(5)).unwrap();
        s.kv().0[HISTORY_KEY].clone()
    };
    let mut s = JsonStorage::new(Broken(Map::default(), HISTORY_KEY));
    s.kv.0.set(HISTORY_KEY, &good).unwrap();
    assert!(s.record(&a_run(2).record(5)).is_err());
    assert!(s.count().is_err() && s.runs().is_err() && s.best(3).is_err());
    assert_eq!(s.kv().0.0[HISTORY_KEY], good);
    assert!(!s.kv().0.0.contains_key(HISTORY_BACKUP_KEY));
    // The same for the run in progress, and for a log.
    let mut s = JsonStorage::new(Broken(Map::default(), RUN_KEY));
    s.kv.0.set(RUN_KEY, "{garbage").unwrap();
    assert!(s.save_run(&SavedRun::new(a_run(1), 1)).is_err());
    assert!(s.load_run().is_err());
    assert_eq!(s.kv().0.0[RUN_KEY], "{garbage");
    assert!(!s.kv().0.0.contains_key(RUN_BACKUP_KEY));
    let s = JsonStorage::new(Broken(Map::default(), "gloam.log.3"));
    assert!(s.run_log(3).is_err());
}

#[test]
fn new_ids_stay_clear_of_the_logs_of_an_unreadable_history() {
    let mut s = JsonStorage::new(Map::default());
    for _ in 0..3 {
        s.record(&a_run_with_a_log(1)).unwrap();
    }
    let text = s.kv().get(HISTORY_KEY).unwrap().unwrap();
    let log_3 = s.kv().get("gloam.log.3").unwrap().unwrap();
    // Another version: unreadable, but the ids can still be told.
    let other = text.replacen("\"version\":1", "\"version\":9", 1);
    s.kv.set(HISTORY_KEY, &other).unwrap();
    let id = s.record(&a_run_with_a_log(1)).unwrap();
    assert_eq!(id, 4);
    assert_eq!(s.kv().get("gloam.log.3").unwrap().unwrap(), log_3);
    assert_eq!(s.kv().get(HISTORY_BACKUP_KEY).unwrap(), Some(other));
}

#[test]
fn a_failed_history_write_leaves_no_log_key_behind() {
    struct NoHistory(Map);
    impl KeyValue for NoHistory {
        fn get(&self, key: &str) -> Result<Option<String>, StorageError> {
            self.0.get(key)
        }
        fn set(&mut self, key: &str, value: &str) -> Result<(), StorageError> {
            if key == HISTORY_KEY {
                return Err(StorageError("quota".into()));
            }
            self.0.set(key, value)
        }
        fn remove(&mut self, key: &str) -> Result<(), StorageError> {
            self.0.remove(key)
        }
    }
    let mut s = JsonStorage::new(NoHistory(Map::default()));
    s.kv.0.0.insert(HISTORY_KEY.into(), "{trunc\"id\":3".into());
    for _ in 0..5 {
        assert!(s.record(&a_run_with_a_log(1)).is_err());
    }
    let mut logs: Vec<_> = s
        .kv()
        .0
        .0
        .keys()
        .filter(|k| k.starts_with("gloam.log."))
        .collect();
    logs.sort();
    // Nothing of the failed tries stays: no key at an id the history never got.
    assert!(logs.is_empty(), "left behind: {logs:?}");
}

#[test]
fn a_write_that_needs_no_more_room_does_not_let_go_of_old_logs() {
    struct NoHistory(Map);
    impl KeyValue for NoHistory {
        fn get(&self, key: &str) -> Result<Option<String>, StorageError> {
            self.0.get(key)
        }
        fn set(&mut self, key: &str, value: &str) -> Result<(), StorageError> {
            if key == HISTORY_KEY {
                return Err(StorageError("denied".into()));
            }
            self.0.set(key, value)
        }
        fn remove(&mut self, key: &str) -> Result<(), StorageError> {
            self.0.remove(key)
        }
    }
    let mut s = JsonStorage::new(NoHistory(Map::default()));
    // A long unreadable history that the new one would shrink: room is not the trouble.
    let old = format!("{{trunc\"id\":3{}", " ".repeat(20_000));
    s.kv.0.0.insert(HISTORY_KEY.into(), old);
    s.kv.0.0.insert("gloam.log.1".into(), "x".into());
    s.kv.0.0.insert("gloam.log.2".into(), "x".into());
    assert!(s.record(&a_run(1).record(5)).is_err());
    assert!(s.kv().0.0.contains_key("gloam.log.1"));
    assert!(s.kv().0.0.contains_key("gloam.log.2"));
}

#[test]
fn an_id_never_walks_into_an_old_log_on_any_record() {
    let mut s = JsonStorage::new(Map::default());
    s.kv.0.insert(HISTORY_KEY.into(), "{trunc".into());
    s.kv.0.insert("gloam.log.2".into(), "old".into());
    assert_eq!(s.record(&a_run_with_a_log(1)).unwrap(), 1);
    // The history reads now, and its next id is 2: the old log there is not touched.
    assert_eq!(s.record(&a_run_with_a_log(1)).unwrap(), 3);
    assert_eq!(s.kv().get("gloam.log.2").unwrap().unwrap(), "old");
}

#[test]
fn a_damaged_or_foreign_autosave_is_copied_aside_before_it_is_replaced() {
    for old in ["{not json", "{\"version\":1,\"run\":{},\"run_ms\":0}"] {
        let mut s = JsonStorage::new(Map::default());
        s.kv.set(RUN_KEY, old).unwrap();
        // Reading it does not touch it, and nothing is lost by asking twice.
        assert!(s.load_run().unwrap().is_none());
        assert_eq!(s.kv().get(RUN_BACKUP_KEY).unwrap(), None);
        s.save_run(&SavedRun::new(a_run(1), 1)).unwrap();
        assert_eq!(s.kv().get(RUN_BACKUP_KEY).unwrap().as_deref(), Some(old));
        assert!(s.load_run().unwrap().is_some());
        // Later saves leave the first copy alone.
        s.save_run(&SavedRun::new(a_run(2), 2)).unwrap();
        assert_eq!(s.kv().get(RUN_BACKUP_KEY).unwrap().as_deref(), Some(old));
    }
    // A copy that is there is not replaced by a later damage.
    let mut s = JsonStorage::new(Map::default());
    s.kv.set(RUN_BACKUP_KEY, "first").unwrap();
    s.kv.set(RUN_KEY, "{second").unwrap();
    s.save_run(&SavedRun::new(a_run(1), 1)).unwrap();
    assert_eq!(
        s.kv().get(RUN_BACKUP_KEY).unwrap().as_deref(),
        Some("first")
    );
}

/// The text of a saved run, changed by `edit` on its JSON.
fn edited_save(edit: impl FnOnce(&mut serde_json::Value)) -> String {
    let mut value = serde_json::to_value(SavedRun::new(a_run(1), 1)).unwrap();
    edit(&mut value);
    value.to_string()
}

#[test]
fn a_save_that_does_not_hold_together_reads_as_no_save_and_is_copied_aside() {
    let bad: Vec<(&str, String)> = vec![
        (
            "position",
            edited_save(|v| v["run"]["position"] = 99_999.into()),
        ),
        (
            "visited",
            edited_save(|v| {
                v["run"]["visited"] = serde_json::json!([99_999]);
                v["run"]["position"] = 99_999.into();
            }),
        ),
        ("hp", edited_save(|v| v["run"]["hp"] = 1_000_000.into())),
        ("negative hp", edited_save(|v| v["run"]["hp"] = (-3).into())),
        ("act", edited_save(|v| v["run"]["act"] = 0.into())),
        (
            "next",
            edited_save(|v| v["run"]["map"]["nodes"][0]["next"] = serde_json::json!([99_999])),
        ),
        (
            "no map",
            edited_save(|v| v["run"]["map"]["nodes"] = serde_json::json!([])),
        ),
    ];
    for (what, text) in bad {
        assert!(decode_run(&text).is_none(), "{what}");
        let mut s = JsonStorage::new(Map::default());
        s.kv.set(RUN_KEY, &text).unwrap();
        assert!(s.load_run().unwrap().is_none(), "{what}");
        s.save_run(&SavedRun::new(a_run(2), 2)).unwrap();
        assert_eq!(
            s.kv().get(RUN_BACKUP_KEY).unwrap().as_deref(),
            Some(text.as_str()),
            "{what}"
        );
        // And why, beside the copy.
        let why = s.kv().get(RUN_WHY_KEY).unwrap().unwrap();
        assert!(why.starts_with("refused: "), "{what}: {why}");
    }
    // The same text with nothing edited reads.
    assert!(decode_run(&edited_save(|_| {})).is_some());
}

#[test]
fn the_reason_a_save_is_unreadable_is_kept_with_its_copy() {
    for (text, want) in [
        ("{not json", "not readable"),
        ("{\"version\":1,\"run\":{},\"run_ms\":0}", "save version"),
    ] {
        let mut s = JsonStorage::new(Map::default());
        s.kv.set(RUN_KEY, text).unwrap();
        s.save_run(&SavedRun::new(a_run(1), 1)).unwrap();
        let why = s.kv().get(RUN_WHY_KEY).unwrap().unwrap();
        assert!(why.contains(want), "{why}");
    }
    // A save that reads has none.
    let mut s = JsonStorage::new(Map::default());
    s.save_run(&SavedRun::new(a_run(1), 1)).unwrap();
    s.save_run(&SavedRun::new(a_run(2), 2)).unwrap();
    assert_eq!(s.kv().get(RUN_WHY_KEY).unwrap(), None);
}

#[test]
fn a_good_or_missing_autosave_is_not_copied() {
    let mut s = JsonStorage::new(Map::default());
    s.save_run(&SavedRun::new(a_run(1), 1)).unwrap();
    s.save_run(&SavedRun::new(a_run(2), 2)).unwrap();
    // A new session over the same text: it reads, so there is nothing to keep apart.
    let mut s2 = JsonStorage::new(Map(s.kv().0.clone()));
    s2.save_run(&SavedRun::new(a_run(3), 3)).unwrap();
    assert!(!s2.kv().0.contains_key(RUN_BACKUP_KEY));
    assert!(!s.kv().0.contains_key(RUN_BACKUP_KEY));
}

#[test]
fn a_log_that_cannot_be_read_stays_where_it_is() {
    let mut s = JsonStorage::new(Map::default());
    let id = s.record(&a_run_with_a_log(1)).unwrap();
    let key = format!("{LOG_KEY}.{id}");
    s.kv.set(&key, "2:Nobody:!!").unwrap();
    assert!(s.run_log(id).unwrap().is_none());
    s.record(&a_run_with_a_log(2)).unwrap();
    assert_eq!(s.kv().get(&key).unwrap().as_deref(), Some("2:Nobody:!!"));
}

/// A history that sets every field to a value of its own.
fn fixture_history() -> Vec<RunSummary> {
    vec![RunSummary {
        id: 7,
        finished_at: 1_700_000_000,
        seed: "K7QM-X2PA".into(),
        won: true,
        score: 1234,
        secs: 987,
        act: 3,
        rooms: 40,
        enemies: 20,
        elites: 5,
        bosses: 3,
        hp: 33,
        max_hp: 80,
        gold: 99,
        mode: RunMode::Quick,
        lines: vec![("Rooms".into(), "40 x 10".into(), 400)],
        deck: vec![("Strike".into(), true), ("Defend".into(), false)],
        relics: vec!["Ember Ring".into()],
        log: crate::save::LogBrief {
            entries: 12,
            fights: 3,
            turns: 14,
            cards_played: 50,
            top_cards: vec![("Strike".into(), 9)],
            replayable: true,
            kept: true,
            bytes: 2500,
        },
        rules: "1.2.3".into(),
        rules_rev: 2,
    }]
}

/// What `encode_history` wrote for [`fixture_history`] when the layout was version 1. If
/// this test fails, the stored layout changed: older stored histories must still read
/// (give the new field a `#[serde(default)]`), then update the string.
const STORED_HISTORY: &str = r#"{"version":1,"runs":[{"id":7,"finished_at":1700000000,"seed":"K7QM-X2PA","won":true,"score":1234,"secs":987,"act":3,"rooms":40,"enemies":20,"elites":5,"bosses":3,"hp":33,"max_hp":80,"gold":99,"mode":"Quick","lines":[["Rooms","40 x 10",400]],"deck":[["Strike",true],["Defend",false]],"relics":["Ember Ring"],"log":{"entries":12,"fights":3,"turns":14,"cards_played":50,"top_cards":[["Strike",9]],"replayable":true,"kept":true,"bytes":2500},"rules":"1.2.3","rules_rev":2}]}"#;

/// What was stored before the rules stamps existed. It must keep reading, with the stamps
/// empty and 0 (unknown: an old run, counted as rev 1).
const UNSTAMPED_HISTORY: &str = r#"{"version":1,"runs":[{"id":7,"finished_at":1700000000,"seed":"K7QM-X2PA","won":true,"score":1234,"secs":987,"act":3,"rooms":40,"enemies":20,"elites":5,"bosses":3,"hp":33,"max_hp":80,"gold":99,"mode":"Quick","lines":[["Rooms","40 x 10",400]],"deck":[["Strike",true],["Defend",false]],"relics":["Ember Ring"],"log":{"entries":12,"fights":3,"turns":14,"cards_played":50,"top_cards":[["Strike",9]],"replayable":true,"kept":true,"bytes":2500}}]}"#;

#[test]
fn a_history_from_before_the_stamps_reads_with_empty_ones() {
    let runs = decode_history(UNSTAMPED_HISTORY).unwrap();
    let mut expected = fixture_history();
    expected[0].rules = String::new();
    expected[0].rules_rev = 0;
    assert_eq!(runs, expected);
    // Rev 0 counts as rev 1, which this build (rev 2, R9) no longer replays: the log stays,
    // marked not replayable.
    let mut s = JsonStorage::new(Map::default());
    s.kv.set(HISTORY_KEY, UNSTAMPED_HISTORY).unwrap();
    let run = &s.runs().unwrap()[0];
    assert!(run.log.kept && !run.log.replayable);
}

#[test]
fn a_log_recorded_under_rev_1_is_not_replayable() {
    let rev1 = STORED_HISTORY.replacen("\"rules_rev\":2", "\"rules_rev\":1", 1);
    assert_ne!(rev1, STORED_HISTORY);
    let mut s = JsonStorage::new(Map::default());
    s.kv.set(HISTORY_KEY, &rev1).unwrap();
    let run = &s.runs().unwrap()[0];
    assert!(run.log.kept && !run.log.replayable);
}

#[test]
fn a_log_of_other_rules_is_not_replayable_and_a_new_record_carries_its_stamps() {
    let mut s = JsonStorage::new(Map::default());
    let rec = a_run_with_a_log(2);
    assert_eq!(rec.rules, gloam_core::RULES_VERSION);
    assert_eq!(rec.rules_rev, gloam_core::RULES_REV);
    let id = s.record(&rec).unwrap();
    let runs = s.runs().unwrap();
    assert_eq!(runs[0].rules, rec.rules);
    assert_eq!(runs[0].rules_rev, rec.rules_rev);
    assert!(runs[0].log.replayable);
    let log = s.run_log(id).unwrap().unwrap();
    assert_eq!(
        (log.rules, log.rules_rev),
        (rec.rules.clone(), rec.rules_rev)
    );
    // The same run stamped with rules this build does not have.
    let mut other = rec;
    other.rules_rev += 1;
    s.record(&other).unwrap();
    let runs = s.runs().unwrap();
    assert!(runs[0].log.kept && !runs[0].log.replayable);
    assert!(runs[1].log.replayable);
}

#[test]
fn the_stored_layout_of_the_history_is_pinned() {
    assert_eq!(encode_history(&fixture_history()).unwrap(), STORED_HISTORY);
}

#[test]
fn a_stored_history_still_decodes() {
    assert_eq!(decode_history(STORED_HISTORY), Ok(fixture_history()));
    let mut s = JsonStorage::new(Map::default());
    s.kv.set(HISTORY_KEY, STORED_HISTORY).unwrap();
    assert_eq!(s.runs().unwrap(), fixture_history());
    // It keeps reading when only the required fields are there, or a field is added.
    let bare = r#"{"version":1,"runs":[{"id":2,"seed":"K7QM-X2PA"}]}"#;
    let runs = decode_history(bare).unwrap();
    assert_eq!((runs[0].id, runs[0].score, runs[0].log.entries), (2, 0, 0));
    let more = STORED_HISTORY.replacen("\"id\":7,", "\"id\":7,\"future\":[1],", 1);
    assert_ne!(more, STORED_HISTORY);
    assert_eq!(decode_history(&more), Ok(fixture_history()));
    let brief = r#"{"version":1,"runs":[{"id":2,"seed":"S","log":{"entries":4}}]}"#;
    assert_eq!(decode_history(brief).unwrap()[0].log.entries, 4);
}

#[test]
fn a_full_history_and_its_logs_fit_the_browser() {
    // A summary taken from a record of a long run: 40 upgraded cards with the longest names,
    // a dozen relics, and the score lines the game worked out.
    let mut run = a_run(2);
    run.offers.clear();
    let start = run.map.start_nodes()[0];
    run.enter_node(start).unwrap();
    run.deck = gloam_core::card::CardId::ALL
        .iter()
        .map(|id| gloam_core::card::CardRef {
            upgraded: true,
            ..gloam_core::card::CardRef::new(*id)
        })
        .collect();
    run.relics = gloam_core::relic::RelicId::ALL[..12].to_vec();
    let mut rec = run.record(3600);
    rec.deck
        .sort_by_key(|(_, name, _)| std::cmp::Reverse(name.len()));
    rec.deck.truncate(40);
    let mut summary = summarize(500, 1_700_000_000, &rec);
    assert_eq!(summary.deck.len(), 40);
    // The browser counts the history, its copy, and the logs of the replaced one (which are
    // not in the budget), as well as a run in progress (JSON log, up to ~0.2 MB).
    summary.log.bytes = 3000;
    let one = serde_json::to_string(&summary).unwrap().len();
    let all = one * MAX_RUNS;
    assert!(
        all * 2 + LOG_BUDGET * 2 + 200_000 < 5_000_000,
        "{one} {all}"
    );
}
