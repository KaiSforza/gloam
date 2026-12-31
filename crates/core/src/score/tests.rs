use super::*;

fn stats() -> RunStats {
    RunStats {
        rooms: 30,
        enemies: 60,
        elites: 4,
        bosses: 3,
        spent: 0,
        ..RunStats::default()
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

#[test]
fn flawless_fights_pay_by_kind() {
    let s = RunStats {
        clean_fights: 3,
        clean_elites: 1,
        clean_bosses: 2,
        ..RunStats::default()
    };
    assert_eq!(clean_bonus(&s), 3 * 2 + 15 + 2 * 40);
    let line = bonus(&s, "Flawless fights").unwrap();
    assert_eq!(line.points, 101);
    assert_eq!(line.detail, "3 fights, 1 elite, 2 bosses");
    assert!(bonus(&RunStats::default(), "Flawless fights").is_none());
}

#[test]
fn counted_bonuses_pay_each_up_to_a_cap() {
    let at = |f: fn(&mut RunStats, u32), n: u32, label: &str| {
        let mut s = RunStats::default();
        f(&mut s, n);
        bonus(&s, label).map_or(0, |l| l.points)
    };
    let swift = |s: &mut RunStats, n| s.swift_wins = n;
    let shave = |s: &mut RunStats, n| s.close_shaves = n;
    let incense = |s: &mut RunStats, n| s.incense_used = n;
    let relics = |s: &mut RunStats, n| s.relics_found = n;
    let prune = |s: &mut RunStats, n| s.pruned = n;
    assert_eq!(at(swift, 0, "Swift victories"), 0);
    assert_eq!(at(swift, 7, "Swift victories"), 14);
    assert_eq!(at(shave, 1, "Close shaves"), 5);
    assert_eq!(at(shave, CLOSE_SHAVE_CAP, "Close shaves"), 30);
    assert_eq!(at(shave, CLOSE_SHAVE_CAP + 5, "Close shaves"), 30);
    assert_eq!(at(incense, INCENSE_CAP, "Incense burned"), 32);
    assert_eq!(at(incense, INCENSE_CAP + 1, "Incense burned"), 32);
    assert_eq!(at(incense, INCENSE_CAP - 1, "Incense burned"), 28);
    assert_eq!(at(relics, 3, "Relics found"), 15);
    assert_eq!(at(relics, RELIC_CAP + 1, "Relics found"), 50);
    assert_eq!(at(prune, 2, "Cards pruned"), 12);
    assert_eq!(at(prune, PRUNE_CAP + 1, "Cards pruned"), 30);
}

#[test]
fn spending_pays_a_point_for_every_twenty_gold_up_to_a_cap() {
    assert_eq!(spending_bonus(0), 0);
    assert_eq!(spending_bonus(19), 0);
    assert_eq!(spending_bonus(20), 1);
    assert_eq!(spending_bonus(399), 19);
    assert_eq!(spending_bonus(800), 40);
    assert_eq!(spending_bonus(5000), 40);
}

#[test]
fn a_heavy_turn_pays_for_damage_past_the_floor() {
    assert_eq!(heavy_turn_bonus(0), 0);
    assert_eq!(heavy_turn_bonus(HEAVY_TURN_FLOOR), 0);
    assert_eq!(heavy_turn_bonus(HEAVY_TURN_FLOOR + 3), 0);
    assert_eq!(heavy_turn_bonus(HEAVY_TURN_FLOOR + 4), 1);
    assert_eq!(heavy_turn_bonus(60), 10);
    assert_eq!(heavy_turn_bonus(140), 30);
    assert_eq!(heavy_turn_bonus(9999), 30);
}

#[test]
fn a_combo_turn_pays_for_cards_past_the_floor() {
    assert_eq!(combo_bonus(0), 0);
    assert_eq!(combo_bonus(COMBO_FLOOR), 0);
    assert_eq!(combo_bonus(COMBO_FLOOR + 1), 3);
    assert_eq!(combo_bonus(8), 12);
    assert_eq!(combo_bonus(14), 30);
    assert_eq!(combo_bonus(40), 30);
}

#[test]
fn bonuses_are_added_to_the_total_and_to_lost_runs_too() {
    let plain = score(&stats(), false, 0, 0);
    let more = RunStats {
        swift_wins: 5,
        best_turn_cards: 6,
        ..stats()
    };
    let s = score(&more, false, 0, 0);
    assert_eq!(s.lines.len(), plain.lines.len() + 2);
    assert_eq!(s.total, plain.total + 10 + 6);
    assert_eq!(s.total, s.lines.iter().map(|l| l.points).sum::<i64>());
    // The base rows come first and are unchanged.
    assert_eq!(s.lines[..4], plain.lines[..4]);
}

#[test]
fn every_rule_names_a_row_and_a_row_has_a_rule() {
    let rules = bonus_rules();
    assert!(rules.len() >= 8);
    let full = RunStats {
        rooms: 1,
        clean_fights: 1,
        swift_wins: 1,
        close_shaves: 1,
        incense_used: 1,
        relics_found: 1,
        pruned: 1,
        spent: 100,
        best_turn_damage: 100,
        best_turn_cards: 9,
        ..RunStats::default()
    };
    let rows: Vec<_> = score(&full, false, 0, 0)
        .lines
        .iter()
        .skip(4)
        .map(|l| l.label)
        .collect();
    assert_eq!(rows, rules.iter().map(|r| r.label).collect::<Vec<_>>());
    for r in &rules {
        assert!(r.rule.is_ascii() && r.rule.ends_with('.'), "{}", r.rule);
        assert!(r.rule.chars().any(|c| c.is_ascii_digit()), "{}", r.rule);
        assert!(!r.rule.contains("  "), "{}", r.rule);
    }
}

#[test]
fn the_rules_are_built_from_the_constants() {
    let rules = bonus_rules();
    let rule = |l: &str| rules.iter().find(|r| r.label == l).unwrap().rule.clone();
    assert!(rule("Swift victories").contains(&format!("turn {SWIFT_TURNS}")));
    assert!(rule("Flawless fights").contains(&POINTS_CLEAN_BOSS.to_string()));
    assert!(rule("Close shaves").contains(&format!("{CLOSE_SHAVE_PERCENT}%")));
}

#[test]
fn a_stats_blob_from_an_old_save_reads_as_nothing_done() {
    let old = r#"{"rooms":4,"enemies":9,"elites":1,"bosses":0,"spent":30}"#;
    let s: RunStats = serde_json::from_str(old).unwrap();
    assert_eq!((s.rooms, s.enemies, s.elites, s.spent), (4, 9, 1, 30));
    assert_eq!(s.clean_fights + s.swift_wins + s.best_turn_cards, 0);
    let all: RunStats = serde_json::from_str("{}").unwrap();
    assert_eq!(all, RunStats::default());
}

fn bonus(s: &RunStats, label: &str) -> Option<ScoreLine> {
    score(s, false, 0, 0)
        .lines
        .into_iter()
        .find(|l| l.label == label)
}
