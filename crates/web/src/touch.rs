//! Swipes on a touch screen. The page leaves a touch to the game (`touch-action: none`), so
//! the browser never scrolls and sends no wheel: a finger dragged across the grid is turned
//! into the game's own `ScrollUp`/`ScrollDown`/`ScrollLeft`/`ScrollRight`, at the cell where
//! it went down, as the wheel would be.
//!
//! The content follows the finger: dragging up scrolls down. One tick is [`TICK_Y`] pixels of
//! finger up or down and [`TICK_X`] across, whatever the grid's size: on a phone a row is only
//! a few pixels, and a tick often moves a selection by one. A tap still clicks: browsers make
//! the mouse events of a click only for a tap, and in case one makes them after a swipe as
//! well, mouse events just after a swipe that scrolled are dropped.

use crate::storage::Saves;
use crate::wheel::{Axis, cell_at, grid_box, scroll};
use gloam_tui::app::App;
use gloam_tui::input::KeyModifiers;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

/// Pixels (CSS) of swipe that make one tick up or down: about one easy finger step.
pub const TICK_Y: f64 = 32.0;
/// Pixels (CSS) of swipe that make one tick across.
pub const TICK_X: f64 = 48.0;
/// How long after a swipe the mouse events a browser may add are dropped, in ms.
const GUARD_MS: f64 = 400.0;

/// One finger on the grid, from the moment it goes down.
#[derive(Clone, Copy, Debug)]
pub struct Swipe {
    pointer: i32,
    last: (f64, f64),
    cell: (u16, u16),
    x: Axis,
    y: Axis,
    scrolled: bool,
}

impl Swipe {
    /// A finger, `pointer`, went down at `at` (page pixels), over `cell`.
    pub fn new(pointer: i32, at: (f64, f64), cell: (u16, u16)) -> Self {
        Swipe {
            pointer,
            last: at,
            cell,
            x: Axis::default(),
            y: Axis::default(),
            scrolled: false,
        }
    }

    /// The finger is now at `to`; the ticks (across, down) that makes. Moving up or left
    /// gives positive ticks: the content follows the finger.
    pub fn step(&mut self, to: (f64, f64)) -> (i32, i32) {
        let (dx, dy) = (self.last.0 - to.0, self.last.1 - to.1);
        self.last = to;
        let ticks = (self.x.add_by(dx, TICK_X), self.y.add_by(dy, TICK_Y));
        if ticks != (0, 0) {
            self.scrolled = true;
        }
        ticks
    }

    /// Whether this finger has scrolled anything yet (so it is no tap).
    pub fn scrolled(&self) -> bool {
        self.scrolled
    }
}

fn now(window: &web_sys::Window) -> f64 {
    window.performance().map(|p| p.now()).unwrap_or(0.0)
}

fn listen<E: wasm_bindgen::convert::FromWasmAbi + 'static>(
    window: &web_sys::Window,
    event: &str,
    capture: bool,
    f: impl FnMut(E) + 'static,
) {
    let closure = Closure::<dyn FnMut(E)>::new(f);
    let options = web_sys::AddEventListenerOptions::new();
    options.set_passive(false);
    options.set_capture(capture);
    let _ = window.add_event_listener_with_callback_and_add_event_listener_options(
        event,
        closure.as_ref().unchecked_ref(),
        &options,
    );
    // It lives as long as the page.
    closure.forget();
}

