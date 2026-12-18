//! A grid of cards like the library's, for the card pickers and the deck and
//! piles viewers. The highlighted card is explained in a panel beside it.

use crate::app::{Hit, HitRegion, LIB_COLS, LIB_ROWS};
use crate::theme::{self, fg};
use crate::widgets::{
    CARD_H, CARD_W, CardLook, draw_card_with_cost, draw_tooltip_box, plain_segments, tooltip_lines,
};
use gloam_core::card::CardRef;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Line;
use ratatui::widgets::{Block, BorderType, Paragraph};

pub const STEP: u16 = CARD_W + 1;
pub const GRID_W: u16 = LIB_COLS as u16 * STEP - 1;
pub const GRID_H: u16 = LIB_ROWS as u16 * CARD_H;

/// One card in the grid.
#[derive(Clone, Copy, Debug)]
pub struct Item {
    pub card: CardRef,
    /// Drawn greyed out (a choice that can't be taken).
    pub dim: bool,
    /// What the card costs now, if that is not its printed cost (a fight's piles).
    pub cost: Option<i32>,
}

/// Draw the rows of `items` that show `cursor`, with `area`'s corner as the
/// grid's. Each card is a `hit(i)` region.
pub fn draw_grid(
    f: &mut Frame,
    area: Rect,
    items: &[Item],
    cursor: usize,
    hits: &mut Vec<HitRegion>,
    hit: fn(usize) -> Hit,
) {
    let first_row = (cursor / LIB_COLS + 1).saturating_sub(LIB_ROWS);
    for slot in 0..LIB_COLS * LIB_ROWS {
        let i = first_row * LIB_COLS + slot;
        let Some(item) = items.get(i) else {
            break;
        };
        let (col, row) = (slot % LIB_COLS, slot / LIB_COLS);
        let rect = Rect::new(
            area.x + col as u16 * STEP,
            area.y + row as u16 * CARD_H,
            CARD_W,
            CARD_H,
        );
        draw_card_with_cost(
            f,
            rect,
            item.card,
            CardLook {
                selected: i == cursor,
                playable: !item.dim,
            },
            &plain_segments(item.card),
            item.cost,
        );
        hits.push(HitRegion { rect, hit: hit(i) });
    }
}

/// "3 of 12   rows 1-2 of 2", under the grid.
pub fn draw_status(f: &mut Frame, area: Rect, cursor: usize, len: usize, extra: Line<'static>) {
    let rows = len.div_ceil(LIB_COLS).max(1);
    let first = (cursor / LIB_COLS + 1).saturating_sub(LIB_ROWS);
    let mut spans = vec![ratatui::text::Span::styled(
        format!(
            "{} of {len}   rows {}-{} of {rows}   ",
            (cursor + 1).min(len),
            first + 1,
            (first + LIB_ROWS).min(rows)
        ),
        fg(theme::DIM),
    )];
    spans.extend(extra.spans);
    f.render_widget(
        Paragraph::new(Line::from(spans)),
        Rect::new(area.x, area.y + GRID_H, GRID_W.max(area.width), 1),
    );
}

/// The highlighted card, explained, to the right of the grid.
pub fn draw_panel(f: &mut Frame, area: Rect, card: CardRef) {
    let px = area.x + GRID_W + 2;
    let panel = Rect::new(px, area.y, area.right().saturating_sub(px), GRID_H);
    if panel.width < 12 {
        return;
    }
    let lines = tooltip_lines(card, panel.width.saturating_sub(4) as usize);
    let h = (lines.len() as u16 + 2).min(panel.height);
    draw_tooltip_box(f, Rect::new(panel.x, panel.y, panel.width, h), card, lines);
}

/// The sort and filter chips: click one to step it. Lit when it changes
/// what is shown.
pub fn view_chips(
    f: &mut Frame,
    x: u16,
    y: u16,
    view: &crate::cardview::CardView,
    hits: &mut Vec<HitRegion>,
) {
    for i in 0..3 {
        let (label, active) = view.label(i);
        let rect = Rect::new(x + i as u16 * 21, y, 20, 3);
        button(f, rect, &label, active);
        hits.push(HitRegion {
            rect,
            hit: Hit::View(i),
        });
    }
}

/// A thick-bordered button.
pub fn button(f: &mut Frame, rect: Rect, label: &str, selected: bool) {
    let style = if selected {
        Style::new()
            .fg(Color::Black)
            .bg(theme::SELECT)
            .add_modifier(Modifier::BOLD)
    } else {
        fg(theme::TEXT)
    };
    let b = Block::bordered()
        .border_type(BorderType::Thick)
        .style(style);
    let inside = b.inner(rect);
    f.render_widget(b, rect);
    f.render_widget(
        Paragraph::new(Line::styled(label.to_string(), style)).centered(),
        inside,
    );
}
