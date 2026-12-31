//! What the session asks to have kept, and the storage it is kept in.

use gloam_core::map::NodeKind;
use gloam_core::seed::Seed;
use gloam_middle::command::Command;
use gloam_middle::save::{SAVE_VERSION, SavedRun};
use gloam_middle::session::{Mode, Screen, Session};
use gloam_middle::storage::{Effect, Kept, MemoryStorage, Storage, run_effects, run_effects_kept};

type S = Session;

fn seed() -> Seed {
    "K7QM-X2PA".parse().unwrap()
}

fn on_the_map() -> S {
    let mut s: S = Session::new(seed());
    s.start_run();
    s.run.offers.clear();
    assert_eq!(s.screen(), Screen::Map);
    s
}

fn in_a_fight() -> S {
    let mut s = on_the_map();
    let fight = s
        .available_nodes()
        .into_iter()
        .find(|&n| s.run.map.node(n).kind == NodeKind::Fight)
        .expect("the first floor has a fight");
    s.apply(Command::EnterNode(fight));
    assert_eq!(s.screen(), Screen::Combat);
    s
}

fn json<T: serde::Serialize>(value: &T) -> String {
    serde_json::to_string(value).unwrap()
}

/// A finished run's record, from a run that was lost after `secs` seconds.
fn a_lost_run(seed_text: &str, rooms: u32) -> gloam_core::score::RunRecord {
    let mut run = gloam_core::run::Run::new(seed_text.parse().unwrap());
    run.stats.rooms = rooms;
    run.record(10)
}

// ---- the memory storage ------------------------------------------------------------

#[test]
fn the_memory_storage_keeps_a_run_in_progress_and_forgets_it() {
    let mut m = MemoryStorage::new();
    assert!(m.load_run().unwrap().is_none());
    let saved = SavedRun::new(on_the_map().run, 4_000);
    m.save_run(&saved).unwrap();
    let back = m.load_run().unwrap().expect("a saved run");
    assert_eq!((back.version, back.run_ms), (SAVE_VERSION, 4_000));
    assert_eq!(json(&back.run), json(&saved.run));
    m.clear_run().unwrap();
    assert!(m.load_run().unwrap().is_none());
}

#[test]
fn a_save_from_another_layout_is_not_loaded() {
    let mut m = MemoryStorage::new();
    let mut saved = SavedRun::new(on_the_map().run, 1);
    saved.version = SAVE_VERSION + 1;
    m.save_run(&saved).unwrap();
    assert!(m.load_run().unwrap().is_none());
}

#[test]
fn the_memory_storage_keeps_finished_runs_best_first() {
    let mut m = MemoryStorage::new();
    assert_eq!(m.count().unwrap(), 0);
    let low = a_lost_run("3JTR-5BWM", 1);
    let high = a_lost_run("9ZZZ-1111", 9);
    assert!(high.entry.score > low.entry.score);
    assert_eq!(m.record(&low).unwrap(), 1);
    assert_eq!(m.record(&high).unwrap(), 2);
    assert_eq!(m.count().unwrap(), 2);
    let best = m.best(1).unwrap();
    assert_eq!(best, vec![high.entry.clone()]);
    assert_eq!(m.best(5).unwrap().len(), 2);
    // Newest first.
    let runs = m.runs().unwrap();
    assert_eq!(
        runs.iter().map(|r| r.seed.as_str()).collect::<Vec<_>>(),
        ["9ZZZ-1111", "3JTR-5BWM"]
    );
    assert_eq!(runs[0].rooms, 9);
    assert_eq!(runs[0].score, high.entry.score);
}

// ---- the saved run -----------------------------------------------------------------

#[test]
fn a_saved_run_survives_json_with_its_version() {
    let mut s = on_the_map();
    s.run_ms = 12_345;
    let text = json(&s.snapshot());
    assert!(text.contains(&format!("\"version\":{SAVE_VERSION}")));
    let back: SavedRun = serde_json::from_str(&text).unwrap();
    assert_eq!(back.version, SAVE_VERSION);
    assert_eq!(back.run_ms, 12_345);
    assert_eq!(json(&back.run), json(&s.run));
}

