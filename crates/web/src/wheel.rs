//! The scroll wheel. Ratzilla has no wheel events, so the page listens itself and hands the
//! game its own `ScrollUp`/`ScrollDown`/`ScrollLeft`/`ScrollRight` at the cell under the
//! pointer.
//!
//! A mouse wheel notch sends 100 px (or 3 lines), a trackpad swipe many small amounts. Each
//! axis adds them up and gives one tick per [`TICK_PX`], keeping the rest for next time, and
//! at most [`MAX_TICKS`] ticks per event, so a swipe is smooth and never a flood.

use crate::storage::Saves;
use gloam_tui::app::App;
use gloam_tui::input::{Event, KeyModifiers, MouseEvent, MouseEventKind};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

/// How much wheel is one tick: a mouse wheel notch.
pub const TICK_PX: f64 = 100.0;
/// The most ticks one wheel event gives.
pub const MAX_TICKS: i32 = 5;
/// What a line of wheel is worth in pixels, when the browser counts lines.
const LINE_PX: f64 = 40.0;

/// One axis of wheel, in pixels not yet turned into ticks.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Axis(f64);

impl Axis {
    /// Add `delta` pixels (positive is down or right); the ticks it makes (negative: the
    /// other way).
    pub fn add(&mut self, delta: f64) -> i32 {
        self.add_by(delta, TICK_PX)
    }

    /// [`Axis::add`], with one tick every `tick` pixels (a swipe's ticks are smaller).
    pub fn add_by(&mut self, delta: f64, tick: f64) -> i32 {
        if !delta.is_finite() || !tick.is_finite() || tick <= 0.0 {
            return 0;
        }
        // Turning back does not first pay off what was left going the other way.
        if self.0 != 0.0 && delta != 0.0 && (self.0 < 0.0) != (delta < 0.0) {
            self.0 = 0.0;
        }
        self.0 += delta;
        let whole = (self.0 / tick).trunc() as i32;
        let ticks = whole.clamp(-MAX_TICKS, MAX_TICKS);
        // What a clamped swipe has over is dropped, not stored up for later.
        self.0 = if ticks == whole {
            self.0 - f64::from(ticks) * tick
        } else {
            0.0
        };
        ticks
    }
}

/// Pixels of a wheel event's `delta` in `mode` (0 pixels, 1 lines, 2 pages).
pub fn pixels(delta: f64, mode: u32, page_px: f64) -> f64 {
    match mode {
        1 => delta * LINE_PX,
        2 => delta * page_px,
        _ => delta,
    }
}

/// The cell of a `cols` x `rows` grid drawn in a box of `width` x `height` at (`left`, `top`),
/// under the point (`x`, `y`).
pub fn cell_at(
    (x, y): (f64, f64),
    (left, top, width, height): (f64, f64, f64, f64),
    (cols, rows): (u16, u16),
) -> (u16, u16) {
    if width <= 0.0 || height <= 0.0 || cols == 0 || rows == 0 {
        return (0, 0);
    }
    let col = ((x - left) / width * f64::from(cols)).floor().max(0.0) as u16;
    let row = ((y - top) / height * f64::from(rows)).floor().max(0.0) as u16;
    (col.min(cols - 1), row.min(rows - 1))
}

/// Hand the game `ticks` (across, down; negative is left or up) of scrolling at `cell`, then
/// save what it changed. The wheel and a swipe both end here.
pub fn scroll(
    app: &Rc<RefCell<App>>,
    saves: &Rc<RefCell<Saves>>,
    (column, row): (u16, u16),
    modifiers: KeyModifiers,
    (ticks_x, ticks_y): (i32, i32),
) {
    let Ok(mut app) = app.try_borrow_mut() else {
        return;
    };
    let mut send = |kind: MouseEventKind, times: i32| {
        for _ in 0..times {
            app.handle_event(&Event::Mouse(MouseEvent {
                kind,
                column,
                row,
                modifiers,
            }));
        }
    };
    let down = ticks_y.signum() > 0;
    send(
        if down {
            MouseEventKind::ScrollDown
        } else {
            MouseEventKind::ScrollUp
        },
        ticks_y.abs(),
    );
    let right = ticks_x.signum() > 0;
    send(
        if right {
            MouseEventKind::ScrollRight
        } else {
            MouseEventKind::ScrollLeft
        },
        ticks_x.abs(),
    );
    if let Ok(mut saves) = saves.try_borrow_mut() {
        saves.flush(&mut app);
    }
}

