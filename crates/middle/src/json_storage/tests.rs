use super::*;
use gloam_core::run::Run;
use std::collections::HashMap;

#[derive(Default)]
struct Map(HashMap<String, String>);

impl KeyValue for Map {
    fn get(&self, key: &str) -> Option<String> {
        self.0.get(key).cloned()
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
    let text = s.kv().get(RUN_KEY).unwrap();
    let old = text.replacen(&format!("\"version\":{SAVE_VERSION}"), "\"version\":1", 1);
    assert_ne!(old, text);
    s.kv.set(RUN_KEY, &old).unwrap();
    assert!(s.load_run().unwrap().is_none());
    s.kv.set(RUN_KEY, "{not json").unwrap();
    assert!(s.load_run().unwrap().is_none());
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
    assert!(!s.kv().get(HISTORY_KEY).unwrap().contains("\"fight\""));
    assert!(s.kv().get(&format!("{LOG_KEY}.{id}")).is_some());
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
    // A log of a long run is a few kilobytes of text, and the budget is far past 200 of them.
    const { assert!(LOG_BUDGET / MAX_RUNS >= 7000) };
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
    let text = s.kv().get(HISTORY_KEY).unwrap();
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
        fn get(&self, key: &str) -> Option<String> {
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
