//! Reusable drawing pieces: bars, cards, placeholder art.

mod button;

pub use button::{button_width, draw_solid_button};

use crate::art::Pose;
use crate::icons;
use crate::theme::{self, bold, fg};
use gloam_core::card::{CardDef, CardId, CardRef, Segment};
use gloam_core::character::Character;
use gloam_core::combat::Combat;
use gloam_core::enemy::EnemyKind;
use gloam_core::relic::RelicId;
use gloam_core::status::Statuses;
use gloam_middle::cards::kind_label;
use gloam_middle::text as mt;
use gloam_middle::text::badge_text;
use gloam_middle::tone::Tone as Role;
use ratatui::Frame;
use ratatui::buffer::Buffer;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, Paragraph, Widget, Wrap};

pub const CARD_W: u16 = 16;
pub const CARD_H: u16 = 15;
/// Background of the cost block on a card you can't play.
const CARD_DIM_BG: Color = Color::Rgb(58, 58, 70);

/// The glyph art uses for glowing eyes; drawn in its own color.
pub const EYE: char = '◉';

/// A bar like `████░░░░`. A creature with any HP left always shows at least
/// one filled cell.
pub fn bar(cur: i32, max: i32, width: usize) -> String {
    let filled = if max <= 0 || cur <= 0 {
        0
    } else {
        ((cur as usize * width).div_ceil(max as usize)).clamp(1, width)
    };
    format!("{}{}", "█".repeat(filled), "░".repeat(width - filled))
}

/// Energy dots: a full dot for each point you have (even above your usual
/// amount), and an empty one for each point you are short of it.
pub fn orbs(cur: i32, max: i32) -> String {
    let full = cur.max(0) as usize;
    let empty = (max - cur.max(0)).max(0) as usize;
    format!("{}{}", "●".repeat(full), "○".repeat(empty))
}

/// Status icons with their counts, packed into lines of at most `width`
/// cells so a crowd of them wraps instead of being cut off.
pub fn status_lines(statuses: &Statuses, width: u16) -> Vec<Line<'static>> {
    let mut lines: Vec<Line<'static>> = Vec::new();
    let mut cur: Vec<Span<'static>> = Vec::new();
    let mut used = 0u16;
    for (s, n) in statuses.iter() {
        // Glyphs say which status it is; a negative Strength or Dexterity
        // is a debuff, so it turns red.
        let negative = s.is_debuff_at(n) && !s.is_debuff();
        let mut entry: Vec<Span<'static>> = Vec::new();
        for (glyph, color) in icons::status(s) {
            let color = if negative { theme::BAD } else { color };
            entry.push(Span::styled(glyph.to_string(), bold(color)));
        }
        entry.push(Span::styled(
            if s.counted() {
                format!(" {n}")
            } else {
                format!(" {}", s.name())
            },
            fg(if negative { theme::BAD } else { theme::TEXT }),
        ));
        let w: u16 = entry
            .iter()
            .map(|sp| sp.content.chars().count() as u16)
            .sum();
        let gap = if cur.is_empty() { 0 } else { 2 };
        if !cur.is_empty() && used + gap + w > width {
            lines.push(Line::from(std::mem::take(&mut cur)));
            used = 0;
        }
        if !cur.is_empty() {
            cur.push(Span::raw("  "));
            used += 2;
        }
        cur.extend(entry);
        used += w;
    }
    if !cur.is_empty() {
        lines.push(Line::from(cur));
    }
    lines
}

/// A rect of size `w` x `h` centered in `area` (shrunk to fit).
pub fn centered(area: Rect, w: u16, h: u16) -> Rect {
    let w = w.min(area.width);
    let h = h.min(area.height);
    Rect::new(
        area.x + (area.width - w) / 2,
        area.y + (area.height - h) / 2,
        w,
        h,
    )
}

pub fn contains(rect: Rect, x: u16, y: u16) -> bool {
    x >= rect.x && x < rect.x + rect.width && y >= rect.y && y < rect.y + rect.height
}

// ---- placeholder art ----------------------------------------------------
//
// All art is drawn with box-drawing and block characters, not ASCII.

/// A card's face. The art tables live in [crate::art].
pub fn card_art(id: CardId) -> [&'static str; 5] {
    crate::art::card(id)
}

/// The portrait of an enemy. Elites are a little taller and bosses taller
/// still; the rest are six lines.
pub fn enemy_art(kind: EnemyKind) -> &'static [&'static str] {
    crate::art::enemy(kind)
}

/// A character's portrait: each character owns its own.
pub fn player_art(character: gloam_core::character::Character) -> &'static [&'static str] {
    crate::art::character(character)
}

/// How a character's picture is lit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tone {
    Normal,
    /// Not the one chosen.
    Dim,
    /// A flash over everything, for a hit.
    Flash(Color),
    /// Picked out, as the target of a card.
    Bright,
}