/// The grid's box on the page: left, top, width, height.
pub fn grid_box(window: &web_sys::Window) -> (f64, f64, f64, f64) {
    window
        .document()
        .and_then(|d| d.get_element_by_id("term"))
        .map(|t| t.get_bounding_client_rect())
        .map(|r| (r.left(), r.top(), r.width(), r.height()))
        .unwrap_or((0.0, 0.0, 1.0, 1.0))
}

/// Listen for the wheel on the page. `size` is the grid's columns and rows, kept up to date by
/// the drawing.
pub fn hook(
    app: &Rc<RefCell<App>>,
    saves: &Rc<RefCell<Saves>>,
    size: &Rc<Cell<(u16, u16)>>,
    dirty: &Rc<Cell<bool>>,
) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let (app, saves, size, dirty) = (app.clone(), saves.clone(), size.clone(), dirty.clone());
    let (mut y, mut x) = (Axis::default(), Axis::default());
    let closure = Closure::<dyn FnMut(web_sys::WheelEvent)>::new(move |e: web_sys::WheelEvent| {
        // Ctrl+wheel zooms the page: the browser's.
        if e.ctrl_key() {
            return;
        }
        dirty.set(true);
        let Some(window) = web_sys::window() else {
            return;
        };
        let page = window
            .inner_height()
            .ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(900.0);
        let mode = e.delta_mode();
        let ticks_y = y.add(pixels(e.delta_y(), mode, page));
        let ticks_x = x.add(pixels(e.delta_x(), mode, page));
        let (column, row) = cell_at(
            (f64::from(e.client_x()), f64::from(e.client_y())),
            grid_box(&window),
            size.get(),
        );
        let mut modifiers = KeyModifiers::NONE;
        if e.shift_key() {
            modifiers |= KeyModifiers::SHIFT;
        }
        if e.alt_key() {
            modifiers |= KeyModifiers::ALT;
        }
        scroll(&app, &saves, (column, row), modifiers, (ticks_x, ticks_y));
    });
    let options = web_sys::AddEventListenerOptions::new();
    options.set_passive(false);
    let _ = window.add_event_listener_with_callback_and_add_event_listener_options(
        "wheel",
        closure.as_ref().unchecked_ref(),
        &options,
    );
    // It lives as long as the page.
    closure.forget();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_notch_is_one_tick() {
        let mut a = Axis::default();
        assert_eq!(a.add(100.0), 1);
        assert_eq!(a.add(-100.0), -1);
    }

    #[test]
    fn a_swipe_adds_up_and_keeps_the_rest() {
        let mut a = Axis::default();
        let ticks: i32 = (0..25).map(|_| a.add(10.0)).sum();
        assert_eq!(ticks, 2);
        assert_eq!(a.add(50.0), 1);
    }

    #[test]
    fn one_event_gives_few_ticks() {
        let mut a = Axis::default();
        assert_eq!(a.add(5000.0), MAX_TICKS);
        assert_eq!(a.add(0.0), 0);
        assert_eq!(a.add(-5000.0), -MAX_TICKS);
    }

    #[test]
    fn turning_back_drops_what_was_left() {
        let mut a = Axis::default();
        a.add(90.0);
        assert_eq!(a.add(-20.0), 0);
        assert_eq!(a.add(-80.0), -1);
        assert_eq!(a.add(f64::NAN), 0);
    }

    #[test]
    fn a_smaller_tick_gives_more_ticks() {
        let mut a = Axis::default();
        assert_eq!(a.add_by(25.0, 10.0), 2);
        assert_eq!(a.add_by(5.0, 10.0), 1, "the 5 kept from before counts");
        assert_eq!(a.add_by(10.0, 0.0), 0, "no tick size, no ticks");
    }

    #[test]
    fn lines_and_pages_are_pixels() {
        assert_eq!(pixels(3.0, 0, 800.0), 3.0);
        assert_eq!(pixels(3.0, 1, 800.0), 120.0);
        assert_eq!(pixels(1.0, 2, 800.0), 800.0);
    }

    #[test]
    fn the_cell_under_the_pointer() {
        let b = (10.0, 20.0, 1500.0, 800.0);
        assert_eq!(cell_at((10.0, 20.0), b, (150, 40)), (0, 0));
        assert_eq!(cell_at((760.0, 420.0), b, (150, 40)), (75, 20));
        assert_eq!(cell_at((9999.0, 9999.0), b, (150, 40)), (149, 39));
        assert_eq!(cell_at((0.0, 0.0), b, (150, 40)), (0, 0));
        assert_eq!(cell_at((5.0, 5.0), b, (0, 0)), (0, 0));
    }
}
