//! Reusable drawing pieces: bars, cards, placeholder art.

use crate::icons;
use crate::theme::{self, bold, fg};
use gloam_core::card::{CardId, CardKind, CardRef, Segment};
use gloam_core::combat::Combat;
use gloam_core::enemy::{EnemyKind, EnemyMove, MoveAction};
use gloam_core::keyword::split_keywords;
use gloam_core::relic::RelicId;
use gloam_core::status::{Status, Statuses};
use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, Paragraph, Wrap};

pub const CARD_W: u16 = 14;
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
        let negative = n < 0 && matches!(s, Status::Strength | Status::Dexterity);
        let mut entry: Vec<Span<'static>> = Vec::new();
        for (glyph, color) in icons::status(s) {
            let color = if negative { theme::BAD } else { color };
            entry.push(Span::styled(glyph.to_string(), bold(color)));
        }
        entry.push(Span::styled(
            format!(" {n}"),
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

/// A card's face. Each card owns its art; this is just where the UI asks for it.
pub fn card_art(id: CardId) -> [&'static str; 5] {
    id.art()
}

/// The portrait of an enemy. Elites are a little taller and bosses taller
/// still; the rest are six lines.
pub fn enemy_art(kind: EnemyKind) -> &'static [&'static str] {
    kind.art()
}

/// A character's portrait: each character owns its own.
pub fn player_art(character: gloam_core::character::Character) -> &'static [&'static str] {
    character.art()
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
/// [`gloam_core::character::CharacterSpec::art_parts`]).
pub fn player_part_color(character: gloam_core::character::Character, part: char) -> Color {
    use gloam_core::character::Character;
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
    }
}

/// A character's picture, each part in its own colour. Eyes and flames are bold.
pub fn player_lines(character: gloam_core::character::Character, tone: Tone) -> Vec<Line<'static>> {
    let art = character.art();
    let parts = character.art_parts();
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
                let mut color = player_part_color(character, label);
                match tone {
                    Tone::Normal => {}
                    Tone::Dim => color = theme::mix(color, theme::DIM, 0.65),
                    Tone::Flash(f) => color = f,
                    Tone::Bright => color = theme::mix(color, Color::Rgb(255, 255, 255), 0.35),
                }
                let glow = matches!(label, 'E' | 'G');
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

