use super::*;

fn run(id: i64, seed: &str, won: bool, endless: bool, score: i64, secs: u64) -> RunSummary {
    RunSummary {
        id,
        finished_at: 0,
        seed: seed.to_string(),
        won,
        endless,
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
        lines: Vec::new(),
        deck: Vec::new(),
        relics: Vec::new(),
    }
}

fn sample() -> Vec<RunSummary> {
    vec![
        run(1, "AAAA-1111", false, false, 50, 300),
        run(2, "BBBB-2222", true, false, 900, 1200),
        run(3, "AAAA-3333", true, true, 700, 600),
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
    v.cycle(2);
    assert_eq!(ids(&v, &runs), vec![2, 1]);
    v.cycle(2);
    assert_eq!(ids(&v, &runs), vec![3]);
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
    assert_eq!(v.label(3), ("Seed: any".to_string(), false));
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
