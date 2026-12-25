use super::*;

fn stats() -> RunStats {
    RunStats {
        rooms: 30,
        enemies: 60,
        elites: 4,
        bosses: 3,
        spent: 0,
    }
}

#[test]
fn a_lost_run_scores_only_what_it_did() {
    let s = score(&stats(), false, 0, 9999);
    assert_eq!(s.lines.len(), 4);
    assert_eq!(s.total, 300 + 180 + 120 + 300);
}

#[test]
fn a_won_run_adds_victory_hp_and_speed() {
    let s = score(&stats(), true, 40, 600);
    let by = |l: &str| s.lines.iter().find(|x| x.label == l).unwrap().points;
    assert_eq!(by("Victory"), VICTORY_BONUS);
    assert_eq!(by("HP left"), 40);
    assert_eq!(by("Speed"), TIME_BONUS_MAX - 20);
    assert_eq!(s.total, s.lines.iter().map(|l| l.points).sum::<i64>());
}

#[test]
fn faster_is_better_and_slow_runs_earn_no_speed_bonus() {
    assert!(time_bonus(300) > time_bonus(1200));
    assert_eq!(time_bonus(0), TIME_BONUS_MAX);
    assert_eq!(time_bonus(100 * 60), 0);
    assert_eq!(time_bonus(10_000_000), 0);
}

#[test]
fn more_of_everything_never_scores_less() {
    let base = score(&RunStats::default(), false, 0, 0).total;
    assert_eq!(base, 0);
    let more = RunStats {
        rooms: 1,
        ..RunStats::default()
    };
    assert!(score(&more, false, 0, 0).total > base);
}

#[test]
fn times_are_formatted() {
    assert_eq!(format_time(65), "1:05");
    assert_eq!(format_time(3725), "1:02:05");
}

#[test]
fn entries_round_trip_and_reject_junk() {
    let e = ScoreEntry {
        seed: "K7QM-X2PA".into(),
        won: true,
        score: 9001,
        secs: 1234,
        bosses: 3,
        rooms: 31,
        mode: crate::run::RunMode::Normal,
    };
    assert_eq!(ScoreEntry::parse(&e.to_line()), Some(e));
    for junk in [
        "",
        "a\tb",
        "S\tmaybe\t1\t2\t3\t4",
        "S\twon\tx\t2\t3\t4",
        "S\twon\t1\t2\t3\t4\t5",
    ] {
        assert_eq!(ScoreEntry::parse(junk), None, "{junk:?}");
    }
}

#[test]
fn the_best_list_is_sorted_and_trimmed() {
    let mk = |score, secs| ScoreEntry {
        seed: "S".into(),
        won: false,
        score,
        secs,
        bosses: 0,
        rooms: 0,
        mode: crate::run::RunMode::Normal,
    };
    let top = best(vec![mk(5, 9), mk(50, 9), mk(50, 3), mk(7, 1)], 3);
    assert_eq!(
        top.iter().map(|e| (e.score, e.secs)).collect::<Vec<_>>(),
        vec![(50, 3), (50, 9), (7, 1)]
    );
}

#[test]
fn the_victory_line_names_the_bosses_the_run_needed() {
    let detail = |s: Score| {
        s.lines
            .iter()
            .find(|l| l.label == "Victory")
            .unwrap()
            .detail
            .clone()
    };
    assert_eq!(detail(score(&stats(), true, 40, 600)), "3 bosses beaten");
    assert_eq!(
        detail(score_for(&stats(), true, 40, 600, 3)),
        "3 bosses beaten"
    );
    assert_eq!(
        detail(score_for(&stats(), true, 40, 600, 1)),
        "1 boss beaten"
    );
}
