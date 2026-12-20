//! A solid button with rounded corners, for a black terminal.
//!
//! Its edge is made of quarter circles and thin bars drawn in the button's color with no
//! background, so the corners really are round: the terminal's own background shows in
//! the cut-away part of each cell. Only the inside has a background, with the text on it.

use crate::theme;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};

const TOP_LEFT: &str = "🯮";
const TOP_RIGHT: &str = "🯭";
const BOTTOM_LEFT: &str = "🯬";
const BOTTOM_RIGHT: &str = "🯯";
const TOP: &str = "▂";
const BOTTOM: &str = "🮂";
const LEFT: &str = "▐";
const RIGHT: &str = "▌";

/// The least width of a button.
const MIN_WIDTH: u16 = 5;

/// How wide a button must be to show `text`: a side on each end, and at least five wide.
pub fn button_width(text: &str) -> u16 {
    (text.chars().count() as u16 + 2).max(MIN_WIDTH)
}

/// Draw a three-row button in `rect`. `lit` is false for one that cannot be used (or is
/// spent): it takes the dim color instead of `color`.
pub fn draw_solid_button(f: &mut Frame, rect: Rect, text: &str, color: Color, lit: bool) {
    if rect.height < 3 || rect.width < MIN_WIDTH {
        return;
    }
    let color = if lit { color } else { theme::DIM };
    let edge = Style::new().fg(color).bg(Color::Reset);
    let inside = Style::new()
        .fg(Color::Black)
        .bg(color)
        .add_modifier(Modifier::BOLD);
    let buf = f.buffer_mut();
    let (left, right) = (rect.x, rect.right() - 1);
    let (top, mid, bottom) = (rect.y, rect.y + 1, rect.y + 2);
    let mut put = |x: u16, y: u16, symbol: &str, style: Style| {
        let cell = &mut buf[(x, y)];
        cell.reset();
        cell.set_symbol(symbol).set_style(style);
    };
    put(left, top, TOP_LEFT, edge);
    put(right, top, TOP_RIGHT, edge);
    put(left, bottom, BOTTOM_LEFT, edge);
    put(right, bottom, BOTTOM_RIGHT, edge);
    put(left, mid, LEFT, edge);
    put(right, mid, RIGHT, edge);
    for x in left + 1..right {
        put(x, top, TOP, edge);
        put(x, bottom, BOTTOM, edge);
    }
    // The text, centered on the colored inside.
    let room = (right - left - 1) as usize;
    let text: String = text.chars().take(room).collect();
    let pad = room - text.chars().count();
    let before = pad / 2;
    let mut cells: Vec<String> = Vec::new();
    cells.extend((0..before).map(|_| " ".to_string()));
    cells.extend(text.chars().map(|c| c.to_string()));
    cells.extend((0..pad - before).map(|_| " ".to_string()));
    for (i, symbol) in cells.iter().enumerate() {
        put(left + 1 + i as u16, mid, symbol, inside);
    }
}
