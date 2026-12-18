//! The deck viewer (`d`) and the combat piles viewer (`p`).

use crate::app::{App, Overlay};
use crate::combat_ui::CombatUi;
use crate::theme::{self, bold, fg};
use crate::widgets::{centered, segment_spans};
use gloam_core::card::CardRef;
use gloam_core::status::Statuses;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, Paragraph};

fn pile_lines(title: &str, counts: &[(CardRef, usize)]) -> Vec<Line<'static>> {
    let total: usize = counts.iter().map(|(_, n)| n).sum();
    let mut lines = vec![
        Line::styled(format!("{title} ({total})"), bold(theme::TEXT)),
        Line::raw(""),
    ];
    if counts.is_empty() {
        lines.push(Line::styled("empty", fg(theme::DIM)));
    }
    for (card, n) in counts {
        let def = card.def();
        let name_color = if def.upgraded {
            theme::GOOD
        } else {
            theme::kind_color(def.kind)
        };
        let mut spans = vec![
            Span::styled(format!("{n} x "), fg(theme::DIM)),
            Span::styled(def.display_name(), bold(name_color)),
            Span::raw("  "),
        ];
        spans.extend(segment_spans(
            &def.segments(&Statuses::default(), None),
            fg(theme::DIM),
            true,
        ));
        lines.push(Line::from(spans));
    }
    lines
}

/// The cards as they should be listed: as they are, or all shown upgraded.
fn shown(cards: impl IntoIterator<Item = CardRef>, all_upgraded: bool) -> Vec<(CardRef, usize)> {
    CombatUi::count_refs(cards.into_iter().map(|c| CardRef {
        upgraded: c.upgraded || all_upgraded,
        ..c
    }))
}

pub fn draw(f: &mut Frame, area: Rect, app: &App, which: Overlay) {
    let rect = centered(area, 130, 34.min(area.height));
    f.render_widget(Clear, rect);
    let preview = app.show_upgrades;
    let title = match which {
        Overlay::Deck => " Deck  (u upgrades, Esc to close) ",
        Overlay::Piles => " Draw, discard and exhaust piles  (u upgrades, Esc to close) ",
    };
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(bold(theme::ACCENT))
        .title(Line::styled(title, bold(theme::TEXT)));
    let inner = block.inner(rect);
    f.render_widget(block, rect);
    if preview {
        f.render_widget(
            Paragraph::new(Line::styled(
                " Showing every card upgraded ",
                bold(theme::GOOD),
            ))
            .right_aligned(),
            Rect::new(
                rect.x + 1,
                rect.bottom().saturating_sub(1),
                rect.width - 2,
                1,
            ),
        );
    }

    match which {
        Overlay::Piles => {
            let Some(ui) = app.combat.as_ref() else {
                return;
            };
            let c = &ui.combat;
            let refs = |cards: &[gloam_core::card::Card]| -> Vec<(CardRef, usize)> {
                shown(cards.iter().map(|c| c.card_ref()), preview)
            };
            // Draw pile order is hidden: show contents only.
            let cols = Layout::horizontal([Constraint::Ratio(1, 3); 3]).split(inner);
            f.render_widget(
                Paragraph::new(pile_lines("Draw pile", &refs(&c.draw))),
                cols[0],
            );
            f.render_widget(
                Paragraph::new(pile_lines("Discard pile", &refs(&c.discard))),
                cols[1],
            );
            f.render_widget(
                Paragraph::new(pile_lines("Exhausted", &refs(&c.exhaust))),
                cols[2],
            );
        }
        Overlay::Deck => {
            f.render_widget(
                Paragraph::new(pile_lines(
                    "Your deck",
                    &shown(app.run.deck.iter().copied(), preview),
                )),
                inner,
            );
        }
    }
}
