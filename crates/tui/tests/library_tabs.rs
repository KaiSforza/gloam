//! The library's Encounters and How to play tabs, through the keyboard and the mouse.

use gloam_core::card::CardId;
use gloam_core::seed::Seed;
use gloam_middle::session::Screen;
use gloam_tui::app::{App, Hit, LibTab};
use gloam_tui::view;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{
    Event, KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};

const W: u16 = 150;
const H: u16 = 40;

fn render(app: &mut App) -> String {
    let mut terminal = Terminal::new(TestBackend::new(W, H)).unwrap();
    terminal.draw(|f| view::draw(app, f)).unwrap();
    let buf = terminal.backend().buffer();
    let mut out = String::new();
    for y in 0..H {
        for x in 0..W {
            out.push_str(buf[(x, y)].symbol());
        }
        out.push('\n');
    }
    out
}

fn key(app: &mut App, code: KeyCode) {
    app.handle_event(&Event::Key(KeyEvent::new(code, KeyModifiers::NONE)));
}

fn ch(app: &mut App, c: char) {
    key(app, KeyCode::Char(c));
}

fn center_of(app: &App, hit: Hit) -> (u16, u16) {
    let r = app
        .hits
        .iter()
        .rev()
        .find(|h| h.hit == hit)
        .unwrap_or_else(|| panic!("no region for {hit:?}"))
        .rect;
    (r.x + r.width / 2, r.y + r.height / 2)
}

fn click_hit(app: &mut App, hit: Hit) {
    let (x, y) = center_of(app, hit);
    app.handle_event(&Event::Mouse(MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: x,
        row: y,
        modifiers: KeyModifiers::NONE,
    }));
}

fn menu_app() -> App {
    App::main_menu("K7QM-X2PA".parse::<Seed>().unwrap())
}

// ---- the library's encounters and "How to play" tabs ---------------------------------

fn library_app() -> App {
    let mut app = menu_app();
    render(&mut app);
    click_hit(&mut app, Hit::Choice(2));
    assert_eq!(app.session.screen(), Screen::Library);
    render(&mut app);
    app
}

#[test]
fn all_nine_library_tabs_fit_on_the_screen_and_the_old_counts_still_show() {
    let mut app = library_app();
    let text = render(&mut app);
    for tab in LibTab::ALL {
        let name = tab.name();
        assert!(text.contains(name), "{name} missing:\n{text}");
    }
    assert!(
        text.contains(&format!("Cards ({})", CardId::ALL.len())),
        "{text}"
    );
    for i in 0..LibTab::ALL.len() {
        let (x, y) = center_of(&app, Hit::LibTab(i));
        assert!(x < W && y < H);
    }
}

#[test]
fn eight_and_nine_open_the_encounters_and_the_guide() {
    let mut app = library_app();
    ch(&mut app, '8');
    assert_eq!(app.session.ui.library.tab, LibTab::Encounters);
    let text = render(&mut app);
    assert!(text.contains("Filters") && text.contains("Boss"), "{text}");
    ch(&mut app, '9');
    assert_eq!(app.session.ui.library.tab, LibTab::Guide);
    let text = render(&mut app);
    assert!(
        text.contains("The goal") && text.contains("Rules"),
        "{text}"
    );
    assert!(!text.contains("Filters"), "the guide has no filter column");
    // Tab wraps round from the last tab to the first.
    key(&mut app, KeyCode::Tab);
    assert_eq!(app.session.ui.library.tab, LibTab::Cards);
}

#[test]
fn an_encounter_shows_its_enemies_with_their_art_and_moves() {
    let mut app = library_app();
    click_hit(&mut app, Hit::LibTab(7));
    render(&mut app);
    let id = gloam_core::encounter::EncounterId::ALL[0];
    assert_eq!(app.session.ui.library.encounters.apply()[0], id);
    let text = render(&mut app);
    assert!(text.contains(id.name()), "{text}");
    let kind = id.enemies()[0];
    assert!(text.contains(kind.name()), "{text}");
    let (lo, hi) = kind.hp_range();
    assert!(text.contains(&format!("HP {lo}-{hi}")), "{text}");
    assert!(text.contains(kind.moves()[0].name()), "{text}");
    // Moving down shows the next encounter.
    key(&mut app, KeyCode::Down);
    let next = gloam_core::encounter::EncounterId::ALL[1];
    let text = render(&mut app);
    assert!(text.contains(next.enemies()[0].name()), "{text}");
}

#[test]
fn the_encounter_filter_keeps_only_bosses() {
    let mut app = library_app();
    ch(&mut app, '8');
    render(&mut app);
    let before = app.session.ui.library.encounters.apply().len();
    let boss = app
        .session
        .library_filter_rows()
        .iter()
        .find(|r| !r.group && r.label == "Boss")
        .and_then(|r| r.index)
        .unwrap();
    click_hit(&mut app, Hit::LibFilter(boss));
    let kept = app.session.ui.library.encounters.apply();
    assert!(!kept.is_empty() && kept.len() < before);
    let text = render(&mut app);
    assert!(text.contains("Boss - act"), "{text}");
    assert!(!text.contains("Elite - act"), "{text}");
}

#[test]
fn the_guide_pages_scroll_with_page_keys_and_start_over_on_the_next_page() {
    let mut app = library_app();
    ch(&mut app, '9');
    render(&mut app);
    let text = render(&mut app);
    assert!(text.contains("The goal"), "{text}");
    let first_line = gloam_middle::guide::pages()[0].lines[0].text.clone();
    let head: String = first_line.chars().take(30).collect();
    assert!(text.contains(&head), "{text}");
    key(&mut app, KeyCode::PageDown);
    assert_eq!(app.session.ui.library.detail_scroll, 8);
    let text = render(&mut app);
    assert!(!text.contains(&head), "scrolled off:\n{text}");
    key(&mut app, KeyCode::PageUp);
    assert_eq!(app.session.ui.library.detail_scroll, 0);
    key(&mut app, KeyCode::PageDown);
    key(&mut app, KeyCode::Down);
    assert_eq!(app.session.ui.library.cursor, 1);
    assert_eq!(app.session.ui.library.detail_scroll, 0);
    let text = render(&mut app);
    assert!(
        text.contains(&gloam_middle::guide::pages()[1].title),
        "{text}"
    );
}

#[test]
fn clicking_the_guide_tab_and_a_page_with_the_mouse() {
    let mut app = library_app();
    click_hit(&mut app, Hit::LibTab(8));
    assert_eq!(app.session.ui.library.tab, LibTab::Guide);
    render(&mut app);
    click_hit(&mut app, Hit::LibItem(3));
    assert_eq!(app.session.ui.library.cursor, 3);
    let page = &gloam_middle::guide::pages()[3];
    let text = render(&mut app);
    assert!(text.contains(&page.title), "{text}");
    // The pages are plain text: nothing in the detail is a glyph.
    assert!(page.lines.iter().all(|l| l.text.is_ascii()));
}

#[test]
fn the_rules_part_of_the_guide_shows_the_score_from_the_score_code() {
    let mut app = library_app();
    ch(&mut app, '9');
    let at = gloam_middle::guide::entries()
        .iter()
        .position(|e| e.title == "Score")
        .unwrap();
    app.session.ui.library.cursor = at;
    let text = render(&mut app);
    for rule in gloam_core::score::bonus_rules() {
        assert!(text.contains(rule.label), "{} missing:\n{text}", rule.label);
    }
}
