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