/// The colour of one labelled part of a character's picture (see
/// [`crate::art::character_parts`]).
pub fn player_part_color(character: gloam_core::character::Character, part: char) -> Color {
    let rgb = Color::Rgb;
    match (character, part) {
        (Character::Haunter, 'N') => rgb(214, 196, 160),
        (Character::Haunter, 'S') => rgb(236, 230, 214),
        (Character::Haunter, 'V') => rgb(58, 44, 92),
        (Character::Haunter, 'E') => rgb(124, 255, 156),
        (Character::Haunter, 'A') => rgb(214, 208, 234),
        (Character::Haunter, 'T') => rgb(112, 92, 158),
        (Character::Haunter, _) => rgb(132, 116, 190),
        (Character::Keeper, 'H') => rgb(196, 132, 84),
        (Character::Keeper, 'F') => rgb(236, 204, 164),
        (Character::Keeper, 'E') => rgb(255, 244, 190),
        (Character::Keeper, 'A') => rgb(214, 150, 96),
        (Character::Keeper, 'L') => rgb(150, 154, 172),
        (Character::Keeper, 'G') => rgb(255, 204, 92),
        (Character::Keeper, 'B') => rgb(120, 82, 60),
        (Character::Keeper, _) => rgb(220, 152, 92),
        (Character::Witch, 'H') => rgb(52, 94, 62),
        (Character::Witch, 'E') => rgb(193, 240, 162),
        (Character::Witch, 'F') => rgb(225, 188, 164),
        (Character::Witch, 'M') => rgb(191, 100, 79),
        (Character::Witch, 'S') => rgb(229, 210, 173),
        (Character::Witch, 'P') => rgb(226, 240, 164),
        (Character::Witch, _) => rgb(98, 148, 82),
    }
}

/// A character's picture, each part in its own colour. Eyes and flames are bold.
pub fn player_lines(character: gloam_core::character::Character, tone: Tone) -> Vec<Line<'static>> {
    player_lines_blinking(character, tone, false)
}

/// [`player_lines`], with the eyes shut when `blink` is set.
pub fn player_lines_blinking(
    character: gloam_core::character::Character,
    tone: Tone,
    blink: bool,
) -> Vec<Line<'static>> {
    player_lines_posed(character, Pose::Normal, tone, blink, None)
}

/// How bright the Keeper's flame burns `ms` into the animation, 0 to 1: a slow breath
/// with a random shimmer on it, never the same twice. It is only a shade (the colour
/// runs from a little under its own to a little over), as with the lamp the Lamplighter
/// holds, so the flame is never out.
pub fn flame_level(ms: u64) -> f32 {
    let step = |n: u64| -> f32 {
        let mut z = n.wrapping_add(0x9E37_79B9_7F4A_7C15);
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) % 1000) as f32 / 1000.0
    };
    // Random levels every 90 ms, eased from one to the next.
    let (n, into) = (ms / 90, (ms % 90) as f32 / 90.0);
    let eased = into * into * (3.0 - 2.0 * into);
    let jitter = step(n) + (step(n + 1) - step(n)) * eased;
    let breath = 0.5 + 0.5 * (ms as f32 / 1_700.0 * std::f32::consts::TAU).sin();
    (0.65 * jitter + 0.35 * breath).clamp(0.0, 1.0)
}

/// The width of a character's portrait standing there: the room it is centred in.
pub fn portrait_width(character: gloam_core::character::Character) -> usize {
    crate::art::character(character)
        .iter()
        .map(|row| row.chars().count())
        .max()
        .unwrap_or(0)
}

/// A character's picture in one pose, each part in its own colour. The eyes are shut
/// when `blink` is set. With `flame` (the animation clock in ms) the Keeper's lamp
/// flickers.
pub fn player_lines_posed(
    character: gloam_core::character::Character,
    pose: Pose,
    tone: Tone,
    blink: bool,
    flame: Option<u64>,
) -> Vec<Line<'static>> {
    let frame = crate::art::frame(character, pose);
    let (art, parts) = (&frame.art, &frame.parts);
    art.iter()
        .zip(parts)
        .map(|(row, labels)| {
            let mut spans: Vec<Span<'static>> = Vec::new();
            let mut run = String::new();
            let mut run_style: Option<Style> = None;
            let flush = |spans: &mut Vec<Span<'static>>, run: &mut String, style: Option<Style>| {
                if let Some(s) = style
                    && !run.is_empty()
                {
                    spans.push(Span::styled(std::mem::take(run), s));
                }
            };
            for (c, label) in row.chars().zip(labels.chars()) {
                let c = if blink && label == 'E' { '─' } else { c };
                let mut color = player_part_color(character, label);
                // The lamp's flame gutters: dim and small, then bright and full.
                let level = (character == Character::Keeper && label == 'G' && c == '✦')
                    .then_some(flame)
                    .flatten()
                    .map(flame_level);
                match tone {
                    Tone::Normal => {
                        // As the Lamplighter's lamp: always lit, only ever a little
                        // dimmer or brighter, never the flame itself changing.
                        if let Some(l) = level {
                            let dim = theme::mix(color, Color::Rgb(18, 18, 26), 0.3);
                            let hot = theme::mix(color, Color::Rgb(255, 255, 255), 0.3);
                            color = theme::mix(dim, hot, l);
                        }
                    }
                    Tone::Dim => color = theme::mix(color, theme::DIM, 0.65),
                    Tone::Flash(f) => color = f,
                    Tone::Bright => color = theme::mix(color, Color::Rgb(255, 255, 255), 0.35),
                }
                let glow =
                    matches!(label, 'E' | 'G') || (character == Character::Witch && label == 'P');
                let style = if glow { bold(color) } else { fg(color) };
                if run_style != Some(style) {
                    flush(&mut spans, &mut run, run_style);
                    run_style = Some(style);
                }
                run.push(c);
            }
            flush(&mut spans, &mut run, run_style);
            Line::from(spans)
        })
        .collect()
}

