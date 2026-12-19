//! A small picture of the act's ancient, drawn at the foot of the map: a few
//! Nerd Font glyphs set in box-drawing and block characters, in the ancient's colors.

use super::ancient_look::look;
use crate::theme::DIM;
use gloam_core::ancient::Ancient;
use ratatui::Frame;
use ratatui::style::{Color, Style};

pub const W: u16 = 7;
pub const H: u16 = 3;

/// Each row is its cells, one char each, and a same-length string of what colors them:
/// `F` fold, `B` body, `G` glow, `M` mote; a space for an empty cell.
pub type Rows = [(&'static str, &'static str); H as usize];

pub fn rows(who: Ancient) -> Rows {
    match who {
        // A hanging lantern: flame above, lamp between the hood's arcs.
        Ancient::Lamplighter => [
            ("   \u{f06d}   ", "   G   "), // fire
            (" ╭─\u{f0eb}─╮ ", " FFGFF "), // lightbulb-o
            ("  ╰┃╯  ", "  FBF  "),
        ],
        // A gate with the warden's key between two shields.
        Ancient::Gravewarden => [
            (" ▗▄▄▄▖ ", " FFFFF "),
            (" █\u{f132}\u{f084}\u{f132}█ ", " BGFGB "), // shield, key, shield
            (" ▀▀▀▀▀ ", " BBBBB "),
        ],
        // A cloud over a bolt, and ash drifting down to a heap.
        Ancient::Ashweather => [
            (" ░ \u{f0c2} ░ ", " M F M "), // cloud
            ("░░ \u{f0e7} ░░", "MM G MM"), // bolt
            (" ▒▒▒▒▒ ", " MMBMM "),
        ],
    }
}

/// Draw the emblem with its top left at `(x, y)`. `dim` greys it (the act is over).
pub fn draw(f: &mut Frame, x: u16, y: u16, who: Ancient, dim: bool) {
    let l = look(who);
    for (dy, (text, tones)) in rows(who).into_iter().enumerate() {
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
            let color = if dim { DIM } else { color };
            if let Some(cell) = f.buffer_mut().cell_mut((x + dx as u16, y + dy as u16)) {
                cell.set_char(c).set_style(Style::new().fg(color));
            }
        }
    }
}

#[cfg(test)]
mod tests;
