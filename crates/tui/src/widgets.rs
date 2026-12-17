//! Reusable drawing pieces: bars, cards, placeholder art.

use crate::theme::{self, bold, fg};
use gloam_core::card::{CardId, CardKind, Segment};
use gloam_core::enemy::EnemyKind;
use gloam_core::status::Statuses;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, Paragraph, Wrap};
use ratatui::Frame;

pub const CARD_W: u16 = 14;
pub const CARD_H: u16 = 15;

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

pub fn orbs(cur: i32, max: i32) -> String {
    let max = max.max(0) as usize;
    let cur = (cur.max(0) as usize).min(max);
    format!("{}{}", "●".repeat(cur), "○".repeat(max - cur))
}

pub fn status_spans(statuses: &Statuses) -> Vec<Span<'static>> {
    let mut out = Vec::new();
    for (s, n) in statuses.iter() {
        if !out.is_empty() {
            out.push(Span::raw("  "));
        }
        out.push(Span::styled(
            format!("{} {n}", s.name()),
            fg(theme::status_color(s)),
        ));
    }
    out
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

pub fn card_art(id: CardId) -> [&'static str; 5] {
    match id {
        CardId::Cut => ["      ╱╱", "     ╱╱", "  ╲ ╱╱", "  ━╋╱", "   ┃"],
        CardId::Shroud => [
            "  ╭───╮  ",
            " ╱ ╲ ╱ ╲ ",
            "│   ╳   │",
            "│  ╱ ╲  │",
            "╰───────╯",
        ],
        CardId::Fade => [
            "░░▒▒▓▓▒▒░░",
            " ░░▒▒▓▒▒░░",
            "  ░░▒▓▒░░",
            "   ░░▒▒░░",
            "    ░░░░",
        ],
        CardId::Sting => ["     ▲", "    ╱│╲", "     │", "     │", "     ╵"],
        CardId::VenomKiss => ["    ╭╮", "   ╭╯╰╮", "  ╭╯ ◦╰╮", "  ╰╮  ╭╯", "   ╰──╯"],
        CardId::Flurry => ["╱ ╱ ╱ ╱", " ╱ ╱ ╱ ╱", "╱ ╱ ╱ ╱", " ╱ ╱ ╱ ╱", "╱ ╱ ╱ ╱"],
        CardId::Gale => [
            "  ───────╮",
            " ─────────╯",
            "  ───────╮",
            " ─────────╯",
            "  ─────╮",
        ],
        CardId::Siphon => ["╲  │  ╱", " ╲ │ ╱", "  ╲│╱", "   ▼", "  ╰─╯"],
        CardId::CreepingRot => ["  ╭╮ ╭╮", " ╭╯╰╮│╰╮", " │ ◦ ╰╯ │", " ╰╮ ◦ ╭╯", "  ╰───╯"],
        CardId::FesteringCut => ["     ╱╱", "  ◦ ╱╱ ◦", "  ━━╋╱", "  ◦ ╵ ◦", "   ◦"],
        CardId::Curdle => ["  ╭─╮ ╭─╮", "  │◦│ │◦│", "  ╰┬╯ ╰┬╯", "   ╰─╥─╯", "     ╨"],
        CardId::Wither => ["    ╷ ╷", "  ╷ │ │ ╷", "  │ │ │ │", "  ╰╮│ │╭╯", "   ╰╧═╧╯"],
        CardId::PlagueCloud => [
            "  ╭──╮ ╭─╮",
            " ╭╯◦ ╰─╯ ╰╮",
            " │ ◦  ◦  ◦ │",
            " ╰╮ ◦  ◦ ╭╯",
            "  ╰──────╯",
        ],
        CardId::Miasma => ["  ░░▒▒░░", " ░▒▓▓▓▒░░", "░░▒▓▓▓▓▒░", " ░▒▒▓▒▒░", "  ░░▒░░"],
        CardId::Fangs => ["╲╲╲╲╲╲╲╲", " ╲╲╲╲╲╲╲", "  ╲╲╲╲╲╲", "   ╲╲╲╲╲", "    ▼  ▼"],
        CardId::Skitter => ["", " ╱╲  ╱╲", "╱╱╲╲╱╱╲╲", "╵╵ ╵╵ ╵╵", ""],
        CardId::NeedleStorm => [
            "▲ ▲ ▲ ▲ ▲",
            "│ │ │ │ │",
            "╵ ╵ ╵ ╵ ╵",
            "  ▲ ▲ ▲ ▲",
            "  │ │ │ │",
        ],
        CardId::SliverStorm => ["  ╱ ╱ ╱ ╱", " ◢ ◢ ◢ ◢", "  ╱ ╱ ╱ ╱", " ◢ ◢ ◢ ◢", "  ╱ ╱ ╱"],
        CardId::Sliver => ["", "     ╱╱", "    ◢╱", "   ╱╱", ""],
        CardId::ShuffleStep => ["┌──┐", "│  │ ┌──┐", "└┬─┘ │  │", " └──▶└──┘", ""],
        CardId::LostLullaby => [
            "   ╭───╮",
            "  ╱ ♪   ╲",
            " │    ♪  │",
            "  ╲ ♪   ╱",
            "   ╰───╯",
        ],
        CardId::DeepSleep => ["  ╭────╮", "  ╰──╮ ╰╮", "     ╰──╯", "   z  Z", "    z   Z"],
        CardId::RecklessDash => ["  ╱╱ ╱╱ ╱╱▶", " ╱╱ ╱╱ ╱╱▶", "  ╱╱ ╱╱ ╱╱▶", " ╱╱ ╱╱ ╱╱▶", ""],
        CardId::Grudge => ["  ╲╲  ╱╱", "   ╲╲╱╱", "    ╳╳", "   ╱╱╲╲", "  ╱╱  ╲╲"],
        CardId::DuskCloak => [
            "  ╭──────╮",
            " ╱▓▓▓▓▓▓▓▓╲",
            "│▓▓▓▓▓▓▓▓▓▓│",
            "│▓▓▓▓▓▓▓▓▓▓│",
            "╰╲╱╲╱╲╱╲╱╲╱╯",
        ],
        CardId::Slink => [
            "    ╭─╮",
            "   ╭╯ ╰╮",
            "  ╭╯   ╰─╮",
            " ╭╯  ◉   ╰╮",
            "╰╯╲╱╲╱╲╱╲╱╯",
        ],
        CardId::Slipstream => [
            "  ──────╮",
            " ─────╮ │",
            "  ─────╯",
            " ───────╮",
            "  ──────╯",
        ],
        CardId::SwiftShadow => ["▓▒░", "▓▓▒▒░░  ◢▶", "▓▓▓▒▒▒░░░▶", "▓▓▒▒░░  ◥▶", "▓▒░"],
        CardId::HauntingGaze => [
            "  ╭──────╮",
            " ╱  ╭──╮  ╲",
            "│   │◉◉│   │",
            " ╲  ╰──╯  ╱",
            "  ╰──────╯",
        ],
        CardId::ColdRush => ["    ╱╲", "   ╱╱╲╲", "  ╱ ╱╲ ╲", "    ╱╲", "   ╱  ╲"],
        CardId::Ambush => ["    ▄▄▄", "   ▄███▄", "  ▀▀▀█▀▀▀", "     █", "    ▀▀▀"],
        CardId::FleetingCut => ["     ╱╱", "    ╱╱ ░", "  ━╋╱ ░░", "   ╵ ░░░", "    ░░░░"],
    }
}