/// An enemy's picture in its own colours: outlines, solid body (darker lower down),
/// accents, and glowing eyes. The art is passed in so that crumbling art can be drawn too.
pub fn enemy_lines(art: &[&str], kind: EnemyKind, tone: Tone) -> Vec<Line<'static>> {
    let pal = enemy_palette(kind);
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
            for c in padded.chars() {
                let (mut color, glow) = match c {
                    EYE => (pal.eye, true),
                    '▼' | '▲' | '◦' | '╌' | '━' => (pal.accent, false),
                    '░' | '▒' | '▓' | '█' | '▄' | '▀' | '▌' | '▐' => (
                        theme::mix(pal.fill, Color::Rgb(24, 24, 34), depth * 0.45),
                        false,
                    ),
                    _ => (pal.outline, false),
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

pub fn kind_name(kind: CardKind) -> &'static str {
    match kind {
        CardKind::Attack => "Attack",
        CardKind::Skill => "Skill",
        CardKind::Power => "Power",
        CardKind::StatusCard => "Status",
        CardKind::Curse => "Curse",
    }
}

/// What the cost badge says: the label for an X or unplayable card, else the cost now.
pub fn badge_text(def: &gloam_core::card::CardDef, cost_now: Option<i32>) -> String {
    if def.unplayable || def.x_cost {
        def.cost_label()
    } else {
        cost_now.unwrap_or(def.cost).to_string()
    }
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
    // The name sits under the art, so it may use the whole inside. An upgraded
    // name gets its "+" when it fits; the "+" is always on the top border too.
    let shown = def.display_name();
    let name = if shown.chars().count() <= (CARD_W - 2) as usize {
        shown
    } else {
        def.name.to_string()
    };
    let kind = kind_name(def.kind);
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
    f.render_widget(Clear, area);
    f.render_widget(block, area);

    // The energy cost: a block on the top right, over the border.
    let cost = badge_text(&def, cost_now);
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
    f.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled("▐", edge),
            Span::styled(face_text, face),
            Span::styled("▌", edge),
        ])),
        Rect::new(area.right().saturating_sub(block_w + 1), area.y, block_w, 1),
    );

    let [art_area, name_area, rule_area, text_area] = Layout::vertical([
        Constraint::Length(5),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(0),
    ])
    .areas(inner);
    // A thin line between the name and what the card does.
    f.render_widget(
        Paragraph::new(Line::styled(
            "─".repeat(rule_area.width as usize),
            fg(theme::DIM),
        )),
        rule_area,
    );
    let art_color = if look.playable { color } else { theme::DIM };
    f.render_widget(
        Paragraph::new(art_lines(&card_art(id), art_color, art_color)).alignment(Alignment::Center),
        art_area,
    );
    f.render_widget(
        Paragraph::new(Line::styled(name, name_style)).alignment(Alignment::Center),
        name_area,
    );
    let text_style: Style = if look.playable {
        fg(theme::TEXT)
    } else {
        fg(theme::DIM)
    };
    f.render_widget(
        Paragraph::new(Line::from(segment_spans(desc, text_style, look.playable)))
            .alignment(Alignment::Center)
            .wrap(Wrap { trim: true }),
        text_area,
    );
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
fn keyworded(text: &str, base: Style) -> Line<'static> {
    Line::from(
        split_keywords(text)
            .into_iter()
            .map(|(k, s)| match k {
                Some(_) => Span::styled(s, bold(theme::KEYWORD)),
                None => Span::styled(s, base),
            })
            .collect::<Vec<_>>(),
    )
}

/// What the popup next to a card says: which card it is, what its upgrade
/// would do (or that it has one), and what each of its game words means.
pub fn tooltip_lines(card: CardRef, width: usize) -> Vec<Line<'static>> {
    let def = card.def();
    let mut lines: Vec<Line<'static>> = Vec::new();
    let kind = kind_name(def.kind);
    let rarity = card.id.rarity();
    lines.push(Line::from(vec![
        Span::styled(
            rarity.name(),
            bold(theme::rarity_color(rarity).unwrap_or(theme::DIM)),
        ),
        Span::styled(
            format!("  {kind}  Cost {}", def.cost_label()),
            fg(theme::DIM),
        ),
    ]));
    if def.upgraded {
        lines.push(Line::styled("Upgraded", bold(theme::GOOD)));
    } else {
        let up = card.id.upgraded_def();
        lines.push(Line::styled("Upgrade:", fg(theme::DIM)));
        for l in wrap_text(&up.description(), width) {
            lines.push(keyworded(&l, fg(theme::TEXT)));
        }
        if up.cost < def.cost {
            lines.push(Line::styled(
                format!("Costs {} instead of {}.", up.cost, def.cost),
                fg(theme::GOOD),
            ));
        }
    }
    for k in def.keywords() {
        lines.push(Line::raw(""));
        lines.push(Line::styled(k.name(), bold(theme::KEYWORD)));
        for l in wrap_text(k.explain(), width) {
            lines.push(keyworded(&l, fg(theme::TEXT)));
        }
    }
    lines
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

/// What a status does at `n` stacks.
pub fn status_text(status: Status, n: i32) -> String {
    status.describe(n)
}

