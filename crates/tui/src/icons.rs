//! Nerd Font glyphs. The game assumes a patched *Mono* font (one cell per
//! icon), so each is drawn as a single character. Most come from the Font
//! Awesome block (`U+F000..`); the room icons are newer Nerd Font glyphs.

use crate::{art, theme};
use gloam_core::incense::IncenseId;
use gloam_core::map::NodeKind;
use gloam_core::relic::RelicId;
use gloam_core::status::{Status, Tone};
use gloam_middle::entry::IconKind;
use ratatui::style::Color;

pub const DRAW: char = '\u{f0c5}'; // files-o
pub const DISCARD: char = '󰄠'; // nf-md-tray_arrow_down
pub const EXHAUST: char = '󰈸'; // nf-md-fire
/// What an enemy means to do.
pub const INTENT_ATTACK: char = '󰓥'; // nf-md-sword
pub const INTENT_BLOCK: char = ''; // shield
pub const INTENT_DEBUFF: char = ''; // arrow-down
pub const INTENT_STUNNED: char = ''; // debian swirl, nf-linux-debian
pub const INTENT_BUFF: char = ''; // arrow-up
// Gold, the rest and shop choices, and the deck are in `gloam_middle::glyph`: menu entry
// titles carry them.
pub const MAP: char = ''; // map
pub const LOG: char = ''; // file-text-o
pub const GEAR: char = ''; // cog = '\u{f013}'; // cog

/// The glyph for a kind of room.
pub fn room(kind: NodeKind) -> char {
    match kind {
        NodeKind::Fight => '󰞇',        // nf-md-sword_cross
        NodeKind::Elite => '',        // nf-fa-dragon
        NodeKind::Rest => '󰻝',         // nf-md-campfire
        NodeKind::Shop => '󱃁',         // nf-md-storefront_outline
        NodeKind::Event => '\u{f059}', // nf-fa-question_circle
        NodeKind::Treasure => '󰜦',     // nf-md-treasure_chest
        NodeKind::Boss => '',         // nf-fa-crown
    }
}

/// One distinct glyph per relic; each relic owns its own.
pub fn relic(id: RelicId) -> char {
    art::relic_icon(id)
}

/// One distinct glyph per incense.
pub fn incense(id: IncenseId) -> char {
    art::incense_icon(id)
}

/// The glyph that leads a menu entry's title.
pub fn entry_icon(kind: IconKind) -> char {
    match kind {
        IconKind::Relic(id) => relic(id),
        IconKind::Incense(id) => incense(id),
    }
}

const X: char = ''; // times

/// The glyphs for a status, each with its color. A crossed-out icon
/// such as Weak uses a grey base and a red cross.
pub fn status(s: Status) -> Vec<(char, Color)> {
    if s.broken() {
        return vec![(art::status_glyph(s), theme::DIM), (X, theme::BAD)];
    }
    vec![(art::status_glyph(s), tone_color(s.tone()))]
}

/// The shade this front end draws a tone in.
fn tone_color(t: Tone) -> Color {
    match t {
        Tone::Attack => theme::ATTACK,
        Tone::Good => theme::GOOD,
        Tone::Bad => theme::BAD,
        Tone::Block => theme::BLOCK,
        Tone::Gold => theme::GOLD,
        Tone::Power => theme::POWER,
        Tone::Dim => theme::DIM,
    }
}

/// The glyphs alone, for places that color the whole thing one way.
pub fn status_glyphs(s: Status) -> String {
    status(s).into_iter().map(|(c, _)| c).collect()
}

#[cfg(test)]
mod tests;
