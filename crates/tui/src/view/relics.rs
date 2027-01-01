//! The relics window (`R`, or a tap on the top bar's relics): every relic you carry, its
//! icon, name and what it does, in a list that scrolls when it is long.

use crate::app::{App, Hit, HitRegion};
use crate::icons;
use crate::theme::{self, bold, fg};
use crate::view::grid::button;
use crate::widgets::{centered, wrap_text};
use gloam_middle::text::screens::relics as screens;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, BorderType, Clear, Paragraph, Scrollbar, ScrollbarOrientation, ScrollbarState,
};

/// As wide as a relic's text reads well, and never wider than the screen.
const MAX_W: u16 = 90;
/// Where a relic's text starts, under its name.
const INDENT: usize = 4;

pub fn draw(f: &mut Frame, area: Rect, app: &mut App) {
    let rect = centered(area, area.width.min(MAX_W), area.height);
    f.render_widget(Clear, rect);
    let relics = app.session.run.relics.clone();
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(bold(theme::ACCENT))
        .title(Line::styled(
            format!(" {} ({}) ", screens::TITLE, relics.len()),
            bold(theme::TEXT),
        ));
    let inner = block.inner(rect);
    f.render_widget(block, rect);

    // The list, then a row of keys and the Close button at the foot.
    let foot = 4;
    let list = Rect::new(
        inner.x + 2,
        inner.y + 1,
        inner.width.saturating_sub(4),
        inner.height.saturating_sub(foot + 1),
    );
    let text_w = (list.width as usize).saturating_sub(INDENT + 1).max(10);
    let mut lines: Vec<Line<'static>> = Vec::new();
    if relics.is_empty() {
        lines.push(Line::styled(screens::NONE_YET, fg(theme::DIM)));
    }
    for r in &relics {
        lines.push(Line::from(vec![
            Span::styled(format!("{} ", icons::relic(*r)), fg(theme::ACCENT)),
            Span::styled(r.name().to_string(), bold(theme::ACCENT)),
        ]));
        let (what, price) = r.split_description();
        let pad = " ".repeat(INDENT);
        for l in wrap_text(what, text_w) {
            lines.push(Line::styled(format!("{pad}{l}"), fg(theme::TEXT)));
        }
        if let Some(price) = price {
            for l in wrap_text(price, text_w) {
                lines.push(Line::styled(format!("{pad}{l}"), fg(theme::BAD)));
            }
        }
        lines.push(Line::raw(""));
    }

    let scroll = &mut app.session.ui.viewer.grid;
    scroll.report(list.height as usize, lines.len(), 1, 1);
    let shown: Vec<Line<'static>> = lines
        .into_iter()
        .skip(scroll.offset)
        .take(list.height as usize)
        .collect();
    f.render_widget(Paragraph::new(shown), list);
    if scroll.max_offset() > 0 {
        let mut bar = ScrollbarState::new(scroll.max_offset()).position(scroll.offset);
        f.render_stateful_widget(
            Scrollbar::new(ScrollbarOrientation::VerticalRight),
            Rect::new(inner.right().saturating_sub(1), list.y, 1, list.height),
            &mut bar,
        );
    }

    let keys_y = inner.bottom().saturating_sub(foot);
    f.render_widget(
        Paragraph::new(Line::styled(screens::KEYS, fg(theme::DIM))),
        Rect::new(list.x, keys_y, list.width, 1),
    );
    let close = Rect::new(list.x, keys_y + 1, 15, 3).intersection(inner);
    button(f, close, "Close (Esc)", false);
    app.hits.push(HitRegion {
        rect: close,
        hit: Hit::LibBack,
    });
}