/// What the popup over an enemy says: HP and Block, what kind of thing it is,
/// what it intends to do (in words, no move names) and what each of its
/// statuses means.
pub fn enemy_tooltip_lines(c: &Combat, i: usize, width: usize) -> Vec<Line<'static>> {
    let e = &c.enemies[i];
    let mut lines: Vec<Line<'static>> = Vec::new();
    lines.push(Line::from(vec![
        Span::styled(format!("HP {}/{}", e.hp, e.max_hp), bold(theme::HP)),
        Span::styled(
            if e.block > 0 {
                format!("   Block {}", e.block)
            } else {
                String::new()
            },
            bold(theme::BLOCK),
        ),
    ]));
    for l in wrap_text(e.kind.blurb(), width) {
        lines.push(Line::styled(l, fg(theme::DIM)));
    }
    if e.minion {
        for l in wrap_text(
            "Minion: runs away when the last enemy that isn't a minion falls.",
            width,
        ) {
            lines.push(Line::styled(l, fg(theme::POWER)));
        }
    }
    if e.is_alive() {
        lines.push(Line::raw(""));
        let sentence = if e.statuses.get(Status::Stunned) > 0 {
            "Is stunned: it will skip its turn.".to_string()
        } else {
            intent_sentence(c, i, e.intent)
        };
        for l in wrap_text(&sentence, width) {
            lines.push(intent_colored(&l));
        }
    }
    for (s, n) in e.statuses.iter() {
        lines.push(Line::raw(""));
        lines.push(Line::styled(
            format!("{} {} {n}", icons::status_glyphs(s), s.name()),
            bold(theme::status_color(s)),
        ));
        for l in wrap_text(&status_text(s, n), width) {
            lines.push(keyworded(&l, fg(theme::TEXT)));
        }
    }
    lines
}

/// One line of an intent sentence with its key words colored like the intent
/// icons: damage red, block blue, debuffs purple, buffs green.
fn intent_colored(line: &str) -> Line<'static> {
    let spans: Vec<Span<'static>> = line
        .split_inclusive(' ')
        .map(|chunk| {
            let word = chunk.trim_end_matches(|c: char| !c.is_alphanumeric());
            let style = match word {
                "deal" | "damage" => bold(theme::ATTACK),
                w if !w.is_empty() && w.chars().all(|c| c.is_ascii_digit()) => bold(theme::ATTACK),
                "block" => bold(theme::BLOCK),
                "debuff" | "steal" | "junk" => bold(theme::POWER),
                "buff" | "summon" => bold(theme::GOOD),
                "strong" | "weak" => bold(theme::GOLD),
                "stunned" => bold(theme::status_color(Status::Stunned)),
                _ => fg(theme::TEXT),
            };
            Span::styled(chunk.to_string(), style)
        })
        .collect();
    Line::from(spans)
}

/// Amount at which a buff or debuff counts as strong.
const STRONG: i32 = 3;

fn strength_word(amount: i32) -> &'static str {
    if amount >= STRONG { "strong" } else { "weak" }
}

/// "Intends to deal 8 damage 2 times and apply a weak debuff." Damage is
/// already adjusted for the statuses in play.
fn intent_sentence(c: &Combat, i: usize, mv: EnemyMove) -> String {
    let mut parts: Vec<String> = Vec::new();
    for a in mv.actions() {
        let part = match a {
            MoveAction::Attack { .. } => match c.intent_for(i, mv).attack {
                Some((d, 1)) => format!("deal {d} damage"),
                Some((d, n)) => format!("deal {d} damage {n} times"),
                None => continue,
            },
            MoveAction::Block(_) => "gain block".to_string(),
            MoveAction::Debuff { amount, .. } => {
                format!("apply a {} debuff", strength_word(amount))
            }
            MoveAction::Buff { amount, .. } => {
                format!("gain a {} buff", strength_word(amount))
            }
            MoveAction::BuffAllies { amount, .. } => {
                format!("give its allies a {} buff", strength_word(amount))
            }
            MoveAction::AddCard { .. } => "add junk cards to your deck".to_string(),
            MoveAction::Steal => "steal a card".to_string(),
            MoveAction::Summon(_) => "summon an ally".to_string(),
        };
        parts.push(part);
    }
    match parts.len() {
        0 => "Intends to do nothing.".to_string(),
        1 => format!("Intends to {}.", parts[0]),
        n => format!(
            "Intends to {} and {}.",
            parts[..n - 1].join(", "),
            parts[n - 1]
        ),
    }
}