#[test]
fn continuing_a_saved_run_restores_the_screen_and_the_time() {
    let mut a = on_the_map();
    a.run_ms = 98_765;
    let text = json(&a.snapshot());

    let mut b: S = Session::new(seed());
    b.resume = Some(serde_json::from_str(&text).unwrap());
    assert!(b.apply(Command::Continue).len() == 1);
    assert_eq!(
        (b.mode, b.screen(), b.run_ms),
        (Mode::Run, Screen::Map, 98_765)
    );
    assert_eq!(json(&b.run), json(&a.run));
    assert!(b.resume.is_none());
}

#[test]
fn continuing_a_saved_fight_starts_it_again_from_the_start() {
    let mut a = in_a_fight();
    a.run_ms = 500;
    let saved = a.snapshot();
    let mut b: S = Session::new(seed());
    b.resume = Some(saved);
    b.apply(Command::Continue);
    assert_eq!(b.screen(), Screen::Combat);
    assert_eq!(b.run_ms, 500);
    // The same fight with the same draws.
    assert_eq!(
        json(&b.checkpoint.as_ref().unwrap()),
        json(&a.checkpoint.as_ref().unwrap())
    );
    assert_eq!(b.combat.unwrap().combat.hand, a.combat.unwrap().combat.hand);
}

// ---- what is queued ----------------------------------------------------------------

#[test]
fn a_save_during_a_fight_is_the_run_before_the_fight() {
    let mut s = in_a_fight();
    let before = json(s.checkpoint.as_ref().unwrap());
    // The live run has moved on since.
    s.run.gold += 77;
    s.run_ms = 2_000;
    assert_ne!(json(&s.run), before);
    s.queue_save();
    let effects = s.take_effects();
    let [Effect::SaveRun(saved)] = effects.as_slice() else {
        panic!("one save, got {effects:?}");
    };
    assert_eq!(json(&saved.run), before);
    assert_eq!(saved.run_ms, 2_000);
    assert_eq!(saved.version, SAVE_VERSION);
}

#[test]
fn a_save_on_another_screen_is_the_live_run() {
    let mut s = on_the_map();
    s.run.gold += 5;
    s.run_ms = 900;
    s.queue_save();
    let effects = s.take_effects();
    let [Effect::SaveRun(saved)] = effects.as_slice() else {
        panic!("one save, got {effects:?}");
    };
    assert_eq!(json(&saved.run), json(&s.run));
    assert_eq!(saved.run_ms, 900);
}

#[test]
fn nothing_is_saved_outside_a_run() {
    let mut s: S = Session::new(seed());
    s.queue_save();
    assert!(s.pending_save().is_none());
    assert!(s.take_effects().is_empty());
}

#[test]
fn a_run_that_ends_queues_its_record_then_the_clearing_of_the_save() {
    let mut s = on_the_map();
    s.run.dead = true;
    s.record_if_ended();
    s.queue_save();
    let effects = s.take_effects();
    assert!(
        matches!(effects.as_slice(), [Effect::Record(_), Effect::ClearRun]),
        "{effects:?}"
    );
    assert_eq!(s.scores.len(), 1);
    // Taken once.
    assert!(s.take_effects().is_empty());
    // And recorded once.
    s.record_if_ended();
    assert!(s.take_effects().is_empty());
}

#[test]
fn finishing_a_run_records_it_first_headless() {
    let mut s = on_the_map();
    s.run.dead = true;
    s.apply(Command::FinishRun);
    assert_eq!(s.mode, Mode::Menu);
    let effects = s.take_effects();
    assert!(
        matches!(effects.as_slice(), [Effect::Record(_)]),
        "{effects:?}"
    );
    assert_eq!(s.scores.len(), 1);
}

#[test]
fn a_run_not_started_is_not_recorded() {
    let mut s: S = Session::new(seed());
    s.record_run();
    assert!(s.take_effects().is_empty() && s.scores.is_empty());
}

#[test]
fn the_effects_come_in_order_and_are_taken_once() {
    let mut s = on_the_map();
    s.run.dead = true;
    s.record_run();
    s.history_wanted = true;
    s.queue_save();
    let effects = s.take_effects();
    assert!(
        matches!(
            effects.as_slice(),
            [Effect::Record(_), Effect::ClearRun, Effect::LoadHistory]
        ),
        "{effects:?}"
    );
    assert!(!s.history_wanted && s.pending_save().is_none() && s.unsaved.is_empty());
}

// ---- doing them --------------------------------------------------------------------

