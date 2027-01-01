//! Colors.

use gloam_core::card::CardKind;
use gloam_core::status::Status;
use ratatui::style::{Color, Modifier, Style};

pub const TEXT: Color = Color::Rgb(222, 222, 232);
pub const DIM: Color = Color::Rgb(115, 115, 135);
pub const ATTACK: Color = Color::Rgb(232, 96, 96);
pub const SKILL: Color = Color::Rgb(96, 164, 240);
pub const POWER: Color = Color::Rgb(192, 128, 240);
pub const GOLD: Color = Color::Rgb(242, 202, 84);
pub const HP: Color = Color::Rgb(222, 72, 72);
pub const BLOCK: Color = Color::Rgb(112, 172, 232);
pub const ENERGY: Color = Color::Rgb(250, 214, 90);
pub const GOOD: Color = Color::Rgb(112, 204, 124);
pub const BAD: Color = Color::Rgb(238, 104, 104);
pub const ACCENT: Color = Color::Rgb(154, 124, 232);
pub const SELECT: Color = Color::Rgb(255, 232, 130);
/// Pointing at a room you cannot pick yet: a cool look-ahead, not a choice.
pub const PEEK: Color = Color::Rgb(120, 200, 235);
/// Behind a top-bar button when the bar is Large (two rows): the target a finger aims at.
pub const BAR_BUTTON: Color = Color::Rgb(44, 44, 62);
/// Behind the chosen room's box on the map: dim, so the paths through it still show.
pub const MAP_BOX: Color = Color::Rgb(46, 52, 78);
/// Status cards (Burn).
pub const STATUS: Color = Color::Rgb(226, 138, 72);
/// The Haunter's color: card borders.
pub const CHARACTER: Color = Color::Rgb(184, 156, 240);
/// The Keeper's color: card borders.
pub const KEEPER: Color = Color::Rgb(240, 176, 88);
/// Borders of status cards and tokens.
pub const CARD_GRAY: Color = Color::Rgb(150, 150, 160);
/// Borders of curses.
pub const CURSE_GRAY: Color = Color::Rgb(84, 84, 98);
/// Curse cards' names and text.
pub const CURSE: Color = Color::Rgb(150, 110, 170);
/// Game words in card text (Weak, Exhaust, ...).
pub const KEYWORD: Color = Color::Rgb(120, 214, 232);

/// The name of an incense on a reward line: warm, so it doesn't read as a relic's violet.
pub const INCENSE: Color = Color::Rgb(240, 196, 150);

/// An incense's own color, for its icon: no two are alike.
pub fn incense_color(id: gloam_core::incense::IncenseId) -> Color {
    use gloam_core::incense::IncenseId::*;
    match id {
        Stone => Color::Rgb(150, 172, 196),
        Fervor => Color::Rgb(244, 150, 64),
        Life => Color::Rgb(238, 112, 150),
        Bloody => Color::Rgb(214, 52, 62),
        Talon => Color::Rgb(176, 132, 88),
        Mantle => Color::Rgb(128, 148, 168),
        Sigil => Color::Rgb(176, 120, 224),
        Grace => Color::Rgb(240, 224, 128),
        Kindred => Color::Rgb(112, 214, 178),
        Wildfire => Color::Rgb(255, 104, 36),
        Needle => Color::Rgb(206, 216, 236),
        Venom => Color::Rgb(184, 232, 56),
        Hex => Color::Rgb(232, 88, 206),
        Seedling => Color::Rgb(84, 176, 98),
    }
}

pub use crate::anim::mix;

/// A character's color: their card borders.
pub fn character_color(character: gloam_core::character::Character) -> Color {
    use gloam_core::character::Character;
    match character {
        Character::Haunter => CHARACTER,
        Character::Keeper => KEEPER,
        Character::Witch => Color::Rgb(122, 184, 124),
    }
}

pub fn kind_color(kind: CardKind) -> Color {
    match kind {
        CardKind::Attack => ATTACK,
        CardKind::Skill => SKILL,
        CardKind::Power => POWER,
        CardKind::StatusCard => STATUS,
        CardKind::Curse => CURSE,
    }
}