/// What the popup over you says: your numbers and what each status does.
pub fn player_tooltip_lines(c: &Combat, width: usize) -> Vec<Line<'static>> {
    let p = &c.player;
    let mut lines = vec![Line::from(vec![
        Span::styled(format!("HP {}/{}", p.hp, p.max_hp), bold(theme::HP)),
        Span::styled(
            if p.block > 0 {
                format!("   Block {}", p.block)
            } else {
                String::new()
            },
            bold(theme::BLOCK),
        ),
    ])];
    let mut any = false;
    for (s, n) in p.statuses.iter() {
        any = true;
        lines.push(Line::raw(""));
        lines.push(Line::styled(
            format!("{} {} {n}", icons::status_glyphs(s), s.name()),
            bold(theme::status_color(s)),
        ));
        for l in wrap_text(&status_text(s, n), width) {
            lines.push(keyworded(&l, fg(theme::TEXT)));
        }
    }
    if !any {
        lines.push(Line::styled("No buffs or debuffs.", fg(theme::DIM)));
    }
    lines
}

/// What the popup over a relic says.
pub fn relic_tooltip_lines(relic: RelicId, width: usize) -> Vec<Line<'static>> {
    let mut lines = vec![Line::styled(
        format!("{:?} relic", relic.rarity()),
        fg(theme::DIM),
    )];
    for l in wrap_text(relic.description(), width) {
        lines.push(keyworded(&l, fg(theme::TEXT)));
    }
    lines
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
mod tests {
    use super::*;
    use gloam_core::character::Character;

    #[test]
    fn bars() {
        assert_eq!(bar(10, 10, 4), "████");
        assert_eq!(bar(0, 10, 4), "░░░░");
        assert_eq!(bar(5, 10, 4), "██░░");
        assert_eq!(bar(1, 100, 4), "█░░░", "alive always shows a cell");
        assert_eq!(bar(-3, 10, 4), "░░░░");
        assert_eq!(bar(5, 0, 4), "░░░░");
    }

    #[test]
    fn energy_orbs() {
        assert_eq!(orbs(2, 3), "●●○");
        assert_eq!(orbs(5, 3), "●●●●●", "extra energy adds full dots");
        assert_eq!(orbs(3, 4), "●●●○", "a relic adds an empty dot");
        assert_eq!(orbs(-1, 3), "○○○");
    }

    #[test]
    fn centering_never_overflows() {
        let r = centered(Rect::new(0, 0, 20, 10), 50, 50);
        assert_eq!((r.x, r.y, r.width, r.height), (0, 0, 20, 10));
        let r = centered(Rect::new(10, 5, 100, 40), 20, 10);
        assert_eq!((r.x, r.y), (50, 20));
    }

    #[test]
    fn hit_testing() {
        let r = Rect::new(5, 5, 3, 2);
        assert!(contains(r, 5, 5) && contains(r, 7, 6));
        assert!(!contains(r, 8, 5) && !contains(r, 5, 7) && !contains(r, 4, 5));
    }

    fn all_art() -> Vec<(String, &'static str)> {
        let mut v = Vec::new();
        for id in CardId::ALL {
            for line in card_art(id) {
                v.push((format!("{id:?}"), line));
            }
        }
        for kind in [
            EnemyKind::MireLeech,
            EnemyKind::BogWisp,
            EnemyKind::RotHound,
        ] {
            for line in enemy_art(kind) {
                v.push((format!("{kind:?}"), line));
            }
        }
        for line in player_art(Character::Haunter) {
            v.push(("Haunter".to_string(), line));
        }
        v
    }

    #[test]
    fn art_fits() {
        for id in CardId::ALL {
            for line in card_art(id) {
                assert!(
                    line.chars().count() <= (CARD_W - 2) as usize,
                    "{id:?}: {line}"
                );
            }
        }
        for (who, line) in all_art() {
            assert!(line.chars().count() <= 26, "{who}: {line}");
        }
    }