#[test]
fn the_effects_are_done_against_a_storage_in_order() {
    let mut s = on_the_map();
    let mut m = MemoryStorage::new();
    s.queue_save();
    assert!(run_effects(&mut m, s.take_effects()).is_none());
    assert!(m.load_run().unwrap().is_some());

    s.run.dead = true;
    s.record_if_ended();
    s.queue_save();
    s.history_wanted = true;
    let rows = run_effects(&mut m, s.take_effects()).expect("the history was asked for");
    assert!(m.load_run().unwrap().is_none());
    assert_eq!(m.count().unwrap(), 1);
    assert_eq!(rows.len(), 1);
}

#[test]
fn an_unchanged_run_is_not_written_again() {
    struct Counting(MemoryStorage, usize);
    impl Storage for Counting {
        fn record(
            &mut self,
            r: &gloam_core::score::RunRecord,
        ) -> Result<i64, gloam_middle::storage::StorageError> {
            self.0.record(r)
        }
        fn save_run(&mut self, s: &SavedRun) -> Result<(), gloam_middle::storage::StorageError> {
            self.1 += 1;
            self.0.save_run(s)
        }
        fn load_run(&self) -> Result<Option<SavedRun>, gloam_middle::storage::StorageError> {
            self.0.load_run()
        }
        fn clear_run(&mut self) -> Result<(), gloam_middle::storage::StorageError> {
            self.0.clear_run()
        }
        fn best(
            &self,
            n: usize,
        ) -> Result<Vec<gloam_core::score::ScoreEntry>, gloam_middle::storage::StorageError>
        {
            self.0.best(n)
        }
        fn runs(
            &self,
        ) -> Result<Vec<gloam_middle::save::RunSummary>, gloam_middle::storage::StorageError>
        {
            self.0.runs()
        }
        fn count(&self) -> Result<i64, gloam_middle::storage::StorageError> {
            self.0.count()
        }
        fn run_log(
            &self,
            id: i64,
        ) -> Result<Option<gloam_middle::save::RunLog>, gloam_middle::storage::StorageError>
        {
            self.0.run_log(id)
        }
    }
    let mut s = on_the_map();
    let mut st = Counting(MemoryStorage::new(), 0);
    let mut kept = Kept::default();
    for _ in 0..3 {
        s.queue_save();
        run_effects_kept(&mut st, s.take_effects(), &mut kept);
    }
    assert_eq!(st.1, 1, "written once");
    s.run.gold += 1;
    s.queue_save();
    run_effects_kept(&mut st, s.take_effects(), &mut kept);
    assert_eq!(st.1, 2, "a changed run is written");
    kept.forget();
    s.queue_save();
    run_effects_kept(&mut st, s.take_effects(), &mut kept);
    assert_eq!(st.1, 3, "forgotten: written again");
}

#[test]
fn loading_a_session_reads_the_best_runs_and_the_saved_run() {
    let mut m = MemoryStorage::new();
    m.record(&a_lost_run("3JTR-5BWM", 2)).unwrap();
    m.save_run(&SavedRun::new(on_the_map().run, 7)).unwrap();
    let mut s: S = Session::new(seed());
    s.load(&m);
    assert_eq!(s.scores.len(), 1);
    assert_eq!(s.resume.as_ref().map(|r| r.run_ms), Some(7));
}

// ---- the run log ----

#[test]
fn the_memory_storage_keeps_a_finished_runs_log() {
    use gloam_core::run::LogEntry;
    let mut m = MemoryStorage::new();
    let mut rec = a_lost_run("3JTR-5BWM", 2);
    rec.log.push(LogEntry::NextAct);
    let mut bare = a_lost_run("9ZZZ-1111", 1);
    bare.log.clear();
    let id = m.record(&rec).unwrap();
    let none = m.record(&bare).unwrap();
    let log = m.run_log(id).unwrap().expect("a log");
    assert_eq!(log.entries, rec.log);
    assert_eq!(log.character, rec.character);
    assert!(m.run_log(none).unwrap().is_none());
    assert!(m.run_log(99).unwrap().is_none());
    let runs = m.runs().unwrap();
    assert!(runs[1].log.kept && runs[1].log.replayable && runs[1].log.entries == rec.log.len());
    assert_eq!(runs[0].log.entries, 0);
}