/// The colours of an enemy: its outline, its body, a touch of accent, and its eyes.
#[derive(Clone, Copy)]
pub struct EnemyPalette {
    pub outline: Color,
    pub fill: Color,
    pub accent: Color,
    pub eye: Color,
}

pub fn enemy_palette(kind: EnemyKind) -> EnemyPalette {
    let p = |o: (u8, u8, u8), f: (u8, u8, u8), a: (u8, u8, u8), e: (u8, u8, u8)| EnemyPalette {
        outline: Color::Rgb(o.0, o.1, o.2),
        fill: Color::Rgb(f.0, f.1, f.2),
        accent: Color::Rgb(a.0, a.1, a.2),
        eye: Color::Rgb(e.0, e.1, e.2),
    };
    match kind {
        EnemyKind::MireLeech => p(
            (178, 112, 116),
            (118, 66, 78),
            (214, 130, 130),
            (255, 84, 84),
        ),
        EnemyKind::BogWisp => p(
            (110, 214, 204),
            (64, 152, 156),
            (196, 255, 244),
            (224, 255, 255),
        ),
        EnemyKind::RotHound => p(
            (190, 132, 98),
            (126, 86, 64),
            (228, 178, 128),
            (255, 88, 44),
        ),
        EnemyKind::LanternToad => p(
            (132, 186, 98),
            (84, 126, 62),
            (255, 224, 110),
            (255, 232, 130),
        ),
        EnemyKind::CinderMoth => p(
            (222, 160, 116),
            (156, 106, 84),
            (255, 146, 64),
            (255, 124, 44),
        ),
        EnemyKind::HollowPilgrim => p(
            (184, 184, 196),
            (112, 112, 128),
            (226, 206, 156),
            (255, 214, 124),
        ),
        EnemyKind::SporeCluster => p(
            (164, 186, 120),
            (112, 134, 84),
            (236, 236, 156),
            (255, 232, 124),
        ),
        EnemyKind::Sporeling => p(
            (178, 198, 134),
            (122, 144, 92),
            (240, 240, 170),
            (255, 236, 140),
        ),
        EnemyKind::GutterRat => p(
            (172, 150, 126),
            (116, 98, 82),
            (228, 168, 168),
            (244, 74, 74),
        ),
        EnemyKind::DrownedWarden => p(
            (122, 164, 188),
            (74, 108, 132),
            (160, 214, 180),
            (124, 255, 206),
        ),
        EnemyKind::TwinBell => p(
            (224, 186, 104),
            (168, 136, 74),
            (255, 234, 158),
            (255, 214, 108),
        ),
        EnemyKind::MotherMire => p(
            (164, 122, 186),
            (106, 74, 128),
            (222, 170, 232),
            (255, 86, 150),
        ),
        EnemyKind::MarshCrawler => p(
            (132, 162, 88),
            (86, 108, 58),
            (198, 218, 116),
            (255, 96, 64),
        ),
        EnemyKind::CandleWraith => p(
            (238, 220, 176),
            (196, 176, 136),
            (255, 196, 96),
            (255, 176, 64),
        ),
        EnemyKind::TallowBrute => p(
            (222, 198, 148),
            (172, 146, 106),
            (255, 206, 116),
            (255, 114, 64),
        ),
        EnemyKind::MireMidge => p(
            (160, 160, 118),
            (112, 112, 86),
            (216, 216, 156),
            (255, 96, 96),
        ),
        EnemyKind::HexedStag => p(
            (186, 158, 220),
            (118, 96, 158),
            (236, 206, 148),
            (255, 106, 206),
        ),
        EnemyKind::GraveDigger => p(
            (150, 140, 120),
            (98, 88, 74),
            (190, 170, 110),
            (255, 200, 90),
        ),
        EnemyKind::ShroudWidow => p(
            (196, 170, 200),
            (120, 96, 130),
            (236, 210, 236),
            (255, 100, 170),
        ),
        EnemyKind::CairnCrawler => p(
            (150, 156, 160),
            (100, 106, 112),
            (188, 200, 170),
            (120, 230, 200),
        ),
        EnemyKind::WakeMourner => p(
            (176, 176, 206),
            (104, 104, 140),
            (210, 214, 255),
            (170, 200, 255),
        ),
        EnemyKind::OssuaryKnight => p(
            (214, 208, 190),
            (140, 134, 118),
            (244, 230, 170),
            (150, 255, 220),
        ),
        EnemyKind::ReedShade => p(
            (150, 190, 150),
            (86, 120, 92),
            (210, 240, 190),
            (190, 255, 160),
        ),
        EnemyKind::GlassGolem => p(
            (120, 124, 150),
            (70, 72, 96),
            (200, 210, 255),
            (255, 150, 90),
        ),
        EnemyKind::Mortsafe => p(
            (150, 156, 164),
            (98, 104, 114),
            (200, 188, 150),
            (255, 180, 90),
        ),
        EnemyKind::Pallbearer => p(
            (168, 150, 126),
            (110, 96, 78),
            (214, 190, 140),
            (255, 170, 90),
        ),
        EnemyKind::Sexton => p(
            (200, 176, 210),
            (110, 86, 130),
            (240, 214, 150),
            (120, 255, 210),
        ),
        EnemyKind::SootSprite => p(
            (150, 150, 160),
            (84, 84, 96),
            (200, 160, 130),
            (255, 150, 60),
        ),
        EnemyKind::HailWisp => p(
            (170, 214, 240),
            (100, 150, 190),
            (230, 246, 255),
            (240, 252, 255),
        ),
        EnemyKind::CinderHound => p(
            (210, 120, 90),
            (130, 66, 52),
            (255, 170, 70),
            (255, 210, 80),
        ),
        EnemyKind::AshWretch => p(
            (176, 170, 162),
            (110, 106, 100),
            (214, 200, 170),
            (255, 90, 60),
        ),
        EnemyKind::Thunderhead => p(
            (150, 160, 206),
            (88, 96, 140),
            (255, 236, 120),
            (255, 244, 150),
        ),
        EnemyKind::CinderColossus => p(
            (200, 110, 70),
            (120, 60, 44),
            (255, 180, 60),
            (255, 230, 100),
        ),
        EnemyKind::AshenTempest => p(
            (190, 196, 226),
            (104, 110, 150),
            (255, 220, 100),
            (255, 120, 60),
        ),
        EnemyKind::Lampwright => p(
            (240, 196, 110),
            (160, 120, 60),
            (255, 240, 160),
            (255, 255, 200),
        ),
        EnemyKind::BarrowCrow => p(
            (110, 110, 140),
            (60, 60, 84),
            (200, 180, 120),
            (255, 110, 110),
        ),
        EnemyKind::GravelGhoul => p(
            (140, 160, 120),
            (88, 104, 76),
            (190, 200, 140),
            (255, 230, 100),
        ),
        EnemyKind::TombWight => p(
            (150, 200, 210),
            (84, 118, 130),
            (220, 250, 255),
            (120, 255, 230),
        ),
        EnemyKind::CoffinMimic => p(
            (160, 120, 90),
            (104, 70, 50),
            (240, 220, 170),
            (255, 60, 60),
        ),
        EnemyKind::BonePiper => p(
            (220, 214, 190),
            (150, 144, 124),
            (255, 200, 120),
            (255, 170, 90),
        ),
        EnemyKind::WindingSheet => p(
            (230, 226, 236),
            (168, 164, 184),
            (200, 200, 255),
            (110, 110, 170),
        ),
        EnemyKind::HollowPenitent => p(
            (170, 150, 150),
            (110, 90, 92),
            (255, 120, 120),
            (255, 200, 160),
        ),
        EnemyKind::Reliquary => p(
            (224, 196, 120),
            (150, 126, 70),
            (255, 240, 170),
            (170, 255, 240),
        ),
        EnemyKind::CairnKing => p(
            (190, 170, 140),
            (120, 104, 86),
            (255, 215, 100),
            (255, 90, 70),
        ),
        EnemyKind::EmberImp => p(
            (240, 130, 90),
            (150, 70, 50),
            (255, 200, 80),
            (255, 240, 120),
        ),
        EnemyKind::SlagBeetle => p(
            (130, 120, 130),
            (80, 70, 84),
            (255, 150, 60),
            (255, 200, 60),
        ),
        EnemyKind::GaleHarrier => p(
            (150, 200, 230),
            (90, 130, 160),
            (240, 250, 255),
            (255, 255, 150),
        ),
        EnemyKind::SootHag => p(
            (140, 130, 120),
            (84, 76, 70),
            (200, 160, 220),
            (190, 255, 120),
        ),
        EnemyKind::CharredZealot => p(
            (160, 130, 110),
            (100, 78, 64),
            (255, 210, 90),
            (255, 150, 40),
        ),
        EnemyKind::StaticWisp => p(
            (200, 210, 255),
            (120, 130, 190),
            (255, 255, 140),
            (225, 235, 255),
        ),
        EnemyKind::SmokeDrake => p(
            (150, 150, 170),
            (90, 90, 110),
            (255, 140, 70),
            (255, 180, 60),
        ),
        EnemyKind::ObsidianSentinel => p(
            (120, 110, 150),
            (60, 52, 84),
            (190, 150, 255),
            (255, 90, 200),
        ),
        EnemyKind::SlagTitan => p(
            (210, 140, 90),
            (130, 80, 56),
            (255, 220, 110),
            (255, 120, 40),
        ),
    }
}

