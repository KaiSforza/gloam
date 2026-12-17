//! The deck / piles viewer (`d`).

use crate::app::App;
use crate::combat_ui::CombatUi;
use crate::theme::{self, bold, fg};
use crate::widgets::centered;
use gloam_core::card::CardId;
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

pub fn draw(f: &mut Frame, area: Rect, app: &App) {
    let rect = centered(area, 130, 34.min(area.height));
    f.render_widget(Clear, rect);
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(bold(theme::ACCENT))
        .title(Line::styled(" Deck  (Esc to close) ", bold(theme::TEXT)));
    let inner = block.inner(rect);
    f.render_widget(block, rect);

    match app.combat.as_ref() {
        Some(ui) => {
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
        None => {
            let cards: Vec<gloam_core::card::Card> = app
                .run
                .deck
                .iter()
                .enumerate()
                .map(|(i, &id)| gloam_core::card::Card { uid: i as u32, id })
                .collect();
            f.render_widget(
                Paragraph::new(pile_lines("Your deck", &CombatUi::pile_counts(&cards))),
                inner,
            );
        }
    }
}
