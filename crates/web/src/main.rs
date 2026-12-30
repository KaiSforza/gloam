//! Gloam in a browser: the terminal game drawn by Ratzilla instead of a terminal.
//!
//! Saves are not kept yet (they need a store that is not SQLite), so a game lasts as long as
//! the page does.

use gloam_core::seed::Seed;
use gloam_tui::anim::AnimSpeed;
use gloam_tui::app::App;
use gloam_tui::input::{
    Event, KeyCode as Key, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use gloam_tui::view;
use ratzilla::event::{
    KeyCode, KeyEvent as WebKey, MouseButton as WebButton, MouseEvent as WebMouse,
    MouseEventKind as WebKind,
};
use ratzilla::{DomBackend, WebRenderer, ratatui::Terminal};
use std::cell::RefCell;
use std::io;
use std::rc::Rc;

fn now_ms() -> f64 {
    web_sys::window()
        .and_then(|w| w.performance())
        .map(|p| p.now())
        .unwrap_or(0.0)
}

fn modifiers(ctrl: bool, alt: bool, shift: bool) -> KeyModifiers {
    let mut m = KeyModifiers::NONE;
    if ctrl {
        m |= KeyModifiers::CONTROL;
    }
    if alt {
        m |= KeyModifiers::ALT;
    }
    if shift {
        m |= KeyModifiers::SHIFT;
    }
    m
}

fn key(event: WebKey) -> Option<Event> {
    let shift = event.shift;
    let code = match event.code {
        KeyCode::Char(c) => Key::Char(c),
        KeyCode::F(n) => Key::F(n),
        KeyCode::Backspace => Key::Backspace,
        KeyCode::Enter => Key::Enter,
        KeyCode::Left => Key::Left,
        KeyCode::Right => Key::Right,
        KeyCode::Up => Key::Up,
        KeyCode::Down => Key::Down,
        KeyCode::Tab if shift => Key::BackTab,
        KeyCode::Tab => Key::Tab,
        KeyCode::Delete => Key::Delete,
        KeyCode::Home => Key::Home,
        KeyCode::End => Key::End,
        KeyCode::PageUp => Key::PageUp,
        KeyCode::PageDown => Key::PageDown,
        KeyCode::Esc => Key::Esc,
        KeyCode::Unidentified => return None,
    };
    Some(Event::Key(KeyEvent::new(
        code,
        modifiers(event.ctrl, event.alt, event.shift),
    )))
}

fn mouse(event: WebMouse) -> Option<Event> {
    let button = |b: WebButton| match b {
        WebButton::Left => Some(MouseButton::Left),
        WebButton::Right => Some(MouseButton::Right),
        WebButton::Middle => Some(MouseButton::Middle),
        _ => None,
    };
    let kind = match event.kind {
        WebKind::Moved => MouseEventKind::Moved,
        WebKind::ButtonDown(b) => MouseEventKind::Down(button(b)?),
        WebKind::ButtonUp(b) => MouseEventKind::Up(button(b)?),
        _ => return None,
    };
    Some(Event::Mouse(MouseEvent {
        kind,
        column: event.col,
        row: event.row,
        modifiers: modifiers(event.ctrl, event.alt, event.shift),
    }))
}

fn main() -> io::Result<()> {
    let mut game = App::main_menu(Seed::random());
    // The app starts with animation off (which is what tests want); the terminal's own main
    // turns it on, and so must this.
    game.set_anim_speed(AnimSpeed::Normal);
    let app = Rc::new(RefCell::new(game));
    let mut terminal = Terminal::new(DomBackend::new_by_id("term")?)?;
    terminal.on_key_event({
        let app = app.clone();
        move |event| {
            if let Some(event) = key(event) {
                app.borrow_mut().handle_event(&event);
            }
        }
    })?;
    terminal.on_mouse_event({
        let app = app.clone();
        move |event| {
            if let Some(event) = mouse(event) {
                app.borrow_mut().handle_event(&event);
            }
        }
    })?;
    let last = RefCell::new(now_ms());
    terminal.draw_web(move |frame| {
        let now = now_ms();
        let dt = (now - last.replace(now)).max(0.0) as u64;
        let mut app = app.borrow_mut();
        app.tick(dt);
        view::draw(&mut app, frame);
    });
    Ok(())
}
