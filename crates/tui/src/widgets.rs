//! Reusable drawing pieces: bars, cards, placeholder art.

use crate::theme::{self, bold, fg};
use gloam_core::card::{CardId, CardKind};
use gloam_core::enemy::EnemyKind;
use gloam_core::status::Statuses;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, Paragraph, Wrap};
use ratatui::Frame;

pub const CARD_W: u16 = 14;
pub const CARD_H: u16 = 14;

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

pub fn card_art(id: CardId) -> [&'static str; 5] {
    match id {
        CardId::Cut => ["    /", "   /", "  /", " /", "/"],
        CardId::Shroud => [" .----. ", "/      \\", "|      |", "|      |", "'------'"],
        CardId::Fade => [" .  .  . ", "  .   .", " .  .  .", "  .   .", " .  .  ."],
        CardId::Sting => ["   *", "  /|\\", "   |", "   |", "   v"],
        CardId::VenomKiss => ["  .-\"-.", " ( ~~~ )", "  \\_o_/", "   | |", "   '-'"],
        CardId::Flurry => ["/ / /", " / / /", "  / / /", "   / / /", "    / / /"],
        CardId::Gale => [" ~~~~~~>", "  ~~~~~>", " ~~~~~~>", "  ~~~~~>", " ~~~~~~>"],
        CardId::Siphon => [" \\  |  /", "  \\ | /", "   \\|/", "    V", "   (_)"],
    }
}

pub fn enemy_art(kind: EnemyKind) -> [&'static str; 6] {
    match kind {
        EnemyKind::MireLeech => [
            "   ________",
            "  / o    o \\~~",
            " |    __    |",
            "  \\__/  \\__/",
            "   ~~~~~~~~",
            "",
        ],
        EnemyKind::BogWisp => ["     .", "    /|\\", "   ( o )", "    \\|/", "    ~ ~", ""],
        EnemyKind::RotHound => [
            "   /\\_/\\",
            "  ( x x )___",
            "   \\ v /    \\",
            "   /|   |\\  |",
            "  / |___| \\_/",
            "  ^^     ^^",
        ],
    }
}

pub const PLAYER_ART: [&str; 6] = [
    "    .-\"\"\"-.",
    "   /  o o  \\",
    "  |    ^    |",
    "  |  \\___/  |",
    "   \\  ___  /",
    "    ~~~~~~~",
];

pub fn art_lines(art: &[&str], color: ratatui::style::Color) -> Vec<Line<'static>> {
    art.iter()
        .map(|l| Line::styled((*l).to_string(), fg(color)))
        .collect()
}

// ---- cards --------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
pub struct CardLook {
    pub selected: bool,
    pub playable: bool,
}

pub fn draw_card(f: &mut Frame, area: Rect, id: CardId, look: CardLook) {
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
    let title = Line::styled(format!(" {} ", def.name), name_style);
    let kind = match def.kind {
        CardKind::Attack => "Attack",
        CardKind::Skill => "Skill",
        CardKind::Power => "Power",
    };
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(border)
        .title(title)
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
        Paragraph::new(art_lines(&card_art(id), art_color)).alignment(Alignment::Center),
        art_area,
    );
    let text_style: Style = if look.playable {
        fg(theme::TEXT)
    } else {
        fg(theme::DIM)
    };
    f.render_widget(
        Paragraph::new(def.description())
            .style(text_style)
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

    #[test]
    fn every_card_and_enemy_has_art_that_fits() {
        for id in CardId::ALL {
            for line in card_art(id) {
                assert!(
                    line.chars().count() <= (CARD_W - 2) as usize,
                    "{id:?}: {line}"
                );
            }
        }
        for kind in [
            EnemyKind::MireLeech,
            EnemyKind::BogWisp,
            EnemyKind::RotHound,
        ] {
            for line in enemy_art(kind) {
                assert!(line.chars().count() <= 26, "{kind:?}: {line}");
            }
        }
        for line in PLAYER_ART {
            assert!(line.chars().count() <= 26);
        }
    }
}