/// What a cell of an enemy's picture is made of: the roles of its colour layer.
#[derive(Clone, Copy)]
enum Part {
    Eye,
    Accent,
    Body,
    Outline,
}

/// The part a colour role of an enemy sprite names (see docs/art.md).
fn part_of_role(role: &str) -> Part {
    match role {
        "eye" => Part::Eye,
        "accent" => Part::Accent,
        "body" => Part::Body,
        _ => Part::Outline,
    }
}

/// The part of a glyph, for art that is not a sprite's own: it was altered (crumbled, dying,
/// eyes shut), so there is no colour layer for it.
fn part_of_glyph(c: char) -> Part {
    match c {
        EYE => Part::Eye,
        '▼' | '▲' | '◦' | '╌' | '━' => Part::Accent,
        '░' | '▒' | '▓' | '█' | '▄' | '▀' | '▌' | '▐' => Part::Body,
        _ => Part::Outline,
    }
}

/// An enemy's picture in its own colours: outlines, solid body (darker lower down),
/// accents, and glowing eyes. The sprite's own picture takes them from its colour layer; art
/// that was altered (crumbling, dying, shut eyes) is passed in too and is coloured by glyph.
pub fn enemy_lines(art: &[&str], kind: EnemyKind, tone: Tone) -> Vec<Line<'static>> {
    let pal = enemy_palette(kind);
    let sprite = crate::art::enemy_sprite(kind);
    // A frame's own picture is coloured by its colour layer.
    let layer = sprite
        .frames
        .iter()
        .find(|frame| frame.art == art)
        .and_then(|frame| frame.color);
    let width = art.iter().map(|l| l.chars().count()).max().unwrap_or(0);
    let rows = art.len().max(1) as f32;
    art.iter()
        .enumerate()
        .map(|(y, row)| {
            let depth = y as f32 / rows;
            let mut spans: Vec<Span<'static>> = Vec::new();
            let mut run = String::new();
            let mut run_style: Option<Style> = None;
            let padded = format!("{row:<width$}");
            let letters: Vec<char> = layer.map_or_else(Vec::new, |l| l[y].chars().collect());
            for (x, c) in padded.chars().enumerate() {
                let part = match (layer, letters.get(x)) {
                    (Some(_), Some(&l)) if l != ' ' => {
                        sprite.role(l).map_or(Part::Outline, part_of_role)
                    }
                    (Some(_), _) => Part::Outline,
                    (None, _) => part_of_glyph(c),
                };
                let (mut color, glow) = match part {
                    Part::Eye => (pal.eye, true),
                    Part::Accent => (pal.accent, false),
                    Part::Body => (
                        theme::mix(pal.fill, Color::Rgb(24, 24, 34), depth * 0.45),
                        false,
                    ),
                    Part::Outline => (pal.outline, false),
                };
                match tone {
                    Tone::Normal => {}
                    Tone::Dim => color = theme::mix(color, theme::DIM, 0.65),
                    Tone::Flash(f) => color = f,
                    Tone::Bright => color = theme::mix(color, Color::Rgb(255, 255, 255), 0.35),
                }
                let style = if glow { bold(color) } else { fg(color) };
                if run_style != Some(style) {
                    if let Some(s) = run_style
                        && !run.is_empty()
                    {
                        spans.push(Span::styled(std::mem::take(&mut run), s));
                    }
                    run_style = Some(style);
                }
                run.push(c);
            }
            if let Some(s) = run_style
                && !run.is_empty()
            {
                spans.push(Span::styled(run, s));
            }
            Line::from(spans)
        })
        .collect()
}