/// Listen for swipes on the page. `size` is the grid's columns and rows, kept up to date by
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
    let swipe: Rc<Cell<Option<Swipe>>> = Rc::new(Cell::new(None));
    // When the last swipe that scrolled ended (ms), for dropping the mouse events after it.
    let swiped_at: Rc<Cell<f64>> = Rc::new(Cell::new(f64::NEG_INFINITY));

    let is_finger = |e: &web_sys::PointerEvent| e.pointer_type() == "touch" && e.is_primary();

    {
        let (swipe, size) = (swipe.clone(), size.clone());
        let w = window.clone();
        listen(
            &window,
            "pointerdown",
            false,
            move |e: web_sys::PointerEvent| {
                if !is_finger(&e) {
                    return;
                }
                let at = (f64::from(e.client_x()), f64::from(e.client_y()));
                let cell = cell_at(at, grid_box(&w), size.get());
                swipe.set(Some(Swipe::new(e.pointer_id(), at, cell)));
            },
        );
    }
    {
        let (swipe, dirty) = (swipe.clone(), dirty.clone());
        let (app, saves) = (app.clone(), saves.clone());
        listen(
            &window,
            "pointermove",
            false,
            move |e: web_sys::PointerEvent| {
                let Some(mut s) = swipe.get() else {
                    return;
                };
                if !is_finger(&e) || e.pointer_id() != s.pointer {
                    return;
                }
                let ticks = s.step((f64::from(e.client_x()), f64::from(e.client_y())));
                swipe.set(Some(s));
                if ticks != (0, 0) {
                    e.prevent_default();
                    dirty.set(true);
                    scroll(&app, &saves, s.cell, KeyModifiers::NONE, ticks);
                }
            },
        );
    }
    for end in ["pointerup", "pointercancel"] {
        let (swipe, swiped_at) = (swipe.clone(), swiped_at.clone());
        let w = window.clone();
        listen(&window, end, false, move |e: web_sys::PointerEvent| {
            let Some(s) = swipe.get() else {
                return;
            };
            if e.pointer_id() != s.pointer {
                return;
            }
            if s.scrolled() {
                swiped_at.set(now(&w));
            }
            swipe.set(None);
        });
    }
    // A swipe is no click: the mouse events a browser may add after one are dropped before
    // the game (which listens further down) sees them.
    for mouse in ["mousedown", "mouseup", "click"] {
        let swiped_at = swiped_at.clone();
        let w = window.clone();
        listen(&window, mouse, true, move |e: web_sys::MouseEvent| {
            if now(&w) - swiped_at.get() < GUARD_MS {
                e.stop_immediate_propagation();
                e.prevent_default();
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dragging_up_scrolls_down() {
        let mut s = Swipe::new(1, (100.0, 300.0), (10, 20));
        assert_eq!(s.step((100.0, 300.0 - TICK_Y)), (0, 1));
        assert_eq!(s.step((100.0, 300.0 + TICK_Y)), (0, -2));
        assert!(s.scrolled());
    }

    #[test]
    fn a_small_wobble_is_still_a_tap() {
        let mut s = Swipe::new(1, (100.0, 300.0), (10, 20));
        assert_eq!(s.step((103.0, 290.0)), (0, 0));
        assert_eq!(s.step((101.0, 305.0)), (0, 0));
        assert!(!s.scrolled());
    }

    #[test]
    fn a_slow_drag_adds_up() {
        let mut s = Swipe::new(1, (0.0, 200.0), (0, 0));
        let down: i32 = (1..=16)
            .map(|i| s.step((0.0, 200.0 - 4.0 * f64::from(i))).1)
            .sum();
        assert_eq!(down, 2, "64 px of 32 px ticks");
    }

    #[test]
    fn dragging_left_scrolls_right() {
        let mut s = Swipe::new(1, (200.0, 100.0), (0, 0));
        assert_eq!(s.step((200.0 - TICK_X, 100.0)), (1, 0));
    }

    #[test]
    fn a_flick_is_a_few_ticks_not_a_flood() {
        // 150 px up, as a short flick on a phone: four ticks, not the nine of two grid rows.
        let mut s = Swipe::new(1, (0.0, 300.0), (0, 0));
        let down: i32 = (1..=12)
            .map(|i| s.step((0.0, 300.0 - 12.5 * f64::from(i))).1)
            .sum();
        assert_eq!(down, 4);
    }
}
