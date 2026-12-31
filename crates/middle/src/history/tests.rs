use super::*;

fn run(id: i64, seed: &str, won: bool, score: i64, secs: u64) -> RunSummary {
    RunSummary {
        id,
        finished_at: 0,
        seed: seed.to_string(),
        won,
        score,
        secs,
        act: 1,
        rooms: 1,
        enemies: 0,
        elites: 0,
        bosses: 0,
        hp: 0,
        max_hp: 70,
        gold: 0,
        mode: gloam_core::run::RunMode::Normal,
        lines: Vec::new(),
        deck: Vec::new(),
        relics: Vec::new(),
        log: Default::default(),
        rules: String::new(),
        rules_rev: 0,
    }
}

fn sample() -> Vec<RunSummary> {
    vec![
        run(1, "AAAA-1111", false, 50, 300),
        run(2, "BBBB-2222", true, 900, 1200),
        run(3, "AAAA-3333", true, 700, 600),
    ]
}

fn ids(v: &HistoryView, runs: &[RunSummary]) -> Vec<i64> {
    v.apply(runs).iter().map(|r| r.id).collect()
}

#[test]
fn newest_first_by_default() {
    assert_eq!(ids(&HistoryView::default(), &sample()), vec![3, 2, 1]);
}

#[test]
fn sorts_reorder() {
    let runs = sample();
    let mut v = HistoryView::default();
    v.cycle(0);
    assert_eq!(ids(&v, &runs), vec![1, 2, 3]);
    v.cycle(0);
    assert_eq!(ids(&v, &runs), vec![2, 3, 1]);
    v.cycle(0);
    assert_eq!(ids(&v, &runs), vec![1, 3, 2]);
}

#[test]
fn filters_narrow() {
    let runs = sample();
    let mut v = HistoryView::default();
    v.cycle(1);
    assert_eq!(ids(&v, &runs), vec![3, 2]);
    v.cycle(1);
    assert_eq!(ids(&v, &runs), vec![1]);
    v.clear();
    assert_eq!(ids(&v, &runs), vec![3, 2, 1]);
}

#[test]
fn the_seed_search_ignores_case_and_the_dash() {
    let runs = sample();
    let mut v = HistoryView {
        search: "aaaa".to_string(),
        ..HistoryView::default()
    };
    assert_eq!(ids(&v, &runs), vec![3, 1]);
    v.search = "A-1".to_string();
    assert_eq!(ids(&v, &runs), vec![1]);
    v.search = "zzz".to_string();
    assert!(ids(&v, &runs).is_empty());
}

#[test]
fn labels_say_what_is_set() {
    let mut v = HistoryView::default();
    assert_eq!(v.label(1), ("Result: All".to_string(), false));
    v.cycle(1);
    assert_eq!(v.label(1), ("Result: Won".to_string(), true));
    assert_eq!(v.label(2), ("Seed: any".to_string(), false));
}

#[test]
fn dates_are_calendar_dates() {
    assert_eq!(format_date(0), "1970-01-01 00:00");
    assert_eq!(
        format_date(951_782_400 + 3600 * 13 + 60 * 5),
        "2000-02-29 13:05"
    );
    assert_eq!(format_date(1_766_052_120), "2025-12-18 10:02");
}

#[test]
fn a_list_line_says_won_or_died_and_marks_quick_runs() {
    let mut r = run(1, "ABC", true, 120, 65);
    let row = run_row(&r);
    assert_eq!(
        (row.result, row.won, row.seed.as_str()),
        ("Won", true, "ABC")
    );
    assert_eq!(row.score, "120");
    r.won = false;
    r.mode = gloam_core::run::RunMode::Quick;
    let row = run_row(&r);
    assert_eq!((row.result, row.seed.as_str()), ("Died", "ABC  Quick"));
}

#[test]
fn the_empty_list_and_the_position_have_words() {
    assert!(empty_text(0).starts_with("No runs yet"));
    assert!(empty_text(3).starts_with("No run matches"));
    assert_eq!(position_text(2, 12, 40), "3 of 12   (40 kept in all)");
    assert_eq!(position_text(0, 0, 0), "0 of 0   (0 kept in all)");
}

// ---- the run log ----

#[test]
fn the_detail_says_what_the_log_holds_and_whether_it_replays() {
    use crate::save::LogBrief;
    use gloam_core::card::CardId;
    use gloam_core::rewards::RoomKind;
    use gloam_core::run::{Act, LogEntry};
    let none = run_detail(&run(1, "AAAA-1111", false, 5, 1));
    assert_eq!(none.log, vec!["No log kept for this run."]);
    let log = vec![
        LogEntry::Node(2),
        LogEntry::Fight {
            k: RoomKind::Normal,
            e: None,
            a: vec![
                Act::Play(0, CardId::Cut, Some(0)),
                Act::Play(1, CardId::Cut, Some(0)),
                Act::EndTurn,
            ],
            t: 2,
        },
    ];
    let mut r = run(2, "BBBB-2222", true, 9, 1);
    r.log = LogBrief::of(&log, true);
    let d = run_detail(&r);
    assert_eq!(
        d.log,
        vec![
            "1 fights, 2 turns, 2 cards played",
            "Most played: Cut x2",
            "Replayable: yes"
        ]
    );
    r.log = r.log.forgotten();
    assert_eq!(run_detail(&r).log.last().unwrap(), "Replayable: no");
    for line in d.log {
        assert!(line.is_ascii(), "{line}");
    }
}

#[test]
fn a_log_reads_as_lines_with_the_turn_of_each_action() {
    use crate::save::RunLog;
    use gloam_core::card::CardId;
    use gloam_core::character::Character;
    use gloam_core::incense::IncenseId;
    use gloam_core::rewards::RoomKind;
    use gloam_core::run::{Act, LogEntry};
    let log = RunLog {
        character: Character::Haunter,
        rules: String::new(),
        rules_rev: 0,
        entries: vec![
            LogEntry::Boon(0),
            LogEntry::Node(3),
            LogEntry::Fight {
                k: RoomKind::Elite,
                e: Some(gloam_core::encounter::EncounterId::LeechPair),
                a: vec![
                    Act::Play(0, CardId::Cut, Some(1)),
                    Act::EndTurn,
                    Act::Burn(0, IncenseId::Stone, None),
                    Act::EndTurn,
                ],
                t: 3,
            },
            LogEntry::Remove(4, CardId::Cut),
            LogEntry::TakeGold,
        ],
    };
    let lines = log_lines(&log);
    assert_eq!(lines.len(), 5 + 4);
    assert_eq!(lines[0], "   1 ancient: boon 1");
    assert_eq!(lines[1], "   2 map: go to node 3");
    assert!(lines[2].starts_with("   3 elite ") && lines[2].ends_with("4 actions, 3 turns"));
    assert_eq!(lines[3], "       t1 play Cut at enemy 2");
    assert_eq!(lines[4], "       t1 end turn");
    assert_eq!(lines[5], "       t2 burn Stone Incense");
    assert_eq!(lines[7], "   4 shop: remove Cut");
    assert!(lines.iter().all(|l| l.is_ascii()), "{lines:?}");
}