/// Art as colored lines. [`EYE`] glyphs get `eye`; everything else `base`.
/// Lines are padded to the widest one, so centering moves the art as a block
/// instead of each line on its own (which would shear the picture).
pub fn art_lines(art: &[&str], base: Color, eye: Color) -> Vec<Line<'static>> {
    let width = art.iter().map(|l| l.chars().count()).max().unwrap_or(0);
    art.iter()
        .map(|l| {
            let padded = format!("{l:<width$}");
            let mut spans: Vec<Span<'static>> = Vec::new();
            let mut run = String::new();
            for c in padded.chars() {
                if c == EYE {
                    if !run.is_empty() {
                        spans.push(Span::styled(std::mem::take(&mut run), fg(base)));
                    }
                    spans.push(Span::styled(c.to_string(), bold(eye)));
                } else {
                    run.push(c);
                }
            }
            if !run.is_empty() {
                spans.push(Span::styled(run, fg(base)));
            }
            Line::from(spans)
        })
        .collect()
}

// ---- cards --------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
pub struct CardLook {
    pub selected: bool,
    pub playable: bool,
}

/// Rules text with adjusted numbers colored: green when the real value is
/// higher than the printed one, red when lower, and game words (Weak,
/// Exhaust, ...) highlighted. With `colorize` off (an unplayable card)
/// everything uses `base`.
pub fn segment_spans(segs: &[Segment], base: Style, colorize: bool) -> Vec<Span<'static>> {
    segs.iter()
        .map(|s| match s {
            Segment::Text(t) => Span::styled(t.clone(), base),
            Segment::Keyword(_, t) => {
                let style = if colorize { bold(theme::KEYWORD) } else { base };
                Span::styled(t.clone(), style)
            }
            Segment::Number {
                shown,
                base: printed,
            } => {
                let style = if !colorize || shown == printed {
                    base
                } else if shown > printed {
                    bold(theme::GOOD)
                } else {
                    bold(theme::BAD)
                };
                Span::styled(shown.to_string(), style)
            }
        })
        .collect()
}

/// The rules text of a card with no statuses in play.
pub fn plain_segments(card: CardRef) -> Vec<Segment> {
    card.def().segments(&Statuses::default(), None)
}

pub fn draw_card(f: &mut Frame, area: Rect, card: CardRef, look: CardLook, desc: &[Segment]) {
    draw_card_with_cost(f, area, card, look, desc, None);
}

/// Like [`draw_card`], showing `cost_now` on the badge (green when it is below the printed
/// cost) instead of the printed cost.
pub fn draw_card_with_cost(
    f: &mut Frame,
    area: Rect,
    card: CardRef,
    look: CardLook,
    desc: &[Segment],
    cost_now: Option<i32>,
) {
    render_card(f.buffer_mut(), area, card, look, desc, cost_now);
}

/// Where the parts of a card's face are, as rows from its top (the border is row 0).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CardRows {
    /// How many rows the name takes: one, or two for a long name.
    pub name_rows: u16,
    /// The first row of the artwork (five rows).
    pub art_top: u16,
    /// The first row of the rules text.
    pub text_top: u16,
}