/// The border of a card: its character's color (a light purple for the Haunter, amber
/// for the Keeper, green for the Witch),
/// gray for status cards and created tokens like Slivers, a dark gray for
/// curses.
pub fn card_border(id: gloam_core::card::CardId) -> Color {
    use gloam_core::card::CardRarity;
    if id.def().kind == CardKind::Curse {
        CURSE_GRAY
    } else if id.def().kind == CardKind::StatusCard || id.rarity() == CardRarity::Special {
        CARD_GRAY
    } else {
        id.character().map_or(CARD_GRAY, character_color)
    }
}

/// The gem of a common card.
pub const COMMON: Color = Color::Rgb(170, 170, 185);
/// The gem of an uncommon card.
pub const UNCOMMON: Color = Color::Rgb(110, 190, 240);

/// The color for a role in the words `gloam_middle` builds.
pub fn tone_color(tone: gloam_middle::tone::Tone) -> Color {
    use gloam_middle::tone::Tone;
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
        Tone::IncenseOf(id) => incense_color(id),
    }
}

/// The color of a card's rarity gem. Starter and special cards have none.
pub fn rarity_color(rarity: gloam_core::card::CardRarity) -> Option<Color> {
    use gloam_core::card::CardRarity::*;
    match rarity {
        Common => Some(COMMON),
        Uncommon => Some(UNCOMMON),
        Rare => Some(GOLD),
        Starter | Special | Status | Curse => None,
    }
}

/// The letter beside a card's rarity gem (C, U, R), so rarity reads without colour.
pub fn rarity_letter(rarity: gloam_core::card::CardRarity) -> Option<char> {
    use gloam_core::card::CardRarity::*;
    match rarity {
        Common => Some('C'),
        Uncommon => Some('U'),
        Rare => Some('R'),
        Starter | Special | Status | Curse => None,
    }
}

/// Whether the environment value of `NO_COLOR` asks for no colour: any non-empty value
/// (<https://no-color.org>).
pub fn no_color_requested(value: Option<&std::ffi::OsStr>) -> bool {
    value.is_some_and(|v| !v.is_empty())
}

/// Turn a finished frame into one with no colours (`NO_COLOR`). Every fg and bg becomes the
/// terminal default. What colour said is kept by modifiers: a filled highlight (black text
/// on a coloured background: the selection, cost badges) is reversed, and dim text is dim.
pub fn strip_colors(buf: &mut ratatui::buffer::Buffer) {
    let dim_fg = [DIM, CURSE_GRAY];
    for cell in &mut buf.content {
        let filled = cell.bg != Color::Reset && cell.fg == Color::Black;
        if filled {
            cell.modifier.insert(Modifier::REVERSED);
        } else if dim_fg.contains(&cell.fg) {
            cell.modifier.insert(Modifier::DIM);
        }
        cell.fg = Color::Reset;
        cell.bg = Color::Reset;
    }
}

pub fn relic_rarity_color(rarity: gloam_core::relic::Rarity) -> Color {
    use gloam_core::relic::Rarity::*;
    match rarity {
        Starter => DIM,
        Common => Color::Rgb(170, 170, 185),
        Uncommon => Color::Rgb(110, 190, 240),
        Rare => GOLD,
        Ancient => Color::Rgb(190, 140, 240),
    }
}

/// The color of a status at `n` stacks (Strength and Energized turn red below zero).
pub fn status_color_at(status: Status, n: i32) -> Color {
    if status == Status::Debt {
        GOLD
    } else if status.is_debuff_at(n) {
        BAD
    } else {
        GOOD
    }
}

pub fn status_color(status: Status) -> Color {
    if status == Status::Debt {
        GOLD
    } else if status.is_debuff() {
        BAD
    } else {
        GOOD
    }
}

pub fn fg(color: Color) -> Style {
    Style::new().fg(color)
}

pub fn bold(color: Color) -> Style {
    Style::new().fg(color).add_modifier(Modifier::BOLD)
}
