#[allow(unused_imports)]
use crate::{
    animation::*, common::*, events::*, events_more::*, fuzz::*, incense::*, keyboard::*,
    library_anim::*, menu_library::*, mouse::*, piles::*, pin::*, previews::*, quick_play::*,
    render::*, run_end::*, shop::*, tooltips::*, upgrade_popup::*,
};

// ---- run history -----------------------------------------------------------

pub(crate) fn summary(
    id: i64,
    seed: &str,
    won: bool,
    score: i64,
) -> gloam_middle::save::RunSummary {
    gloam_middle::save::RunSummary {
        id,
        finished_at: 1_766_052_120 + id * 86_400,
        seed: seed.to_string(),
        won,
        score,
        secs: 600 + id as u64,
        act: 2,
        rooms: 20,
        enemies: 9,
        elites: 1,
        bosses: 1,
        hp: 12,
        max_hp: 70,
        gold: 33,
        mode: gloam_core::run::RunMode::Normal,
        lines: vec![("Rooms climbed".into(), "20 x 10".into(), 200)],
        deck: vec![
            ("Cut".into(), false),
            ("Cut".into(), false),
            ("Sting".into(), true),
        ],
        relics: vec!["Hollow Lantern".into()],
        log: Default::default(),
        rules: String::new(),
        rules_rev: 0,
    }
}

/// The main menu with the history open, and these runs in it (oldest first).
pub(crate) fn at_history(runs: Vec<gloam_middle::save::RunSummary>) -> App {
    use gloam_middle::command::Command;
    let mut app = App::main_menu(seed());
    render(&mut app);
    app.cursor = entry_index(&app, Command::OpenHistory);
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::History);
    assert!(app.session.history_wanted, "asks for the runs to be read");
    app.set_history(runs);
    assert!(!app.session.history_wanted);
    app
}

pub(crate) fn some_runs() -> Vec<gloam_middle::save::RunSummary> {
    vec![
        summary(1, "AAAA-1111", false, 50),
        summary(2, "BBBB-2222", true, 900),
        summary(3, "AAAA-3333", true, 700),
    ]
}

#[test]
pub(crate) fn the_main_menu_opens_the_run_history_and_it_comes_back() {
    let mut app = at_history(some_runs());
    let text = render(&mut app);
    assert!(text.contains("Run history"), "{text}");
    for seed in ["AAAA-1111", "BBBB-2222", "AAAA-3333"] {
        assert!(text.contains(seed), "{seed} missing\n{text}");
    }
    // Newest first, and the selected run is explained.
    assert!(text.find("AAAA-3333") < text.find("BBBB-2222"), "{text}");
    assert!(
        text.contains("Rooms climbed") && text.contains("Sting+"),
        "{text}"
    );
    key(&mut app, KeyCode::Esc);
    assert_eq!(app.session.screen(), Screen::Title);
}

#[test]
pub(crate) fn a_run_with_every_bonus_still_shows_its_relics_and_deck_in_the_history() {
    let mut run = summary(1, "AAAA-1111", true, 1500);
    let rules = gloam_core::score::bonus_rules();
    run.lines = [
        "Rooms climbed",
        "Enemies killed",
        "Elites killed",
        "Bosses killed",
        "Victory",
        "HP left",
        "Speed",
    ]
    .iter()
    .map(|l| (l.to_string(), "1 x 1".to_string(), 10))
    .chain(
        rules
            .iter()
            .map(|r| (r.label.to_string(), "2 x 3".to_string(), 6)),
    )
    .collect();
    let mut app = at_history(vec![run]);
    let text = render_at(&mut app, 150, 40);
    for r in &rules {
        assert!(text.contains(r.label), "{}\n{text}", r.label);
    }
    assert!(
        text.contains("Hollow Lantern") && text.contains("Sting+"),
        "{text}"
    );
}

#[test]
pub(crate) fn the_history_detail_has_a_run_log_section() {
    use gloam_core::card::CardId;
    use gloam_core::rewards::RoomKind;
    use gloam_core::run::{Act, LogEntry};
    let log = vec![LogEntry::Fight {
        k: RoomKind::Normal,
        e: None,
        a: vec![
            Act::Play(0, CardId::Cut, Some(0)),
            Act::Play(1, CardId::Cut, Some(0)),
            Act::EndTurn,
        ],
        t: 2,
    }];
    let mut with = summary(1, "AAAA-1111", true, 900);
    with.log = gloam_middle::save::LogBrief::of(&log, true);
    let mut app = at_history(vec![with.clone()]);
    let text = render_at(&mut app, 150, 40);
    for want in [
        "Run log",
        "1 fights, 2 turns, 2 cards played",
        "Most played: Cut x2",
        "Replayable: yes",
    ] {
        assert!(text.contains(want), "{want}\n{text}");
    }
    // A run kept before logs says so; one whose log was let go of is not replayable.
    let mut app = at_history(vec![summary(2, "BBBB-2222", true, 5)]);
    assert!(render(&mut app).contains("No log kept for this run."));
    with.log = with.log.forgotten();
    let mut app = at_history(vec![with]);
    assert!(render(&mut app).contains("Replayable: no"));
}

