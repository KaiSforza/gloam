//! Colors. The game says what a piece of text is (`Tone`); this says what color that is.

use bevy_vello::prelude::peniko;
use gloam_core::incense::IncenseId;
use gloam_middle::tone::Tone;

/// A color as red, green and blue bytes.
pub type Rgb = [u8; 3];

pub const TEXT: Rgb = [222, 222, 232];
pub const DIM: Rgb = [115, 115, 135];
pub const ATTACK: Rgb = [232, 96, 96];
pub const SKILL: Rgb = [96, 164, 240];
pub const POWER: Rgb = [192, 128, 240];
pub const GOLD: Rgb = [242, 202, 84];
pub const HP: Rgb = [222, 72, 72];
pub const BLOCK: Rgb = [112, 172, 232];
pub const ENERGY: Rgb = [250, 214, 90];
pub const GOOD: Rgb = [112, 204, 124];
pub const BAD: Rgb = [238, 104, 104];
pub const ACCENT: Rgb = [154, 124, 232];
pub const SELECT: Rgb = [255, 232, 130];
pub const STATUS: Rgb = [226, 138, 72];
pub const CURSE: Rgb = [150, 110, 170];
pub const KEYWORD: Rgb = [120, 214, 232];
pub const INCENSE: Rgb = [240, 196, 150];
pub const COMMON: Rgb = [150, 150, 160];
pub const UNCOMMON: Rgb = [96, 164, 240];

/// The page behind everything, and the colors of panels on it.
pub const PAGE: Rgb = [15, 13, 20];
pub const PANEL: Rgb = [23, 21, 28];
pub const PANEL_LIT: Rgb = [42, 33, 64];

pub fn tone(tone: Tone) -> Rgb {
    match tone {
        Tone::Text => TEXT,
        Tone::Dim => DIM,
        Tone::Good => GOOD,
        Tone::Bad => BAD,
        Tone::Keyword => KEYWORD,
        Tone::Energy => ENERGY,
        Tone::Hp => HP,
        Tone::Block => BLOCK,
        Tone::Attack => ATTACK,
        Tone::Power => POWER,
        Tone::Gold => GOLD,
        Tone::Common => COMMON,
        Tone::Uncommon => UNCOMMON,
        Tone::Skill => SKILL,
        Tone::Status => STATUS,
        Tone::Curse => CURSE,
        Tone::Accent => ACCENT,
        Tone::Select => SELECT,
        Tone::Incense => INCENSE,
        Tone::IncenseOf(id) => incense(id),
    }
}

/// An incense's own color, for its icon: no two are alike.
pub fn incense(id: IncenseId) -> Rgb {
    use IncenseId::*;
    match id {
        Stone => [150, 172, 196],
        Fervor => [244, 150, 64],
        Life => [238, 112, 150],
        Bloody => [214, 52, 62],
        Talon => [176, 132, 88],
        Mantle => [128, 148, 168],
        Sigil => [176, 120, 224],
        Grace => [240, 224, 128],
        Kindred => [112, 214, 178],
        Wildfire => [255, 104, 36],
        Needle => [206, 216, 236],
        Venom => [184, 232, 56],
        Hex => [232, 88, 206],
        Seedling => [84, 176, 98],
    }
}

/// `c` as a Vello color.
pub fn vello(c: Rgb) -> peniko::Color {
    peniko::Color::from_rgb8(c[0], c[1], c[2])
}

/// `c` as a Bevy color.
pub fn bevy(c: Rgb) -> bevy::prelude::Color {
    bevy::prelude::Color::srgb_u8(c[0], c[1], c[2])
}
