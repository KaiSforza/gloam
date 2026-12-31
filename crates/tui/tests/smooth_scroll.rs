//! Smooth scrolling: card grids scroll by text rows, and the Scrolling option turns it off.

use gloam_core::seed::Seed;
use gloam_middle::command::Command;
use gloam_middle::options::SCROLLING;
use gloam_tui::app::{App, Hit};
use gloam_tui::view;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{
    Event, KeyCode, KeyEvent, KeyModifiers, MouseEvent, MouseEventKind,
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

fn wheel(app: &mut App, down: bool, x: u16, y: u16) {
    let kind = if down {
        MouseEventKind::ScrollDown
    } else {
        MouseEventKind::ScrollUp
    };
    app.handle_event(&Event::Mouse(MouseEvent {
        kind,
        column: x,
        row: y,
        modifiers: KeyModifiers::NONE,
    }));
}

/// The library's cards, drawn once.
fn library() -> App {
    let mut app = App::main_menu("K7QM-X2PA".parse::<Seed>().unwrap());
    key(&mut app, KeyCode::Char('3'));
    key(&mut app, KeyCode::Enter);
    render(&mut app);
    app
}

fn first_card(app: &App) -> ratatui::layout::Rect {
    app.hits
        .iter()
        .find(|h| h.hit == Hit::LibItem(0))
        .expect("card 0 has a region")
        .rect
}

#[test]
fn a_wheel_tick_scrolls_three_text_rows_and_cuts_the_card_off() {
    let mut app = library();
    let whole = first_card(&app);
    let (x, y) = (whole.x + 2, whole.y + 2);
    wheel(&mut app, true, x, y);
    assert_eq!(app.session.ui.library.grid.offset, 3);
    // The cursor stays on the first card.
    assert_eq!(app.session.ui.library.cursor, 0);
    render(&mut app);
    let cut = first_card(&app);
    assert_eq!(cut.height, whole.height - 3, "its top three rows are gone");
    assert_eq!(cut.y, whole.y);
}

#[test]
fn a_cut_off_card_is_clicked_where_it_shows() {
    let mut app = library();
    for _ in 0..4 {
        wheel(&mut app, true, 5, 5);
    }
    render(&mut app);
    assert_eq!(app.session.ui.library.grid.offset, 12);
    let r = first_card(&app);
    assert_eq!(r.height, 3);
    let at = |app: &App, x: u16, y: u16| {
        app.hits
            .iter()
            .rev()
            .find(|h| h.rect.contains((x, y).into()))
            .map(|h| h.hit)
    };
    assert_eq!(at(&app, r.x + 1, r.y), Some(Hit::LibItem(0)));
    assert_ne!(at(&app, r.x + 1, r.y + r.height), Some(Hit::LibItem(0)));
}

#[test]
fn rows_mode_scrolls_by_whole_rows_as_before() {
    let mut app = library();
    let _ = app.session.apply(Command::StepSetting(SCROLLING));
    assert!(!app.session.options.scroll_smooth());
    render(&mut app);
    let whole = first_card(&app);
    wheel(&mut app, true, whole.x + 2, whole.y + 2);
    assert_eq!(app.session.ui.library.grid.offset, 0);
    assert_eq!(
        app.session.ui.library.cursor, 5,
        "the wheel moves the cursor a row"
    );
    render(&mut app);
    assert_eq!(first_card(&app).height, whole.height);
}

#[test]
fn the_options_menu_has_a_scrolling_row_that_toggles() {
    let mut app = App::main_menu("K7QM-X2PA".parse::<Seed>().unwrap());
    render(&mut app);
    let r = app
        .hits
        .iter()
        .find(|h| h.hit == Hit::Choice(4))
        .unwrap()
        .rect;
    app.handle_event(&Event::Mouse(MouseEvent {
        kind: MouseEventKind::Down(ratatui::crossterm::event::MouseButton::Left),
        column: r.x + r.width / 2,
        row: r.y,
        modifiers: KeyModifiers::NONE,
    }));
    let text = render(&mut app);
    assert!(
        text.contains("Scrolling") && text.contains("Smooth"),
        "{text}"
    );
    for _ in 0..3 {
        key(&mut app, KeyCode::Down);
    }
    key(&mut app, KeyCode::Enter);
    assert!(!app.session.options.scroll_smooth());
    assert!(render(&mut app).contains("Rows"));
}
