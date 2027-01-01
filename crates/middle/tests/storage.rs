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

#[test]
fn a_run_of_an_older_save_version_gives_one_notice_and_no_continue() {
    let mut m = MemoryStorage::new();
    let mut saved = SavedRun::new(on_the_map().run, 1);
    saved.version = SAVE_VERSION - 1;
    m.save_run(&saved).unwrap();
    let mut s: S = Session::new(seed());
    s.load(&m);
    assert!(s.resume.is_none());
    assert_eq!(
        s.notice.as_deref(),
        Some("An unfinished run from an older version could not be continued.")
    );
    assert!(s.notice.as_deref().unwrap().is_ascii());
    // A readable save, or none, says nothing.
    let mut ok = MemoryStorage::new();
    ok.save_run(&SavedRun::new(on_the_map().run, 1)).unwrap();
    for storage in [&ok, &MemoryStorage::new()] {
        let mut s: S = Session::new(seed());
        s.load(storage);
        assert!(s.notice.is_none());
    }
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

// ---- failures are kept, retried and reported ----

use gloam_core::score::{RunRecord, ScoreEntry};
use gloam_middle::save::{RunLog, RunSummary};
use gloam_middle::storage::{
    MAX_PENDING, MAX_TRIES, RENOTICE_MS, RETRY_MS, StorageError, keep_effects, keep_session,
};

/// A storage that refuses a number of calls of each kind, or all of them.
#[derive(Default)]
struct Flaky {
    inner: MemoryStorage,
    fail_record: u32,
    fail_runs: u32,
    fail_save: u32,
    fail_clear: u32,
    always: bool,
    record_calls: u32,
    save_calls: u32,
}

impl Flaky {
    fn refuse(count: &mut u32, always: bool) -> Result<(), StorageError> {
        if always || *count > 0 {
            *count = count.saturating_sub(1);
            return Err(StorageError("disk full".into()));
        }
        Ok(())
    }
}

impl Storage for Flaky {
    fn record(&mut self, r: &RunRecord) -> Result<i64, StorageError> {
        self.record_calls += 1;
        Flaky::refuse(&mut self.fail_record, self.always)?;
        self.inner.record(r)
    }
    fn save_run(&mut self, s: &SavedRun) -> Result<(), StorageError> {
        self.save_calls += 1;
        Flaky::refuse(&mut self.fail_save, self.always)?;
        self.inner.save_run(s)
    }
    fn load_run(&self) -> Result<Option<SavedRun>, StorageError> {
        self.inner.load_run()
    }
    fn clear_run(&mut self) -> Result<(), StorageError> {
        Flaky::refuse(&mut self.fail_clear, self.always)?;
        self.inner.clear_run()
    }
    fn best(&self, n: usize) -> Result<Vec<ScoreEntry>, StorageError> {
        self.inner.best(n)
    }
    fn runs(&self) -> Result<Vec<RunSummary>, StorageError> {
        if self.always || self.fail_runs > 0 {
            return Err(StorageError("locked".into()));
        }
        self.inner.runs()
    }
    fn count(&self) -> Result<i64, StorageError> {
        self.inner.count()
    }
    fn run_log(&self, id: i64) -> Result<Option<RunLog>, StorageError> {
        self.inner.run_log(id)
    }
}

fn record_effect(seed_text: &str) -> Effect {
    Effect::Record(a_lost_run(seed_text, 1))
}

#[test]
fn a_failed_record_is_kept_and_stored_on_the_next_call() {
    let mut st = Flaky {
        fail_record: 1,
        ..Flaky::default()
    };
    let mut kept = Kept::default();
    let first = keep_effects(&mut st, vec![record_effect("3JTR-5BWM")], &mut kept);
    assert_eq!(first.error.as_deref(), Some("disk full"));
    assert_eq!((kept.pending(), st.inner.count().unwrap()), (1, 0));
    kept.tick(RETRY_MS);
    keep_effects(&mut st, vec![Effect::LoadHistory], &mut kept);
    assert_eq!((kept.pending(), st.inner.count().unwrap()), (0, 1));
}

#[test]
fn retried_records_come_before_new_ones_and_keep_their_order() {
    let mut st = Flaky {
        fail_record: 2,
        ..Flaky::default()
    };
    let mut kept = Kept::default();
    keep_effects(
        &mut st,
        vec![record_effect("3JTR-5BWM"), record_effect("9ZZZ-1111")],
        &mut kept,
    );
    assert_eq!(kept.pending(), 2);
    kept.tick(RETRY_MS);
    keep_effects(&mut st, vec![record_effect("AAAA-2222")], &mut kept);
    let seeds: Vec<String> = st
        .inner
        .runs()
        .unwrap()
        .iter()
        .map(|r| r.seed.clone())
        .collect();
    assert_eq!(seeds, ["AAAA-2222", "9ZZZ-1111", "3JTR-5BWM"]);
}

#[test]
fn no_effects_means_no_retry() {
    let mut st = Flaky {
        fail_record: 1,
        ..Flaky::default()
    };
    let mut kept = Kept::default();
    keep_effects(&mut st, vec![record_effect("3JTR-5BWM")], &mut kept);
    let calls = st.record_calls;
    let done = keep_effects(&mut st, Vec::new(), &mut kept);
    assert_eq!(st.record_calls, calls);
    assert!(done.error.is_none() && done.history.is_none() && kept.pending() == 1);
}

#[test]
fn a_retry_round_stops_at_the_first_failure_and_keeps_the_order() {
    let mut st = Flaky {
        fail_record: u32::MAX,
        fail_clear: u32::MAX,
        ..Flaky::default()
    };
    let mut kept = Kept::default();
    let seeds = ["3JTR-5BWM", "9ZZZ-1111", "AAAA-2222"];
    keep_effects(&mut st, seeds.map(record_effect).into(), &mut kept);
    keep_effects(&mut st, vec![Effect::ClearRun], &mut kept);
    assert_eq!(kept.pending(), 3);
    let calls = st.record_calls;
    kept.tick(RETRY_MS);
    keep_effects(&mut st, Vec::new(), &mut kept);
    assert_eq!(st.record_calls, calls + 1, "one try, not one per record");
    assert_eq!(kept.pending(), 3);
    // They still go in their order once the store lets them.
    st.fail_record = 0;
    st.fail_clear = 0;
    kept.tick(RETRY_MS);
    keep_effects(&mut st, Vec::new(), &mut kept);
    let got: Vec<String> = st
        .inner
        .runs()
        .unwrap()
        .iter()
        .rev()
        .map(|r| r.seed.clone())
        .collect();
    assert_eq!(got, seeds);
}

#[test]
fn the_pending_list_is_capped_and_the_overflow_is_said() {
    let mut st = Flaky {
        always: true,
        ..Flaky::default()
    };
    let mut kept = Kept::default();
    let effects = (0..MAX_PENDING + 5)
        .map(|n| record_effect(&format!("3JTR-{n:04}")))
        .collect();
    let done = keep_effects(&mut st, effects, &mut kept);
    assert_eq!(kept.pending(), MAX_PENDING);
    let said = done.error.unwrap();
    assert!(said.contains("oldest was dropped"), "{said}");
}

#[test]
fn a_record_that_never_succeeds_is_given_up_after_max_tries_of_the_timer() {
    let mut st = Flaky {
        fail_record: u32::MAX,
        ..Flaky::default()
    };
    let mut kept = Kept::default();
    let mut said = Vec::new();
    said.extend(keep_effects(&mut st, vec![record_effect("3JTR-5BWM")], &mut kept).error);
    for _ in 0..=MAX_TRIES {
        kept.tick(RETRY_MS);
        said.extend(keep_effects(&mut st, Vec::new(), &mut kept).error);
    }
    assert_eq!((kept.pending(), kept.lost()), (0, 1));
    assert!(said.iter().any(|e| e.contains("given up")), "{said:?}");
}

#[test]
fn input_events_do_not_spend_the_tries() {
    let mut st = Flaky {
        fail_record: u32::MAX,
        ..Flaky::default()
    };
    let mut kept = Kept::default();
    keep_effects(&mut st, vec![record_effect("3JTR-5BWM")], &mut kept);
    let mut s = on_the_map();
    for _ in 0..50 {
        s.queue_save();
        keep_effects(&mut st, s.take_effects(), &mut kept);
        s.run.gold += 1;
    }
    assert_eq!((kept.pending(), kept.lost(), st.record_calls), (1, 0, 1));
}

#[test]
fn the_timer_retries_with_no_effects_at_all() {
    let mut st = Flaky {
        fail_record: 1,
        ..Flaky::default()
    };
    let mut kept = Kept::default();
    keep_effects(&mut st, vec![record_effect("3JTR-5BWM")], &mut kept);
    kept.tick(RETRY_MS - 1);
    keep_effects(&mut st, Vec::new(), &mut kept);
    assert_eq!(kept.pending(), 1, "not yet");
    kept.tick(1);
    keep_effects(&mut st, Vec::new(), &mut kept);
    assert_eq!((kept.pending(), st.inner.count().unwrap()), (0, 1));
    assert!(kept.report().is_empty());
}

#[test]
fn retrying_now_does_not_wait_for_the_timer() {
    let mut st = Flaky {
        fail_record: 1,
        ..Flaky::default()
    };
    let mut kept = Kept::default();
    keep_effects(&mut st, vec![record_effect("3JTR-5BWM")], &mut kept);
    kept.retry_now();
    keep_effects(&mut st, Vec::new(), &mut kept);
    assert_eq!(st.inner.count().unwrap(), 1);
}

#[test]
fn the_exit_report_counts_pending_lost_and_the_last_failure() {
    let mut st = Flaky {
        fail_record: u32::MAX,
        ..Flaky::default()
    };
    let mut kept = Kept::default();
    assert!(kept.report().is_empty());
    let effects = (0..MAX_PENDING + 2)
        .map(|n| record_effect(&format!("3JTR-{n:04}")))
        .collect();
    keep_effects(&mut st, effects, &mut kept);
    let report = kept.report();
    assert_eq!(kept.lost(), 2);
    assert!(
        report[0].starts_with("2 finished run(s) were lost"),
        "{report:?}"
    );
    assert!(
        report[1].starts_with("20 finished run(s) could not be saved"),
        "{report:?}"
    );
    assert!(report[2].contains("disk full"), "{report:?}");
}

#[test]
fn a_failed_last_save_is_in_the_exit_report() {
    let mut st = Flaky {
        fail_save: 1,
        ..Flaky::default()
    };
    let mut kept = Kept::default();
    let mut s = on_the_map();
    s.queue_save();
    keep_effects(&mut st, s.take_effects(), &mut kept);
    assert!(kept.report().iter().any(|l| l.contains("disk full")));
}

#[test]
fn a_failed_history_read_gives_no_rows_and_an_error() {
    let mut st = Flaky {
        fail_runs: 1,
        ..Flaky::default()
    };
    st.inner.record(&a_lost_run("3JTR-5BWM", 2)).unwrap();
    let mut kept = Kept::default();
    let done = keep_effects(&mut st, vec![Effect::LoadHistory], &mut kept);
    assert!(done.history.is_none());
    assert_eq!(done.error.as_deref(), Some("locked"));
    st.fail_runs = 0;
    let done = keep_effects(&mut st, vec![Effect::LoadHistory], &mut kept);
    assert_eq!(done.history.map(|h| h.len()), Some(1));
    assert!(done.error.is_none());
}

#[test]
fn a_failed_clear_is_tried_again() {
    let mut st = Flaky {
        fail_clear: 1,
        ..Flaky::default()
    };
    st.inner
        .save_run(&SavedRun::new(on_the_map().run, 7))
        .unwrap();
    let mut kept = Kept::default();
    keep_effects(&mut st, vec![Effect::ClearRun], &mut kept);
    assert!(st.inner.load_run().unwrap().is_some());
    kept.tick(RETRY_MS);
    keep_effects(&mut st, vec![Effect::LoadHistory], &mut kept);
    assert!(st.inner.load_run().unwrap().is_none());
}

#[test]
fn a_saved_run_stands_in_for_a_failed_clear() {
    let mut st = Flaky {
        fail_clear: 1,
        ..Flaky::default()
    };
    let mut kept = Kept::default();
    keep_effects(&mut st, vec![Effect::ClearRun], &mut kept);
    let mut s = on_the_map();
    s.queue_save();
    keep_effects(&mut st, s.take_effects(), &mut kept);
    // The clear was tried first, so the new save is what stays.
    assert!(st.inner.load_run().unwrap().is_some());
    keep_effects(&mut st, vec![Effect::LoadHistory], &mut kept);
    assert!(
        st.inner.load_run().unwrap().is_some(),
        "no stale clear later"
    );
}

#[test]
fn a_save_that_failed_is_tried_again_from_the_main_menu_too() {
    let mut st = Flaky {
        fail_save: 2,
        ..Flaky::default()
    };
    let mut kept = Kept::default();
    let mut s = on_the_map();
    s.queue_save();
    keep_session(&mut s, Some(&mut st), &mut kept);
    s.back_to_menu();
    keep_session(&mut s, Some(&mut st), &mut kept);
    assert_eq!(s.mode, Mode::Menu);
    assert!(st.inner.load_run().unwrap().is_none(), "both writes failed");
    kept.tick(RETRY_MS);
    keep_session(&mut s, Some(&mut st), &mut kept);
    assert!(
        st.inner.load_run().unwrap().is_some(),
        "written from the menu"
    );
    assert!(kept.report().is_empty(), "{:?}", kept.report());
}

#[test]
fn a_failed_save_is_tried_again_and_the_same_error_is_said_once() {
    let mut st = Flaky {
        fail_save: 2,
        ..Flaky::default()
    };
    let mut kept = Kept::default();
    let mut s = on_the_map();
    s.queue_save();
    let a = keep_effects(&mut st, s.take_effects(), &mut kept);
    s.queue_save();
    let b = keep_effects(&mut st, s.take_effects(), &mut kept);
    s.queue_save();
    let c = keep_effects(&mut st, s.take_effects(), &mut kept);
    assert_eq!(a.error.as_deref(), Some("disk full"));
    assert!(b.error.is_none(), "the same text is not said twice");
    assert!(c.error.is_none() && st.inner.load_run().unwrap().is_some());
}

#[test]
fn a_failed_save_is_retried_by_the_timer_not_by_every_key() {
    let mut st = Flaky {
        fail_save: 1,
        ..Flaky::default()
    };
    let mut kept = Kept::default();
    let mut s = on_the_map();
    s.queue_save();
    keep_session(&mut s, Some(&mut st), &mut kept);
    assert_eq!(
        (st.save_calls, st.inner.load_run().unwrap().is_some()),
        (1, false)
    );
    // Key presses that change nothing saved do not write again, and time has not passed.
    for _ in 0..3 {
        s.after_input();
        keep_session(&mut s, Some(&mut st), &mut kept);
    }
    assert_eq!(st.save_calls, 1, "no save on every key press");
    // Once the retry time has passed the save follows, even with no command.
    kept.tick(RETRY_MS);
    s.after_input();
    keep_session(&mut s, Some(&mut st), &mut kept);
    assert_eq!(st.save_calls, 2);
    assert!(st.inner.load_run().unwrap().is_some());
    // And it is done: no more tries.
    kept.tick(RETRY_MS);
    keep_session(&mut s, Some(&mut st), &mut kept);
    assert_eq!(st.save_calls, 2);
}

#[test]
fn a_clean_call_lets_an_error_be_said_again() {
    let mut st = Flaky {
        fail_record: 1,
        ..Flaky::default()
    };
    let mut kept = Kept::default();
    let a = keep_effects(&mut st, vec![record_effect("3JTR-5BWM")], &mut kept);
    keep_effects(&mut st, vec![Effect::LoadHistory], &mut kept);
    st.fail_record = 1;
    let b = keep_effects(&mut st, vec![record_effect("9ZZZ-1111")], &mut kept);
    assert!(a.error.is_some() && b.error.is_some());
}

#[test]
fn a_clean_call_has_no_error() {
    let mut st = Flaky::default();
    let mut kept = Kept::default();
    let done = keep_effects(
        &mut st,
        vec![record_effect("3JTR-5BWM"), Effect::LoadHistory],
        &mut kept,
    );
    assert!(done.error.is_none() && done.history.map(|h| h.len()) == Some(1));
}

#[test]
fn a_storage_error_is_a_one_line_notice() {
    let mut s = on_the_map();
    s.note_storage_error("disk full\nsecond line");
    assert_eq!(s.notice.as_deref(), Some("Storage error: disk full"));
}

#[test]
fn keeping_a_session_sets_the_history_and_the_notice() {
    let mut s = on_the_map();
    s.history_wanted = true;
    let mut st = Flaky {
        fail_runs: 1,
        ..Flaky::default()
    };
    let mut kept = Kept::default();
    keep_session(&mut s, Some(&mut st), &mut kept);
    assert_eq!(s.notice.as_deref(), Some("Storage error: locked"));
    assert!(
        s.ui.history.rows.is_empty(),
        "a failed read leaves the history"
    );
    st.fail_runs = 0;
    s.history_wanted = true;
    s.notice = None;
    keep_session(&mut s, Some(&mut st), &mut kept);
    assert!(s.notice.is_none() && !s.history_wanted);
    // No storage: an asked-for history is empty and nothing is said.
    s.history_wanted = true;
    keep_session(&mut s, None, &mut kept);
    assert!(!s.history_wanted && s.ui.history.rows.is_empty() && s.notice.is_none());
}

#[test]
fn a_failure_that_goes_on_is_shown_again_once_the_notice_is_gone() {
    let mut s = on_the_map();
    // A finished run that cannot be kept: it goes on failing, and is still unsaved.
    let mut st = Flaky {
        fail_record: u32::MAX,
        ..Flaky::default()
    };
    let mut kept = Kept::default();
    keep_effects(&mut st, vec![record_effect("3JTR-5BWM")], &mut kept);
    // The same failure is not put up again at once,
    keep_session(&mut s, Some(&mut st), &mut kept);
    assert!(s.notice.is_none());
    // nor while a notice is up,
    kept.tick(RENOTICE_MS);
    s.notice = Some("something else".into());
    keep_session(&mut s, Some(&mut st), &mut kept);
    assert_eq!(s.notice.as_deref(), Some("something else"));
    // but after the quiet time it is, without any new effect.
    s.notice = None;
    keep_session(&mut s, Some(&mut st), &mut kept);
    assert_eq!(s.notice.as_deref(), Some("Storage error: disk full"));
    s.notice = None;
    keep_session(&mut s, Some(&mut st), &mut kept);
    assert!(s.notice.is_none(), "and then it is quiet again");
}

#[test]
fn a_failed_history_read_is_no_unsaved_work_and_is_not_said_again() {
    let mut s = on_the_map();
    let mut st = Flaky {
        fail_runs: u32::MAX,
        ..Flaky::default()
    };
    let mut kept = Kept::default();
    s.history_wanted = true;
    keep_session(&mut s, Some(&mut st), &mut kept);
    assert_eq!(s.notice.as_deref(), Some("Storage error: locked"));
    // Nothing is unsaved: no exit report, and no notice again after the quiet time.
    assert!(kept.failure().is_none() && kept.report().is_empty());
    s.notice = None;
    kept.tick(RENOTICE_MS);
    keep_session(&mut s, Some(&mut st), &mut kept);
    assert!(s.notice.is_none());
}

#[test]
fn the_rules_rev_and_the_save_version_are_bumped_together() {
    // Change both numbers in one go (and read gloam_core::RULES_REV): a run saved under the
    // old rules must not be resumed under the new ones.
    assert_eq!((gloam_core::RULES_REV, SAVE_VERSION), (2, 8));
}
