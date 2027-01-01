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
pub const DISCARD: char = '\u{f0120}'; // nf-md-tray_arrow_down
pub const EXHAUST: char = '\u{f0238}'; // nf-md-fire
/// What an enemy means to do.
pub const INTENT_ATTACK: char = '\u{f04e5}'; // nf-md-sword
pub const INTENT_BLOCK: char = '\u{f132}'; // shield
pub const INTENT_DEBUFF: char = '\u{f063}'; // arrow-down
pub const INTENT_STUNNED: char = '\u{f306}'; // debian swirl, nf-linux-debian
pub const INTENT_BUFF: char = '\u{f062}'; // arrow-up
/// What leads a menu entry's title: the deck, gold, resting, upgrading, removing, and a
/// relic for sale.
pub const DECK: char = '\u{f24d}'; // clone
pub const GOLD: char = '\u{ede8}'; // nf-fa-coins
pub const HEAL: char = '\u{f004}'; // heart
pub const UPGRADE: char = '\u{f062}'; // arrow-up
pub const REMOVE: char = '\u{f1f8}'; // trash
pub const STAR: char = '\u{f005}'; // star
pub const MAP: char = '\u{f279}'; // map
pub const LOG: char = '\u{f0f6}'; // file-text-o
pub const GEAR: char = '\u{f013}'; // cog

/// The glyph for a kind of room.
pub fn room(kind: NodeKind) -> char {
    match kind {
        NodeKind::Fight => '\u{f0787}',    // nf-md-sword_cross
        NodeKind::Elite => '\u{eef8}',     // nf-fa-dragon
        NodeKind::Rest => '\u{f0edd}',     // nf-md-campfire
        NodeKind::Shop => '\u{f10c1}',     // nf-md-storefront_outline
        NodeKind::Event => '\u{f059}',     // nf-fa-question_circle
        NodeKind::Treasure => '\u{f0726}', // nf-md-treasure_chest
        NodeKind::Boss => '\u{edeb}',      // nf-fa-crown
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
        IconKind::Deck => DECK,
        IconKind::Gold => GOLD,
        IconKind::Heal => HEAL,
        IconKind::Upgrade => UPGRADE,
        IconKind::Remove => REMOVE,
        IconKind::Star => STAR,
    }
}

const X: char = '\u{f00d}'; // times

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