/// Where the parts of `card`'s face are.
pub fn card_rows(card: CardRef) -> CardRows {
    let def = card.def();
    let name_rows = card_title(&def, (CARD_W - 2) as usize).len() as u16;
    let art_top = 1 + name_rows;
    CardRows {
        name_rows,
        art_top,
        text_top: art_top + 5,
    }
}

/// Draw a card into any buffer, so that a card can be drawn whole and then shown in part.
pub fn render_card(
    buf: &mut Buffer,
    area: Rect,
    card: CardRef,
    look: CardLook,
    desc: &[Segment],
    cost_now: Option<i32>,
) {
    render_card_with_later(buf, area, card, look, desc, cost_now, None);
}

/// [`render_card`], and when `cost_later` is a different cost from `cost_now` (a discount that
/// goes once another card is played) the badge says both: `0→2`.
pub fn render_card_with_later(
    buf: &mut Buffer,
    area: Rect,
    card: CardRef,
    look: CardLook,
    desc: &[Segment],
    cost_now: Option<i32>,
    cost_later: Option<i32>,
) {
    let id = card.id;
    let def = card.def();
    let color = theme::kind_color(def.kind);
    let border = if look.selected {
        bold(theme::SELECT)
    } else if look.playable {
        fg(theme::card_border(id))
    } else {
        fg(theme::DIM)
    };
    let name_style = if !look.playable {
        fg(theme::DIM)
    } else if def.upgraded {
        bold(theme::GOOD)
    } else {
        bold(theme::TEXT)
    };
    let kind = kind_label(def.kind);
    let mut bottom_left = Vec::new();
    if let Some(gem) = theme::rarity_color(id.rarity()) {
        bottom_left.push(Span::styled(" ◆ ", fg(gem)));
    }
    let mut block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(border)
        .title_bottom(Line::from(bottom_left))
        .title_bottom(Line::styled(format!(" {kind} "), fg(color)).right_aligned());
    if def.upgraded {
        let plus = if look.playable {
            bold(theme::GOOD)
        } else {
            fg(theme::DIM)
        };
        block = block.title(Line::styled(" + ", plus));
    }
    let inner = block.inner(area);
    Clear.render(area, buf);
    block.render(area, buf);

    // The energy cost: a block on the top right, over the border.
    let mut cost = badge_text(&def, cost_now);
    if let (Some(now), Some(later)) = (cost_now, cost_later)
        && !def.x_cost
        && now != later
    {
        cost = format!("{now}\u{2192}{later}");
    }
    let cheaper = !def.x_cost && cost_now.is_some_and(|c| c < def.cost);
    let badge_color = if cheaper { theme::GOOD } else { theme::ENERGY };
    let (edge, face) = if look.playable {
        (
            fg(badge_color),
            Style::new()
                .fg(Color::Black)
                .bg(badge_color)
                .add_modifier(Modifier::BOLD),
        )
    } else {
        (fg(CARD_DIM_BG), Style::new().fg(theme::DIM).bg(CARD_DIM_BG))
    };
    let face_text = format!(" {cost} ");
    let block_w = face_text.chars().count() as u16 + 2;
    Paragraph::new(Line::from(vec![
        Span::styled("▐", edge),
        Span::styled(face_text, face),
        Span::styled("▌", edge),
    ]))
    .render(
        Rect::new(area.right().saturating_sub(block_w + 1), area.y, block_w, 1),
        buf,
    );

    // The name first, then the artwork under it, then what the card does.
    let name = card_title(&def, inner.width as usize);
    let name_height = name.len() as u16;
    let [name_area, art_area, text_area] = Layout::vertical([
        Constraint::Length(name_height),
        Constraint::Length(5),
        Constraint::Min(0),
    ])
    .areas(inner);
    Paragraph::new(
        name.into_iter()
            .map(|line| Line::styled(line, name_style))
            .collect::<Vec<_>>(),
    )
    .alignment(Alignment::Center)
    .render(name_area, buf);
    let art_color = if look.playable { color } else { theme::DIM };
    Paragraph::new(art_lines(&card_art(id), art_color, art_color))
        .alignment(Alignment::Center)
        .render(art_area, buf);
    let text_style: Style = if look.playable {
        fg(theme::TEXT)
    } else {
        fg(theme::DIM)
    };
    Paragraph::new(Line::from(segment_spans(desc, text_style, look.playable)))
        .alignment(Alignment::Center)
        .wrap(Wrap { trim: true })
        .render(text_area, buf);
}

fn card_title(def: &CardDef, width: usize) -> Vec<String> {
    let shown = def.display_name();
    if shown.chars().count() <= width {
        vec![shown]
    } else {
        // Long names use the separator row. The upgrade mark stays on the top border.
        wrap_text(def.name, width)
    }
}

// ---- card tooltips --------------------------------------------------------

pub const TIP_W: u16 = 40;

/// Greedy word wrap.
pub fn wrap_text(text: &str, width: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut cur = String::new();
    for word in text.split_whitespace() {
        let len = cur.chars().count();
        if len > 0 && len + 1 + word.chars().count() > width {
            lines.push(std::mem::take(&mut cur));
        }
        if !cur.is_empty() {
            cur.push(' ');
        }
        cur.push_str(word);
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}

/// A line of ordinary text with game words highlighted.
pub(crate) fn keyworded(text: &str, base: Style) -> Line<'static> {
    Line::from(
        mt::keyworded(text)
            .into_iter()
            .map(|s| styled_span(&s, base))
            .collect::<Vec<_>>(),
    )
}

