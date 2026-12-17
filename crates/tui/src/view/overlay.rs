//! The deck viewer (`d`) and the combat piles viewer (`p`).

use crate::app::{App, Overlay};
use crate::combat_ui::CombatUi;
use crate::theme::{self, bold, fg};
use crate::widgets::centered;
use gloam_core::card::{Card, CardId};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, Paragraph};
use ratatui::Frame;

fn pile_lines(title: &str, counts: &[(CardId, usize)]) -> Vec<Line<'static>> {
    let total: usize = counts.iter().map(|(_, n)| n).sum();
    let mut lines = vec![
        Line::styled(format!("{title} ({total})"), bold(theme::TEXT)),
        Line::raw(""),
    ];
    if counts.is_empty() {
        lines.push(Line::styled("empty", fg(theme::DIM)));
    }
    for (id, n) in counts {
        let def = id.def();
        lines.push(Line::from(vec![
            Span::styled(format!("{n} x "), fg(theme::DIM)),
            Span::styled(def.name.to_string(), bold(theme::kind_color(def.kind))),
            Span::styled(format!("  {}", def.description()), fg(theme::DIM)),
        ]));
    }
    lines
}

pub fn draw(f: &mut Frame, area: Rect, app: &App, which: Overlay) {
    let rect = centered(area, 130, 34.min(area.height));
    f.render_widget(Clear, rect);
    let title = match which {
        Overlay::Deck => " Deck  (Esc to close) ",
        Overlay::Piles => " Draw, discard and exhaust piles  (Esc to close) ",
    };
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(bold(theme::ACCENT))
        .title(Line::styled(title, bold(theme::TEXT)));
    let inner = block.inner(rect);
    f.render_widget(block, rect);

    match which {
        Overlay::Piles => {
            let Some(ui) = app.combat.as_ref() else {
                return;
            };
            let c = &ui.combat;
            // Draw pile order is hidden: show contents only.
            let cols = Layout::horizontal([Constraint::Ratio(1, 3); 3]).split(inner);
            f.render_widget(
                Paragraph::new(pile_lines("Draw pile", &CombatUi::pile_counts(&c.draw))),
                cols[0],
            );
            f.render_widget(
                Paragraph::new(pile_lines(
                    "Discard pile",
                    &CombatUi::pile_counts(&c.discard),
                )),
                cols[1],
            );
            f.render_widget(
                Paragraph::new(pile_lines("Exhausted", &CombatUi::pile_counts(&c.exhaust))),
                cols[2],
            );
        }
        Overlay::Deck => {
            let cards: Vec<Card> = app
                .run
                .deck
                .iter()
                .enumerate()
                .map(|(i, &id)| Card { uid: i as u32, id })
                .collect();
            f.render_widget(
                Paragraph::new(pile_lines("Your deck", &CombatUi::pile_counts(&cards))),
                inner,
            );
        }
    }
}
