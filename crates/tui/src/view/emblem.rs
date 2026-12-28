//! The ancient's emblem and the icon of the act's boss, drawn on the map. The pictures
//! themselves live with the ancients in core (`ancient/<name>.rs`); this only colours
//! and places them, in the ancient's colors.

use super::ancient_look::look;
use crate::art::EMBLEM_H;
use crate::theme::DIM;
use gloam_core::ancient::Ancient;
use ratatui::Frame;
use ratatui::style::{Color, Modifier, Style};

pub const H: u16 = EMBLEM_H as u16;

/// How wide this ancient's emblem is.
pub fn width(who: Ancient) -> u16 {
    crate::art::emblem(who)
        .iter()
        .map(|(t, _)| t.chars().count())
        .max()
        .unwrap_or(0) as u16
}

/// How a picture is painted.
#[derive(Clone, Copy, Debug)]
pub enum Paint {
    /// In its own colors.
    Full,
    /// In its own colors, dimmed: a thing not yet within reach.
    Faded,
    /// All one grey: it is over.
    Grey,
    /// Every cell in one style (a highlight).
    Over(Style),
}

/// Draw rows of (cells, tones) with their top left at `(x, y)`. Empty cells are left
/// as they are.
pub fn paint(f: &mut Frame, x: u16, y: u16, rows: &[(&str, &str)], who: Ancient, how: Paint) {
    let l = look(who);
    for (dy, (text, tones)) in rows.iter().enumerate() {
        for (dx, (c, t)) in text.chars().zip(tones.chars()).enumerate() {
            if c == ' ' {
                continue;
            }
            let color: Color = match t {
                'G' => l.glow,
                'B' => l.body,
                'M' => l.mote_color,
                _ => l.fold,
            };
            let style = match how {
                Paint::Full => Style::new().fg(color),
                Paint::Faded => Style::new().fg(color).add_modifier(Modifier::DIM),
                Paint::Grey => Style::new().fg(DIM),
                Paint::Over(s) => s,
            };
            if let Some(cell) = f.buffer_mut().cell_mut((x + dx as u16, y + dy as u16)) {
                cell.set_char(c).set_style(style);
            }
        }
    }
}

/// Draw the emblem. `dim` greys it (the act is under way).
pub fn draw(f: &mut Frame, x: u16, y: u16, who: Ancient, dim: bool) {
    let how = if dim { Paint::Grey } else { Paint::Full };
    paint(f, x, y, &crate::art::emblem(who), who, how);
}

#[cfg(test)]
mod tests;
