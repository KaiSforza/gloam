#![allow(unused_imports)]

pub(crate) use gloam_core::card::CardId;
pub(crate) use gloam_core::character::Character;
pub(crate) use gloam_core::combat::Phase;
pub(crate) use gloam_core::seed::Seed;
pub(crate) use gloam_middle::session::{Mode, Screen};
pub(crate) use gloam_middle::text::PileKind;
pub(crate) use gloam_tui::app::{App, ConfirmSel, Hit, LibTab, Overlay};
pub(crate) use gloam_tui::theme;
pub(crate) use gloam_tui::view;
pub(crate) use ratatui::Terminal;
pub(crate) use ratatui::backend::TestBackend;
pub(crate) use ratatui::buffer::Buffer;
pub(crate) use ratatui::crossterm::event::{
    Event, KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
pub(crate) use ratatui::style::Color;

pub(crate) const W: u16 = 150;
pub(crate) const H: u16 = 40;

pub(crate) fn seed() -> Seed {
    "K7QM-X2PA".parse().unwrap()
}

/// Draw the app and return the screen as text.
pub(crate) fn render_at(app: &mut App, w: u16, h: u16) -> String {
    let mut terminal = Terminal::new(TestBackend::new(w, h)).unwrap();
    terminal.draw(|f| view::draw(app, f)).unwrap();
    let buf = terminal.backend().buffer();
    let mut out = String::new();
    for y in 0..h {
        for x in 0..w {
            out.push_str(buf[(x, y)].symbol());
        }
        out.push('\n');
    }
    out
}

pub(crate) fn render(app: &mut App) -> String {
    render_at(app, W, H)
}

pub(crate) fn key(app: &mut App, code: KeyCode) {
    app.handle_event(&Event::Key(KeyEvent::new(code, KeyModifiers::NONE)));
}

pub(crate) fn ch(app: &mut App, c: char) {
    key(app, KeyCode::Char(c));
}

pub(crate) fn mouse(app: &mut App, kind: MouseEventKind, x: u16, y: u16) {
    app.handle_event(&Event::Mouse(MouseEvent {
        kind,
        column: x,
        row: y,
        modifiers: KeyModifiers::NONE,
    }));
}

pub(crate) fn click(app: &mut App, x: u16, y: u16) {
    mouse(app, MouseEventKind::Down(MouseButton::Left), x, y);
}

/// Center of the region registered for `hit` in the last render.
pub(crate) fn center_of(app: &App, hit: Hit) -> (u16, u16) {
    let r = app
        .hits
        .iter()
        .rev()
        .find(|h| h.hit == hit)
        .unwrap_or_else(|| panic!("no region for {hit:?}"))
        .rect;
    (r.x + r.width / 2, r.y + r.height / 2)
}

pub(crate) fn click_hit(app: &mut App, hit: Hit) {
    let (x, y) = center_of(app, hit);
    click(app, x, y);
}

/// Take the ancient's first boon. A gray card relic leaves a card choice (or a card to pick)
/// waiting; that is not the point of the tests that only want to get to the map.
pub(crate) fn take_first_boon(app: &mut App) {
    key(app, KeyCode::Enter);
    app.session.run.rewards = None;
    app.session.run.innate_pending = 0;
    app.session.picking = None;
}

/// Get through the ancient and into the first fight.
pub(crate) fn into_fight(app: &mut App) {
    key(app, KeyCode::Enter); // ancient: first boon
    app.tick(view::PLANT_MS); // (with animations on, they plant their staff first)
    app.session.run.rewards = None;
    app.session.run.innate_pending = 0;
    app.session.picking = None;
    assert_eq!(app.session.screen(), Screen::Map);
    // Whatever relic the ancient gave stays out of the way of the tests.
    app.session.run.relics.truncate(1);
    key(app, KeyCode::Enter); // first available node
    assert_eq!(app.session.screen(), Screen::Combat);
}

pub(crate) use gloam_core::card::CardRef;
pub(crate) use gloam_core::quick_shop::{Offer, OfferKind, QuickShop};
pub(crate) use gloam_core::relic::RelicId;
pub(crate) use gloam_core::rewards::Rewards;
pub(crate) use gloam_core::run::{Room, RunMode};
pub(crate) use gloam_middle::command::Command;
pub(crate) use gloam_middle::session::Pick;
pub(crate) use gloam_tui::anim::{Anchor, AnimSpeed};
pub(crate) use gloam_tui::upgrade::{CARD_MS, FLASH_MS, SHOW_MS};