    #[test]
    fn card_names_fit_the_title() {
        for id in CardId::ALL {
            let name = id.def().name;
            assert!(
                name.chars().count() <= (CARD_W - 2) as usize,
                "{name} is too long for a card title"
            );
        }
    }

    #[test]
    fn card_text_fits_in_the_card() {
        let rows = (CARD_H - 2 - 1 - 5) as usize;
        let width = (CARD_W - 2) as usize;
        for id in CardId::ALL {
            for upgraded in [false, true] {
                let card = CardRef { id, upgraded };
                let text: String = plain_segments(card)
                    .iter()
                    .map(|s| match s {
                        Segment::Text(t) | Segment::Keyword(_, t) => t.clone(),
                        Segment::Number { shown, .. } => shown.to_string(),
                    })
                    .collect();
                let lines = wrap_text(&text, width).len();
                assert!(lines <= rows, "{card:?} needs {lines} rows: {text}");
            }
        }
    }

    #[test]
    fn keywords_in_card_text_are_highlighted() {
        let segs = plain_segments(CardRef::new(CardId::Sting));
        let spans = segment_spans(&segs, fg(theme::TEXT), true);
        let weak = spans.iter().find(|s| s.content == "Weak").expect("Weak");
        assert_eq!(weak.style.fg, Some(theme::KEYWORD));
        let plain = spans.iter().find(|s| s.content.contains("Deal")).unwrap();
        assert_eq!(plain.style.fg, Some(theme::TEXT));
        // Unplayable cards stay uniformly dim.
        let dim = segment_spans(&segs, fg(theme::DIM), false);
        assert!(dim.iter().all(|s| s.style.fg == Some(theme::DIM)));
    }

