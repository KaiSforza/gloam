//! Quick Play's card pool: the 20 cards as a grid of compact cards (full-size ones would
//! not fit in the smallest terminal), the chosen ones with a thick highlighted border,
//! a banner with the count and a Confirm button.

use crate::app::{App, Hit, HitRegion, POOL_COLS};
use crate::theme::{self, bold, fg};
use crate::view::grid::button;
use crate::widgets::{centered, plain_segments, segment_spans};
use gloam_core::card::CardRef;
use gloam_core::quick::POOL_PICKS;
use gloam_middle::cards::kind_label;
use gloam_middle::text::badge_text;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, Paragraph, Wrap};

const TILE_W: u16 = 28;
const TILE_H: u16 = 8;
const STEP: u16 = TILE_W + 1;
const OUTER_W: u16 = 148;
const OUTER_H: u16 = 38;
const BUTTON_W: u16 = 24;

pub fn draw(f: &mut Frame, area: Rect, app: &mut App) {
    let rect = centered(area, OUTER_W, OUTER_H.min(area.height));
    f.render_widget(Clear, rect);
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(fg(theme::ACCENT))
        .title(Line::styled(" Choose your cards ", bold(theme::TEXT)));
    let inner = block.inner(rect);
    f.render_widget(block, rect);

    let pool = app.session.run.quick_pool.clone();
    let selected = app.session.quick_selected.clone();
    let cursor = app.cursor.min(pool.len());
    let entries = app.session.entries();

    // The banner, with Confirm at its right.
    f.render_widget(
        Paragraph::new(vec![
            Line::styled(
                format!("Take up to {POOL_PICKS} ({} selected)", selected.len()),
                bold(theme::SELECT),
            ),
            Line::styled(
                "Click a card to take it, and again to put it back. Arrows move, Enter toggles.",
                fg(theme::DIM),
            ),
        ]),
        Rect::new(
            inner.x + 2,
            inner.y + 1,
            inner.width.saturating_sub(BUTTON_W + 6),
            2,
        ),
    );
    let confirm = Rect::new(
        inner.right().saturating_sub(BUTTON_W + 2),
        inner.y,
        BUTTON_W,
        3,
    );
    button(
        f,
        confirm,
        &format!("Confirm ({}/{POOL_PICKS})", selected.len()),
        cursor == pool.len(),
    );
    app.hits.push(HitRegion {
        rect: confirm,
        hit: Hit::PoolConfirm,
    });

    // The cards.
    let top = inner.y + 3;
    let left = inner.x + inner.width.saturating_sub(POOL_COLS as u16 * STEP - 1) / 2;
    for (i, id) in pool.iter().enumerate() {
        let (col, row) = (i % POOL_COLS, i / POOL_COLS);
        let tile = Rect::new(
            left + col as u16 * STEP,
            top + row as u16 * TILE_H,
            TILE_W,
            TILE_H,
        );
        if tile.bottom() > inner.bottom() {
            break;
        }
        let on = selected.contains(&i);
        // A card is open to take unless the pool is full: the session's entry says so.
        let open = entries.get(i).is_some_and(|e| e.enabled);
        draw_tile(f, tile, CardRef::from(*id), on, i == cursor, open);
        app.hits.push(HitRegion {
            rect: tile,
            hit: Hit::PoolCard(i),
        });
    }

    // The card under the cursor, in full (the tiles cut long rules text short).
    if let Some(id) = pool.get(cursor) {
        let def = CardRef::from(*id).def();
        let text = format!("{}: {}", def.display_name(), def.description());
        f.render_widget(
            Paragraph::new(Line::styled(text, fg(theme::TEXT))),
            Rect::new(
                inner.x + 2,
                inner.bottom().saturating_sub(1),
                inner.width.saturating_sub(4),
                1,
            ),
        );
    }
}

/// One compact card: name, rules text, cost badge on the top border, kind and rarity on the
/// bottom one.
fn draw_tile(f: &mut Frame, rect: Rect, card: CardRef, on: bool, cursor: bool, open: bool) {
    let def = card.def();
    let border = if on {
        bold(theme::SELECT)
    } else if cursor {
        bold(theme::ACCENT)
    } else if open {
        fg(theme::card_border(card.id))
    } else {
        fg(theme::DIM)
    };
    let mut bottom_left = Vec::new();
    if on {
        bottom_left.push(Span::styled(" ✔ taken ", bold(theme::GOOD)));
    }
    if let Some(gem) = theme::rarity_color(card.id.rarity()) {
        bottom_left.push(Span::styled(" ◆ ", fg(gem)));
    }
    let block = Block::bordered()
        .border_type(if on {
            BorderType::Thick
        } else {
            BorderType::Rounded
        })
        .border_style(border)
        .title_bottom(Line::from(bottom_left))
        .title_bottom(
            Line::styled(
                format!(" {} ", kind_label(def.kind)),
                fg(theme::kind_color(def.kind)),
            )
            .right_aligned(),
        );
    let inner = block.inner(rect);
    f.render_widget(Clear, rect);
    f.render_widget(block, rect);

    // The cost, as on a full card, over the top border.
    let face = if open {
        Style::new()
            .fg(Color::Black)
            .bg(theme::ENERGY)
            .add_modifier(Modifier::BOLD)
    } else {
        fg(theme::DIM)
    };
    let badge = format!(" {} ", badge_text(&def, None));
    let w = badge.chars().count() as u16;
    f.render_widget(
        Paragraph::new(Line::styled(badge, face)),
        Rect::new(rect.right().saturating_sub(w + 2), rect.y, w, 1),
    );

    let name_style = if !open {
        fg(theme::DIM)
    } else if on {
        bold(theme::SELECT)
    } else {
        bold(theme::TEXT)
    };
    f.render_widget(
        Paragraph::new(Line::styled(def.display_name(), name_style)).centered(),
        Rect::new(inner.x, inner.y, inner.width, 1),
    );
    let text_style = if open {
        fg(theme::TEXT)
    } else {
        fg(theme::DIM)
    };
    f.render_widget(
        Paragraph::new(Line::from(segment_spans(
            &plain_segments(card),
            text_style,
            open,
        )))
        .centered()
        .wrap(Wrap { trim: true }),
        Rect::new(
            inner.x + 1,
            inner.y + 1,
            inner.width.saturating_sub(2),
            inner.height.saturating_sub(1),
        ),
    );
}
