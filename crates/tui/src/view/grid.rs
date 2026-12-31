//! A grid of cards like the library's, for the card pickers and the deck and
//! piles viewers. The highlighted card is explained in a panel beside it.

use crate::app::{Hit, HitRegion, LIB_COLS, LIB_ROWS};
use crate::theme::{self, fg};
use crate::view::clip::draw_clipped;
use crate::widgets::{
    CARD_H, CARD_W, CardLook, draw_card_with_cost, draw_tooltip_box, plain_segments, render_card,
    tooltip_lines,
};
use gloam_core::card::CardRef;
use gloam_middle::scroll::Scroll;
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
    smooth: Option<&mut Scroll>,
) {
    if let Some(scroll) = smooth {
        return draw_smooth(f, area, items, cursor, hits, hit, scroll);
    }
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

/// The grid scrolled by text rows: the cards that have a row in view, cut off at the top and
/// the bottom of the viewport, each clickable where it shows.
fn draw_smooth(
    f: &mut Frame,
    area: Rect,
    items: &[Item],
    cursor: usize,
    hits: &mut Vec<HitRegion>,
    hit: fn(usize) -> Hit,
    scroll: &mut Scroll,
) {
    let viewport = Rect::new(area.x, area.y, GRID_W, GRID_H);
    scroll.report(GRID_H as usize, items.len(), LIB_COLS, CARD_H as usize);
    if cursor < items.len() {
        scroll.sync(cursor);
    }
    for i in scroll.visible_items(items.len()) {
        let item = &items[i];
        let Some(clip) = scroll.clip(scroll.item_top(i), CARD_H as usize) else {
            continue;
        };
        let x = area.x + (i % LIB_COLS) as u16 * STEP;
        let look = CardLook {
            selected: i == cursor,
            playable: !item.dim,
        };
        let rect = draw_clipped(f, viewport, x, CARD_W, CARD_H, clip, |buf, at| {
            render_card(
                buf,
                at,
                item.card,
                look,
                &plain_segments(item.card),
                item.cost,
            )
        });
        hits.push(HitRegion { rect, hit: hit(i) });
    }
}

/// "3 of 12   rows 1-2 of 2", under the grid. With smooth scrolling `scroll` says which
/// rows of cards show, partly or whole.
pub fn draw_status(
    f: &mut Frame,
    area: Rect,
    cursor: usize,
    len: usize,
    extra: Line<'static>,
    scroll: Option<&Scroll>,
) {
    let rows = len.div_ceil(LIB_COLS).max(1);
    let mut first = (cursor / LIB_COLS + 1).saturating_sub(LIB_ROWS);
    let mut last = (first + LIB_ROWS).min(rows);
    if let Some(s) = scroll {
        first = s.offset / CARD_H as usize;
        last = (s.offset + s.view()).div_ceil(CARD_H as usize).min(rows);
    }
    let mut spans = vec![ratatui::text::Span::styled(
        format!(
            "{} of {len}   rows {}-{} of {rows}   ",
            (cursor + 1).min(len),
            first + 1,
            last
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
    labels: &[(String, bool)],
    hits: &mut Vec<HitRegion>,
) {
    for (i, (label, active)) in labels.iter().enumerate() {
        let rect = Rect::new(x + i as u16 * 25, y, 24, 3);
        button(f, rect, label, *active);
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