#[test]
pub(crate) fn quick_runs_are_tagged_in_the_history() {
    let mut normal = at_history(some_runs());
    assert!(!render(&mut normal).contains("Quick"));
    let mut runs = some_runs();
    runs[1].mode = gloam_core::run::RunMode::Quick; // BBBB-2222, the middle one
    let mut app = at_history(runs);
    let text = render(&mut app);
    let tagged: Vec<&str> = text.lines().filter(|l| l.contains("Quick")).collect();
    assert_eq!(tagged.len(), 1, "{text}");
    assert!(tagged[0].contains("BBBB-2222"), "{text}");
}

#[test]
pub(crate) fn an_empty_history_says_so() {
    let mut app = at_history(Vec::new());
    assert!(render(&mut app).contains("No runs yet"));
}

#[test]
pub(crate) fn the_history_can_be_sorted_and_filtered() {
    let mut app = at_history(some_runs());
    ch(&mut app, 'f'); // won only
    assert_eq!(app.session.history_runs().len(), 2);
    assert!(render(&mut app).contains("Result: Won"));
    ch(&mut app, 's'); // oldest first
    assert_eq!(app.session.history_runs()[0].id, 2);
    ch(&mut app, 'f'); // died only
    assert_eq!(app.session.history_runs().len(), 1);
    ch(&mut app, 'x');
    assert_eq!(app.session.history_runs().len(), 3);
    ch(&mut app, '/');
    for c in "zzzz".chars() {
        ch(&mut app, c); // no seed contains this
    }
    key(&mut app, KeyCode::Enter);
    assert!(app.session.history_runs().is_empty());
    assert!(render(&mut app).contains("No run matches"));
}

#[test]
pub(crate) fn the_history_can_be_searched_by_seed() {
    let mut app = at_history(some_runs());
    ch(&mut app, '/');
    // While typing, letters are text, not commands.
    for c in "aaaa".chars() {
        ch(&mut app, c);
    }
    assert_eq!(app.session.history_runs().len(), 2);
    key(&mut app, KeyCode::Backspace);
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.ui.history.view.search, "AAA");
    assert!(!app.session.ui.history.searching);
    ch(&mut app, '/');
    key(&mut app, KeyCode::Esc);
    assert_eq!(app.session.ui.history.view.search, "");
    assert_eq!(app.session.screen(), Screen::History);
}

#[test]
pub(crate) fn the_history_scrolls_through_many_runs() {
    let runs: Vec<_> = (1..=100)
        .map(|i| summary(i, &format!("SEED-{i:04}"), i % 2 == 0, i))
        .collect();
    let mut app = at_history(runs);
    let text = render(&mut app);
    assert!(
        text.contains("SEED-0100") && !text.contains("SEED-0010"),
        "{text}"
    );
    key(&mut app, KeyCode::End);
    assert_eq!(app.session.ui.history.cursor, 99);
    let text = render(&mut app);
    assert!(
        text.contains("SEED-0001") && !text.contains("SEED-0100"),
        "{text}"
    );
    key(&mut app, KeyCode::PageUp);
    assert_eq!(
        app.session.ui.history.cursor,
        99 - gloam_tui::app::HISTORY_ROWS
    );
    key(&mut app, KeyCode::Home);
    assert_eq!(
        (app.session.ui.history.cursor, app.session.ui.history.scroll),
        (0, 0)
    );
}

#[test]
pub(crate) fn the_history_works_with_the_mouse() {
    let mut app = at_history(some_runs());
    render(&mut app);
    click_hit(&mut app, Hit::HistChip(1));
    assert_eq!(app.session.history_runs().len(), 2);
    render(&mut app);
    let (x, y) = center_of(&app, Hit::HistRow(1));
    mouse(&mut app, MouseEventKind::Moved, x, y);
    assert_eq!(app.session.ui.history.cursor, 1);
    mouse(&mut app, MouseEventKind::ScrollDown, x, y);
    assert_eq!(app.session.ui.history.cursor, 1, "clamped to the last run");
    render(&mut app);
    click_hit(&mut app, Hit::LibBack);
    assert_eq!(app.session.screen(), Screen::Title);
}
