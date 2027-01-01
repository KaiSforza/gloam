//! Gloam in a browser: the terminal game drawn by Ratzilla instead of a terminal.
//!
//! Saves (the run in progress, the run history) are kept in the browser's `localStorage`:
//! see [`storage`].

mod storage;
mod touch;
mod wheel;

use gloam_core::seed::Seed;
use gloam_tui::anim::AnimSpeed;
use gloam_tui::app::App;
use gloam_tui::input::{
    Event, KeyCode as Key, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use gloam_tui::view;
use ratzilla::backend::webgl2::{FontAtlasConfig, WebGl2BackendOptions};
use ratzilla::event::{
    KeyCode, KeyEvent as WebKey, MouseButton as WebButton, MouseEvent as WebMouse,
    MouseEventKind as WebKind,
};
use ratzilla::ratatui::buffer::Buffer;
use ratzilla::ratatui::style::Color;
use ratzilla::{DomBackend, WebGl2Backend, WebRenderer, ratatui::Terminal};
use std::cell::{Cell, RefCell};
use std::io;
use std::rc::Rc;

/// The longest an idle page goes without drawing, as the terminal's own loop (100 ms).
const IDLE_REDRAW_MS: u64 = 100;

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

/// The font size the page's CSS gives `#term`: 150 columns and 40 rows always fit.
fn font_px() -> f32 {
    let (w, h) = web_sys::window()
        .map(|w| {
            (
                w.inner_width()
                    .ok()
                    .and_then(|v| v.as_f64())
                    .unwrap_or(1500.0),
                w.inner_height()
                    .ok()
                    .and_then(|v| v.as_f64())
                    .unwrap_or(900.0),
            )
        })
        .unwrap_or((1500.0, 900.0));
    ((w * 0.0095).min(h * 0.018) as f32).max(6.0)
}

/// The GPU's drawing, which a phone can keep up with; the DOM's (one element per run of cells)
/// is the fallback, and what `?dom` asks for.
fn webgl() -> Option<io::Result<WebGl2Backend>> {
    let dom = web_sys::window()
        .and_then(|w| w.location().search().ok())
        .is_some_and(|s| s.contains("dom"));
    if dom {
        return None;
    }
    let options = WebGl2BackendOptions::new()
        .grid_id("term")
        .disable_auto_css_resize()
        .canvas_padding_color(Color::Rgb(12, 11, 16))
        .font_atlas_config(FontAtlasConfig::dynamic(
            &[
                "GloamMono",
                "DejaVu Sans Mono",
                "Menlo",
                "Consolas",
                "monospace",
            ],
            font_px(),
        ));
    Some(WebGl2Backend::new_with_options(options).map_err(io::Error::other))
}

/// Say it in the page when the game panics: otherwise the player sees a frozen page and no
/// message (the console has it, but few look there).
fn show_panics() {
    std::panic::set_hook(Box::new(|info| {
        // Later events panic again on the borrowed `RefCell`: keep the first message.
        thread_local!(static SHOWN: Cell<bool> = const { Cell::new(false) });
        if SHOWN.replace(true) {
            return;
        }
        let message = gloam_middle::text::panic_text(&info.to_string());
        web_sys::console::error_1(&message.clone().into());
        let Some(document) = web_sys::window().and_then(|w| w.document()) else {
            return;
        };
        if let (Ok(pre), Some(body)) = (document.create_element("pre"), document.body()) {
            pre.set_text_content(Some(&message));
            let _ = pre.set_attribute(
                "style",
                "position:fixed;inset:0;margin:0;padding:1em;z-index:9;background:#0c0b10;\
                 color:#e8c4c4;white-space:pre-wrap;overflow:auto",
            );
            let _ = body.append_child(&pre);
        }
    }));
}

fn main() -> io::Result<()> {
    show_panics();
    match webgl() {
        Some(Ok(backend)) => run(backend),
        Some(Err(e)) => {
            web_sys::console::warn_1(&format!("WebGL2 unavailable, using the DOM: {e}").into());
            run(DomBackend::new_by_id("term")?)
        }
        None => run(DomBackend::new_by_id("term")?),
    }
}

/// Whether the page's main pointer is a finger (a touch screen), not a mouse.
fn coarse_pointer() -> bool {
    web_sys::window()
        .and_then(|w| w.match_media("(pointer: coarse)").ok().flatten())
        .is_some_and(|m| m.matches())
}

fn run<B>(backend: B) -> io::Result<()>
where
    B: ratzilla::ratatui::backend::Backend + ratzilla::WebEventHandler + 'static,
    io::Error: From<B::Error>,
{
    let mut game = App::main_menu(Seed::random());
    // A web page cannot close itself: there is no Quit, only the main menu.
    game.set_can_quit(false);
    // The app starts with animation off (which is what tests want); the terminal's own main
    // turns it on, and so must this.
    game.set_anim_speed(AnimSpeed::Normal);
    // On a phone or tablet the top bar's buttons are two rows tall, for a finger (the option
    // is still the player's to change).
    if coarse_pointer() {
        game.session.options.set(gloam_middle::options::TOP_BAR, 1);
    }
    let saves = Rc::new(RefCell::new(storage::Saves::new(&mut game)));
    let app = Rc::new(RefCell::new(game));
    leave_hooks(&app, &saves);
    // The grid's size, as drawn last, for finding the cell under the wheel.
    let size = Rc::new(Cell::new((0u16, 0u16)));
    let dirty = Rc::new(Cell::new(true));
    redraw_hooks(&dirty);
    wheel::hook(&app, &saves, &size, &dirty);
    touch::hook(&app, &saves, &size, &dirty);
    let mut terminal = Terminal::new(backend)?;
    terminal.on_key_event({
        let (app, saves, dirty) = (app.clone(), saves.clone(), dirty.clone());
        move |event| {
            dirty.set(true);
            if let Some(event) = key(event) {
                let mut app = app.borrow_mut();
                app.handle_event(&event);
                saves.borrow_mut().flush(&mut app);
            }
        }
    })?;
    terminal.on_mouse_event({
        let (app, saves, dirty) = (app.clone(), saves.clone(), dirty.clone());
        move |event| {
            dirty.set(true);
            if let Some(event) = mouse(event) {
                let mut app = app.borrow_mut();
                app.handle_event(&event);
                saves.borrow_mut().flush(&mut app);
            }
        }
    })?;
    let last = RefCell::new(now_ms());
    // The last frame drawn (after the glyph pass): an idle frame is this, copied back, which
    // the backend then finds unchanged.
    let shown: RefCell<Option<Buffer>> = RefCell::new(None);
    // Milliseconds since the last real draw: the ambient motion (the title, the backdrop, the
    // flame) is not "animating", and the terminal redraws it ten times a second, so does this.
    let waited = Cell::new(0u64);
    terminal.draw_web(move |frame| {
        let now = now_ms();
        let dt = (now - last.replace(now)).max(0.0) as u64;
        let mut app = app.borrow_mut();
        app.tick(dt);
        let mut saves = saves.borrow_mut();
        // The timed retries of a failed save run even when nothing is drawn; a failure shows
        // in the notice line, so a changed notice is a reason to draw.
        let notice = app.session.notice.clone();
        saves.tick(dt);
        saves.flush(&mut app);
        let mut shown = shown.borrow_mut();
        let input = dirty.replace(false);
        let area = frame.area();
        size.set((area.width, area.height));
        let same_size = shown.as_ref().is_some_and(|b| b.area == area);
        // A long gap means the page was hidden (no frames while it was): show it afresh.
        waited.set(waited.get() + dt);
        let idle = same_size
            && waited.get() < IDLE_REDRAW_MS
            && !input
            && dt < 1000
            && notice == app.session.notice
            && !app.animating()
            && app.flourish.is_none()
            && !tip_pending(&app);
        if idle && let Some(buf) = shown.as_ref() {
            frame.buffer_mut().clone_from(buf);
            return;
        }
        waited.set(0);
        view::draw(&mut app, frame);
        use_covered_glyphs(frame.buffer_mut());
        *shown = Some(frame.buffer_mut().clone());
    });
    Ok(())
}

/// A tooltip is about to come up (or just did): the clock alone changes the screen.
fn tip_pending(app: &App) -> bool {
    let waiting = |since: u64| app.clock < since + app.tip_delay.ms() + 250;
    app.tip.is_some_and(|t| waiting(t.since)) || app.hover.is_some_and(|(_, since)| waiting(since))
}

/// Draw again after the window resizes or the page comes back into view.
fn redraw_hooks(dirty: &Rc<Cell<bool>>) {
    use wasm_bindgen::JsCast;
    use wasm_bindgen::closure::Closure;
    let Some(window) = web_sys::window() else {
        return;
    };
    let mark = {
        let dirty = dirty.clone();
        Closure::<dyn FnMut()>::new(move || dirty.set(true))
    };
    let _ = window.add_event_listener_with_callback("resize", mark.as_ref().unchecked_ref());
    if let Some(document) = window.document() {
        let _ = document
            .add_event_listener_with_callback("visibilitychange", mark.as_ref().unchecked_ref());
    }
    mark.forget();
}

/// Save when the page goes out of sight or away: a phone can kill a tab in the background
/// without another word, so the last chance is when it is hidden.
fn leave_hooks(app: &Rc<RefCell<App>>, saves: &Rc<RefCell<storage::Saves>>) {
    use wasm_bindgen::JsCast;
    use wasm_bindgen::closure::Closure;
    let Some(window) = web_sys::window() else {
        return;
    };
    let leave = {
        let (app, saves) = (app.clone(), saves.clone());
        move || {
            if let (Ok(mut app), Ok(mut saves)) = (app.try_borrow_mut(), saves.try_borrow_mut()) {
                saves.leave(&mut app);
            }
        }
    };
    let hidden = {
        let leave = leave.clone();
        Closure::<dyn FnMut()>::new(move || {
            let hidden = web_sys::window()
                .and_then(|w| w.document())
                .is_some_and(|d| d.visibility_state() == web_sys::VisibilityState::Hidden);
            if hidden {
                leave();
            }
        })
    };
    let gone = Closure::<dyn FnMut()>::new(leave);
    if let Some(document) = window.document() {
        let _ = document
            .add_event_listener_with_callback("visibilitychange", hidden.as_ref().unchecked_ref());
    }
    for name in ["pagehide", "beforeunload"] {
        let _ = window.add_event_listener_with_callback(name, gone.as_ref().unchecked_ref());
    }
    // They live as long as the page.
    hidden.forget();
    gone.forget();
}

/// The edge of a solid button, as the terminal draws it, is made of glyphs from Unicode's
/// "Symbols for Legacy Computing" (the quarter circles and the upper quarter bar) that the
/// page's font lacks: the browser takes each from some other font, with its own width and
/// height, and the edge comes out ragged. Even the blocks the font does have leave a seam
/// between cells. So in the browser a button is a plain colored box: its whole edge is
/// spaces with the button's color as the background.
///
/// Each cell is judged alone, so a card flying over part of a button (which hides a corner)
/// cannot leave the rest of the edge raw for a frame. The corners and the upper bar are only
/// ever a button's; the lower bar (when it has no background, unlike the intro's mud) too.
/// The half blocks at the sides are also used by the art and by the small badges, so one counts
/// only when a filled edge cell of its own color is just above or below it.
fn use_covered_glyphs(buf: &mut ratzilla::ratatui::buffer::Buffer) {
    use ratzilla::ratatui::style::Color;
    fn fill(cell: &mut ratzilla::ratatui::buffer::Cell) {
        let color = cell.fg;
        cell.set_symbol(" ").set_bg(color);
    }
    for cell in &mut buf.content {
        match cell.symbol() {
            "\u{1FBEE}" | "\u{1FBED}" | "\u{1FBEC}" | "\u{1FBEF}" | "\u{1FB82}" => fill(cell),
            "\u{2582}" if cell.bg == Color::Reset => fill(cell),
            _ => {}
        }
    }
    let area = buf.area;
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            let cell = &buf[(x, y)];
            if !matches!(cell.symbol(), "\u{2590}" | "\u{258C}") || cell.bg != Color::Reset {
                continue;
            }
            let color = cell.fg;
            let edge = |y: Option<u16>| {
                y.filter(|&y| y >= area.top() && y < area.bottom())
                    .is_some_and(|y| buf[(x, y)].symbol() == " " && buf[(x, y)].bg == color)
            };
            if edge(y.checked_sub(1)) || edge(y.checked_add(1)) {
                fill(&mut buf[(x, y)]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn web(code: KeyCode, ctrl: bool, alt: bool, shift: bool) -> WebKey {
        WebKey {
            code,
            ctrl,
            alt,
            shift,
        }
    }

    fn mapped(code: KeyCode, shift: bool) -> Option<(Key, KeyModifiers)> {
        match key(web(code, false, false, shift)) {
            Some(Event::Key(k)) => Some((k.code, k.modifiers)),
            Some(_) => panic!("not a key"),
            None => None,
        }
    }

    #[test]
    fn the_keys_web_md_names_reach_the_game() {
        let plain = KeyModifiers::NONE;
        for (code, want) in [
            (KeyCode::Char('a'), Key::Char('a')),
            (KeyCode::Char(' '), Key::Char(' ')),
            (KeyCode::Char('/'), Key::Char('/')),
            (KeyCode::Char('\''), Key::Char('\'')),
            (KeyCode::Enter, Key::Enter),
            (KeyCode::Backspace, Key::Backspace),
            (KeyCode::Tab, Key::Tab),
            (KeyCode::Left, Key::Left),
            (KeyCode::Right, Key::Right),
            (KeyCode::Up, Key::Up),
            (KeyCode::Down, Key::Down),
            (KeyCode::PageUp, Key::PageUp),
            (KeyCode::PageDown, Key::PageDown),
            (KeyCode::Home, Key::Home),
            (KeyCode::End, Key::End),
            (KeyCode::Delete, Key::Delete),
            (KeyCode::Esc, Key::Esc),
            (KeyCode::F(1), Key::F(1)),
            (KeyCode::F(10), Key::F(10)),
        ] {
            assert_eq!(mapped(code.clone(), false), Some((want, plain)), "{code:?}");
        }
    }

    #[test]
    fn shift_tab_is_back_tab_and_an_unknown_key_is_dropped() {
        let (code, mods) = mapped(KeyCode::Tab, true).unwrap();
        assert_eq!(code, Key::BackTab);
        assert!(mods.contains(KeyModifiers::SHIFT));
        assert_eq!(mapped(KeyCode::Unidentified, false), None);
    }

    #[test]
    fn modifiers_are_carried() {
        let Some(Event::Key(k)) = key(web(KeyCode::Char('c'), true, true, false)) else {
            panic!("no key");
        };
        assert!(k.modifiers.contains(KeyModifiers::CONTROL));
        assert!(k.modifiers.contains(KeyModifiers::ALT));
        assert!(!k.modifiers.contains(KeyModifiers::SHIFT));
    }
}