pub fn enemy_art(kind: EnemyKind) -> [&'static str; 6] {
    match kind {
        EnemyKind::MireLeech => [
            "     ╭──────────╮",
            "    ╱ ◉      ◉ ╲╌╌",
            "   │    ╰────╯   │",
            "    ╲╱╲╱╲╱╲╱╲╱╲╱",
            "     ╰╯╰╯╰╯╰╯",
            "",
        ],
        EnemyKind::BogWisp => [
            "     ╭╮",
            "    ╱││╲",
            "   │ ◉◉ │",
            "    ╲╰╯╱",
            "    ╱╱╲╲",
            "   ╰╯  ╰╯",
        ],
        EnemyKind::RotHound => [
            "    ╱╲    ╱╲",
            "   ╱  ╲──╱  ╲",
            "  │ ◉    ◉    ╰──╮",
            "  │     ▼        │",
            "  ╰╮╭╮╭╮╭╮╭╮╭──╯",
            "   ╰╯╰╯╰╯╰╯╰╯",
        ],
    }
}

/// The Haunter: a hooded wraith with a tattered hem.
pub const PLAYER_ART: [&str; 6] = [
    "   ╭──────────╮",
    "  ╱ ▄▄▄▄▄▄▄▄▄▄ ╲",
    "  │ █◉      ◉█ │",
    "  │ █  ╲╱╲╱  █ │",
    "  │ ▀▄▄▄▄▄▄▄▄▀ │",
    "  ╰╲╱╲╱╲╱╲╱╲╱╲╱╯",
];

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
/// higher than the printed one, red when lower. With `colorize` off (an
/// unplayable card) everything uses `base`.
pub fn segment_spans(segs: &[Segment], base: Style, colorize: bool) -> Vec<Span<'static>> {
    segs.iter()
        .map(|s| match s {
            Segment::Text(t) => Span::styled(t.clone(), base),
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
pub fn plain_segments(id: CardId) -> Vec<Segment> {
    id.def().segments(&Statuses::default(), None)
}

/// The name as a border title: padded with spaces when it fits, tight when
/// it only just does.
fn card_title(name: &str) -> String {
    if name.chars().count() + 2 <= (CARD_W - 2) as usize {
        format!(" {name} ")
    } else {
        name.to_string()
    }
}

pub fn draw_card(f: &mut Frame, area: Rect, id: CardId, look: CardLook, desc: &[Segment]) {
    let def = id.def();
    let color = theme::kind_color(def.kind);
    let border = if look.selected {
        bold(theme::SELECT)
    } else if look.playable {
        fg(color)
    } else {
        fg(theme::DIM)
    };
    let name_style = if look.playable {
        bold(theme::TEXT)
    } else {
        fg(theme::DIM)
    };
    let cost_style = if look.playable {
        bold(theme::ENERGY)
    } else {
        fg(theme::DIM)
    };
    // The name fills the border title, so the cost lives inside the card.
    let title = Line::styled(card_title(def.name), name_style);
    let kind = match def.kind {
        CardKind::Attack => "Attack",
        CardKind::Skill => "Skill",
        CardKind::Power => "Power",
    };
    let mut bottom_left = Vec::new();
    if let Some(gem) = theme::rarity_color(id.rarity()) {
        bottom_left.push(Span::styled(" ◆ ", fg(gem)));
    }
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(border)
        .title(title)
        .title_bottom(Line::from(bottom_left))
        .title_bottom(Line::styled(format!(" {kind} "), fg(color)).right_aligned());
    let inner = block.inner(area);
    f.render_widget(Clear, area);
    f.render_widget(block, area);

    let [cost_area, art_area, text_area] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(5),
        Constraint::Min(0),
    ])
    .areas(inner);
    f.render_widget(
        Paragraph::new(Line::styled(format!("Cost {}", def.cost), cost_style)),
        cost_area,
    );
    let art_color = if look.playable { color } else { theme::DIM };
    f.render_widget(
        Paragraph::new(art_lines(&card_art(id), art_color, art_color)).alignment(Alignment::Center),
        art_area,
    );
    let text_style: Style = if look.playable {
        fg(theme::TEXT)
    } else {
        fg(theme::DIM)
    };
    f.render_widget(
        Paragraph::new(Line::from(segment_spans(desc, text_style, look.playable)))
            .wrap(Wrap { trim: true }),
        text_area,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert_eq!(orbs(5, 3), "●●●");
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
        for line in PLAYER_ART {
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
            let text: String = plain_segments(id)
                .iter()
                .map(|s| match s {
                    Segment::Text(t) => t.clone(),
                    Segment::Number { shown, .. } => shown.to_string(),
                })
                .collect();
            let mut lines = 1;
            let mut len = 0;
            for word in text.split_whitespace() {
                let w = word.chars().count();
                if len == 0 {
                    len = w;
                } else if len + 1 + w <= width {
                    len += 1 + w;
                } else {
                    lines += 1;
                    len = w;
                }
            }
            assert!(lines <= rows, "{id:?} needs {lines} rows: {text}");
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
        let lines = art_lines(&PLAYER_ART, theme::TEXT, theme::GOOD);
        let eyes: Vec<&Span> = lines
            .iter()
            .flat_map(|l| l.spans.iter())
            .filter(|s| s.content.contains(EYE))
            .collect();
        assert_eq!(eyes.len(), 2);
        for e in eyes {
            assert_eq!(e.style.fg, Some(theme::GOOD));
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