    fn tip_text(card: CardRef) -> String {
        tooltip_lines(card, (TIP_W - 4) as usize)
            .iter()
            .map(|l| {
                l.spans
                    .iter()
                    .map(|s| s.content.as_ref())
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn tooltips_explain_each_keyword_on_the_card() {
        let t = tip_text(CardRef::new(CardId::Sting));
        assert!(
            t.contains("Weak") && t.contains("25% less attack damage"),
            "{t}"
        );
        let t = tip_text(CardRef::new(CardId::Slink));
        assert!(t.contains("Block") && t.contains("Retain"), "{t}");
        assert!(t.contains("Stays in your hand"), "{t}");
        let t = tip_text(CardRef::new(CardId::Miasma));
        assert!(
            t.contains("Power") && t.contains("rest of the fight"),
            "{t}"
        );
        assert!(t.contains("Poison"), "{t}");
    }

    #[test]
    fn tooltips_say_what_the_upgrade_does_or_that_it_happened() {
        let t = tip_text(CardRef::new(CardId::Sting));
        assert!(
            t.contains("Upgrade:") && t.contains("Deal 4 damage. Apply 2 Weak."),
            "{t}"
        );
        let t = tip_text(CardRef::upgraded(CardId::Sting));
        assert!(t.contains("Upgraded") && !t.contains("Upgrade:"), "{t}");
        let t = tip_text(CardRef::new(CardId::Curdle));
        assert!(t.contains("Costs 1 instead of 2"), "{t}");
    }

    #[test]
    fn every_tooltip_fits_the_screen_and_its_lines_fit_the_box() {
        for id in CardId::ALL {
            for upgraded in [false, true] {
                let card = CardRef { id, upgraded };
                let lines = tooltip_lines(card, (TIP_W - 4) as usize);
                assert!(lines.len() + 2 <= 30, "{card:?}: {} lines", lines.len());
                for l in &lines {
                    let w: usize = l.spans.iter().map(|s| s.content.chars().count()).sum();
                    assert!(w <= (TIP_W - 4) as usize, "{card:?}: {l:?}");
                }
            }
        }
    }

    #[test]
    fn tooltip_placement_stays_inside_the_screen() {
        let bounds = Rect::new(0, 1, 150, 39);
        // Above a hand card near the right edge: shifted left to fit.
        let hand_card = Rect::new(136, 22, CARD_W, CARD_H);
        let r = tooltip_rect(bounds, hand_card, TipSide::Above, 40, 14);
        assert!(r.right() <= 150 && r.bottom() <= hand_card.y, "{r:?}");
        // Beside: right when there is room, left when there isn't.
        let a = Rect::new(20, 5, CARD_W, CARD_H);
        let r = tooltip_rect(bounds, a, TipSide::Beside, 40, 14);
        assert_eq!(r.x, a.right() + 1);
        let a = Rect::new(120, 5, CARD_W, CARD_H);
        let r = tooltip_rect(bounds, a, TipSide::Beside, 40, 14);
        assert!(r.right() < a.x, "{r:?}");
        // Too tall: pulled back on screen.
        let r = tooltip_rect(
            bounds,
            Rect::new(20, 30, CARD_W, CARD_H),
            TipSide::Beside,
            40,
            25,
        );
        assert!(r.bottom() <= bounds.bottom(), "{r:?}");
        // Above a card at the very top is pushed down, not off screen.
        let r = tooltip_rect(
            bounds,
            Rect::new(20, 2, CARD_W, CARD_H),
            TipSide::Above,
            40,
            14,
        );
        assert!(r.y >= bounds.y);
    }

    #[test]
    fn wrapping_never_exceeds_the_width() {
        for line in wrap_text("one two three four five six seven eight nine ten", 12) {
            assert!(line.chars().count() <= 12, "{line}");
        }
        assert!(wrap_text("", 10).is_empty());
        assert_eq!(
            wrap_text("supercalifragilistic", 5),
            vec!["supercalifragilistic"]
        );
    }

    fn badge(cost: Option<i32>) -> (String, ratatui::style::Color) {
        use ratatui::Terminal;
        use ratatui::backend::TestBackend;
        let mut t = Terminal::new(TestBackend::new(CARD_W, CARD_H)).unwrap();
        let card = CardRef::new(CardId::Cut);
        t.draw(|f| {
            draw_card_with_cost(
                f,
                Rect::new(0, 0, CARD_W, CARD_H),
                card,
                CardLook {
                    selected: false,
                    playable: true,
                },
                &plain_segments(card),
                cost,
            )
        })
        .unwrap();
        let buf = t.backend().buffer().clone();
        let row: String = (0..CARD_W).map(|x| buf[(x, 0)].symbol()).collect();
        let at = (0..CARD_W).find(|&x| buf[(x, 0)].symbol() == "▐").unwrap();
        (row, buf[(at + 1, 0)].bg)
    }

    #[test]
    fn the_badge_uses_the_cost_label() {
        let mut x = CardId::Cut.def();
        x.x_cost = true;
        assert_eq!(badge_text(&x, None), "X");
        assert_eq!(badge_text(&x, Some(0)), "X", "cuts don't touch X");
        assert_eq!(badge_text(&CardId::Burn.def(), None), "-");
        assert_eq!(badge_text(&CardId::Cut.def(), None), "1");
        assert_eq!(badge_text(&CardId::Cut.def(), Some(0)), "0");
    }

    #[test]
    fn a_cut_cost_shows_on_a_green_badge() {
        let (row, bg) = badge(Some(0));
        assert!(row.contains("▐ 0 ▌"), "{row}");
        assert_eq!(bg, theme::GOOD);
    }

    #[test]
    fn an_uncut_cost_keeps_the_energy_badge() {
        let (row, bg) = badge(None);
        assert!(row.contains("▐ 1 ▌"), "{row}");
        assert_eq!(bg, theme::ENERGY);
        let (_, same) = badge(Some(1));
        assert_eq!(same, theme::ENERGY, "not cheaper than printed");
    }

    #[test]
    fn upgraded_cards_look_upgraded() {
        use ratatui::Terminal;
        use ratatui::backend::TestBackend;
        let mut t = Terminal::new(TestBackend::new(CARD_W, CARD_H)).unwrap();
        let card = CardRef::upgraded(CardId::Cut);
        t.draw(|f| {
            draw_card(
                f,
                Rect::new(0, 0, CARD_W, CARD_H),
                card,
                CardLook {
                    selected: false,
                    playable: true,
                },
                &plain_segments(card),
            )
        })
        .unwrap();
        let buf = t.backend().buffer().clone();
        let row = |y: u16| -> String { (0..CARD_W).map(|x| buf[(x, y)].symbol()).collect() };
        // The cost is a block on the top border, with a + beside the corner.
        assert!(
            row(0).contains("▐ 1 ▌") && row(0).contains('+'),
            "{}",
            row(0)
        );
        // The name is under the art.
        assert!(row(6).contains("Cut+"), "{}", row(6));
        // A line between the name and the rules.
        assert!(row(7).contains("──────"), "{}", row(7));
        assert!(row(8).contains("Deal 8"), "{}", row(8));
        // It is green, and not underlined (the line below it does that job).
        let name_cell = (0..CARD_W).find(|&x| buf[(x, 6)].symbol() == "C").unwrap();
        assert_eq!(buf[(name_cell, 6)].fg, theme::GOOD);
        assert!(
            !buf[(name_cell, 6)]
                .modifier
                .contains(ratatui::style::Modifier::UNDERLINED)
        );
        // Centered: as much room on each side, give or take one.
        let first = (0..CARD_W)
            .find(|&x| buf[(x, 6)].symbol() != " " && x > 0)
            .unwrap();
        let last = (0..CARD_W - 1)
            .rev()
            .find(|&x| buf[(x, 6)].symbol() != " ")
            .unwrap();
        let (left, right) = (first as i32 - 1, CARD_W as i32 - 2 - last as i32);
        assert!((left - right).abs() <= 1, "{left} {right}: {}", row(6));
    }

    #[test]
    fn every_card_text_fits_under_the_name() {
        // Inside a card: 12 wide, and 6 lines under the name and its rule.
        for id in CardId::ALL {
            for card in [CardRef::new(id), CardRef::upgraded(id)] {
                let text = card.def().description();
                let lines = wrap_text(&text, (CARD_W - 2) as usize).len();
                assert!(lines <= 6, "{id:?} needs {lines} lines: {text}");
            }
        }
    }

    #[test]
    fn art_uses_box_drawing_not_ascii_lines() {
        for (who, line) in all_art() {
            for c in line.chars() {
                assert!(
                    !matches!(
                        c,
                        '/' | '\\' | '|' | '_' | '-' | '+' | '=' | '<' | '>' | '(' | ')'
                    ),
                    "{who}: ASCII {c:?} in {line:?}"
                );
            }
        }
    }

    #[test]
    fn eyes_get_their_own_color() {
        for who in Character::ALL {
            let lines = player_lines(who, Tone::Normal);
            let eyes: Vec<&Span> = lines
                .iter()
                .flat_map(|l| l.spans.iter())
                .filter(|s| s.content.contains(EYE))
                .collect();
            assert!(!eyes.is_empty(), "{who:?}");
            for e in eyes {
                assert_eq!(e.style.fg, Some(player_part_color(who, 'E')), "{who:?}");
                assert!(e.style.add_modifier.contains(Modifier::BOLD));
            }
        }
    }

    #[test]
    fn modified_numbers_are_colored() {
        let base = fg(theme::TEXT);
        let segs = vec![
            Segment::Text("Deal ".into()),
            Segment::Number { shown: 9, base: 6 },
            Segment::Text(" / ".into()),
            Segment::Number { shown: 4, base: 6 },
            Segment::Text(" / ".into()),
            Segment::Number { shown: 6, base: 6 },
        ];
        let spans = segment_spans(&segs, base, true);
        assert_eq!(spans[1].style.fg, Some(theme::GOOD));
        assert_eq!(spans[3].style.fg, Some(theme::BAD));
        assert_eq!(spans[5].style.fg, Some(theme::TEXT));
        // Unplayable cards stay uniformly dim.
        let dim = segment_spans(&segs, fg(theme::DIM), false);
        assert!(dim.iter().all(|s| s.style.fg == Some(theme::DIM)));
    }
}