/// How a span of `gloam_middle` text looks: plain text takes `base`, the rest the color
/// of its tone.
fn span_style(tone: Role, bold: bool, base: Style) -> Style {
    match (tone, bold) {
        (Role::Text, false) => base,
        (_, true) => self::bold(theme::tone_color(tone)),
        (_, false) => fg(theme::tone_color(tone)),
    }
}

fn styled_span(s: &mt::Span, base: Style) -> Span<'static> {
    Span::styled(s.text.clone(), span_style(s.tone, s.bold, base))
}

/// Break the paragraph `spans` into rows of at most `width` characters, at spaces. Each
/// row has the words it holds, one space apart, with their tones.
fn wrap_spans(spans: &[mt::Span], width: usize, base: Style) -> Vec<Line<'static>> {
    type Char = (char, Role, bool);
    let mut words: Vec<Vec<Char>> = Vec::new();
    let mut open = false;
    for s in spans {
        for c in s.text.chars() {
            if c.is_whitespace() {
                open = false;
            } else {
                if !open {
                    words.push(Vec::new());
                    open = true;
                }
                words.last_mut().unwrap().push((c, s.tone, s.bold));
            }
        }
    }
    let mut rows: Vec<Vec<Char>> = Vec::new();
    let mut cur: Vec<Char> = Vec::new();
    for word in words {
        let len = cur.len();
        if len > 0 && len + 1 + word.len() > width {
            rows.push(std::mem::take(&mut cur));
        }
        if !cur.is_empty() {
            // The space between two words looks like the word before it, unless that one
            // is highlighted and the next is not.
            let before = cur[cur.len() - 1];
            let after = word[0];
            let like = if before.2 && !after.2 { after } else { before };
            cur.push((' ', like.1, like.2));
        }
        cur.extend(word);
    }
    if !cur.is_empty() {
        rows.push(cur);
    }
    rows.into_iter()
        .map(|row| {
            let mut out: Vec<mt::Span> = Vec::new();
            for (c, tone, bold) in row {
                match out.last_mut() {
                    Some(last) if last.tone == tone && last.bold == bold => last.text.push(c),
                    _ => out.push(mt::Span {
                        text: c.to_string(),
                        tone,
                        bold,
                    }),
                }
            }
            Line::from(out.iter().map(|s| styled_span(s, base)).collect::<Vec<_>>())
        })
        .collect()
}

/// Lines of `gloam_middle` text for the screen: the paragraphs broken to `width`, the
/// rest as they are, and plain text in `base`.
pub fn screen_lines(lines: Vec<mt::Line>, width: usize, base: Style) -> Vec<Line<'static>> {
    lines
        .into_iter()
        .flat_map(|l| {
            if l.wrap {
                wrap_spans(&l.spans, width, base)
            } else {
                vec![Line::from(
                    l.spans
                        .iter()
                        .map(|s| styled_span(s, base))
                        .collect::<Vec<_>>(),
                )]
            }
        })
        .collect()
}

/// What the popup next to a card says: which card it is, what its upgrade
/// would do (or that it has one), and what each of its game words means.
pub fn tooltip_lines(card: CardRef, width: usize) -> Vec<Line<'static>> {
    screen_lines(mt::card_tooltip(card), width, fg(theme::TEXT))
}

/// Where a tooltip goes relative to the card it describes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TipSide {
    /// Above the card, centered on it.
    Above,
    /// Beside the card: on its right if there is room, else its left.
    Beside,
    /// Under the anchor, left edges lined up (for things along the top bar).
    Below,
}

/// The rect for a popup of `w` x `h` next to `anchor`, kept inside `bounds`.
pub fn tooltip_rect(bounds: Rect, anchor: Rect, side: TipSide, w: u16, h: u16) -> Rect {
    let w = w.min(bounds.width);
    let h = h.min(bounds.height);
    let (x, y) = match side {
        TipSide::Above => (
            (anchor.x + anchor.width / 2).saturating_sub(w / 2),
            anchor.y.saturating_sub(h),
        ),
        TipSide::Beside => {
            let right = anchor.right() + 1;
            let x = if right + w <= bounds.right() {
                right
            } else {
                anchor.x.saturating_sub(w + 1)
            };
            (x, anchor.y)
        }
        TipSide::Below => (anchor.x, anchor.bottom()),
    };
    let x = x.clamp(bounds.x, bounds.right().saturating_sub(w).max(bounds.x));
    let y = y.clamp(bounds.y, bounds.bottom().saturating_sub(h).max(bounds.y));
    Rect::new(x, y, w, h)
}

/// What the popup over your energy says.
pub fn energy_tooltip_lines(c: &Combat, width: usize) -> Vec<Line<'static>> {
    screen_lines(mt::energy_tooltip(c), width, fg(theme::TEXT))
}

/// What the popup over a pile says: how many cards are in it and what it is for.
pub fn pile_tooltip_lines(
    kind: gloam_middle::text::PileKind,
    count: usize,
    width: usize,
) -> Vec<Line<'static>> {
    screen_lines(mt::pile_tooltip(kind, count), width, fg(theme::TEXT))
}

/// What the popup over End Turn says.
pub fn end_turn_tooltip_lines(c: &Combat, width: usize) -> Vec<Line<'static>> {
    screen_lines(mt::end_turn_tooltip(c), width, fg(theme::TEXT))
}

/// What the popup over an enemy says: HP and Block, what kind of thing it is,
/// what it intends to do (in words, no move names) and what each of its
/// statuses means.
pub fn enemy_tooltip_lines(c: &Combat, i: usize, width: usize) -> Vec<Line<'static>> {
    screen_lines(
        mt::enemy_tooltip(c, i, &icons::status_glyphs),
        width,
        fg(theme::TEXT),
    )
}

/// What the popup over you says: your numbers and what each status does.
pub fn player_tooltip_lines(c: &Combat, width: usize) -> Vec<Line<'static>> {
    screen_lines(
        mt::player_tooltip(c, &icons::status_glyphs),
        width,
        fg(theme::TEXT),
    )
}

/// What the popup over Mush says: his HP, and how he fights beside you.
pub fn mush_tooltip_lines(mush: gloam_core::combat::Mush, width: usize) -> Vec<Line<'static>> {
    screen_lines(mt::mush_tooltip(mush), width, fg(theme::TEXT))
}

/// What the popup over a relic says.
pub fn relic_tooltip_lines(relic: RelicId, width: usize) -> Vec<Line<'static>> {
    screen_lines(mt::relic_tooltip(relic), width, fg(theme::TEXT))
}

/// What the mouse resting on an incense says: what it does, and what can be done with it.
pub fn incense_tooltip_lines(
    id: gloam_core::incense::IncenseId,
    width: usize,
) -> Vec<Line<'static>> {
    screen_lines(mt::incense_tooltip(id), width, fg(theme::TEXT))
}

/// A relic's description wrapped to `width`, with the price it carries (if any) in red.
pub fn relic_text_lines(relic: RelicId, width: usize, base: Style) -> Vec<Line<'static>> {
    screen_lines(vec![mt::relic_text(relic)], width, base)
}

/// A plain titled popup next to `anchor`, sized to its lines.
pub fn draw_info_tooltip(
    f: &mut Frame,
    bounds: Rect,
    anchor: Rect,
    side: TipSide,
    title: &str,
    title_color: Color,
    lines: Vec<Line<'static>>,
) {
    let h = lines.len() as u16 + 2;
    let rect = tooltip_rect(bounds, anchor, side, TIP_W, h);
    f.render_widget(Clear, rect);
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(bold(theme::ACCENT))
        .title(Line::styled(format!(" {title} "), bold(title_color)));
    let inner = block.inner(rect);
    f.render_widget(block, rect);
    f.render_widget(
        Paragraph::new(lines),
        Rect::new(
            inner.x + 1,
            inner.y,
            inner.width.saturating_sub(2),
            inner.height,
        ),
    );
}

/// Draw the popup for `card` next to `anchor`. Drawn on top of whatever is
/// there, so call it after the cards.
pub fn draw_card_tooltip(f: &mut Frame, bounds: Rect, anchor: Rect, side: TipSide, card: CardRef) {
    let lines = tooltip_lines(card, (TIP_W - 4) as usize);
    let h = lines.len() as u16 + 2;
    let rect = tooltip_rect(bounds, anchor, side, TIP_W, h);
    draw_tooltip_box(f, rect, card, lines);
    draw_ghosts(f, bounds, rect, card);
}

/// Cards that this card creates, shown faded next to its popup: a preview,
/// not something you hold.
fn draw_ghosts(f: &mut Frame, bounds: Rect, tip: Rect, card: CardRef) {
    let made = card.def().created_cards();
    if made.is_empty() {
        return;
    }
    // To the right of the popup if there is room for all of them, else left.
    let total = made.len() as u16 * (CARD_W + 1);
    let x0 = if tip.right() + 1 + total <= bounds.right() {
        tip.right() + 1
    } else {
        tip.x.saturating_sub(total).max(bounds.x)
    };
    let y = tip
        .y
        .min(bounds.bottom().saturating_sub(CARD_H + 1))
        .max(bounds.y);
    for (i, (id, count)) in made.into_iter().enumerate() {
        let r = Rect::new(x0 + i as u16 * (CARD_W + 1), y, CARD_W, CARD_H);
        let ghost = CardRef::new(id);
        f.render_widget(Clear, r);
        draw_card(
            f,
            r,
            ghost,
            CardLook {
                selected: false,
                playable: false,
            },
            &plain_segments(ghost),
        );
        let buf = f.buffer_mut();
        for yy in r.y..r.bottom() {
            for xx in r.x..r.right() {
                buf[(xx, yy)].set_style(Style::new().add_modifier(Modifier::DIM));
            }
        }
        let label = format!("Creates {count}");
        f.render_widget(
            Paragraph::new(Line::styled(label, fg(theme::DIM))).centered(),
            Rect::new(r.x, r.bottom(), r.width, 1).intersection(bounds),
        );
    }
}

/// The popup, drawn into exactly `rect`.
pub fn draw_tooltip_box(f: &mut Frame, rect: Rect, card: CardRef, lines: Vec<Line<'static>>) {
    let def = card.def();
    f.render_widget(Clear, rect);
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(bold(theme::ACCENT))
        .title(Line::styled(
            format!(" {} ", def.display_name()),
            bold(theme::kind_color(def.kind)),
        ));
    let inner = block.inner(rect);
    f.render_widget(block, rect);
    f.render_widget(
        Paragraph::new(lines),
        Rect::new(
            inner.x + 1,
            inner.y,
            inner.width.saturating_sub(2),
            inner.height,
        ),
    );
}

#[cfg(test)]
mod tests;
