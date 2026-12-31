//! The deck viewer (`d`) and the combat piles viewer (`p`): a grid of cards,
//! like the library, with the highlighted one explained beside it.

use crate::app::{App, Hit, HitRegion, Overlay};
use crate::theme::{self, bold, fg};
use crate::view::grid::{self, Item, button};
use crate::widgets::wrap_text;
use gloam_core::card::CardRef;
use gloam_middle::tone::Tone;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::{Block, BorderType, Clear, Scrollbar, ScrollbarOrientation, ScrollbarState};

const TAB_W: u16 = 22;
const PILES: [&str; 3] = ["Draw pile", "Discard pile", "Exhausted"];

pub fn draw(f: &mut Frame, area: Rect, app: &mut App, which: Overlay) {
    f.render_widget(Clear, area);
    let preview = app.session.viewer.upgrades;
    let title = match which {
        Overlay::Deck | Overlay::Map | Overlay::Log => {
            format!(" Your deck ({}) ", app.session.run.deck.len())
        }
        Overlay::Piles => " Draw, discard and exhaust piles ".to_string(),
    };
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(bold(theme::ACCENT))
        .title(Line::styled(title, bold(theme::TEXT)));
    let inner = block.inner(area);
    f.render_widget(block, area);

    let piles: [Vec<CardRef>; 3] = match (which, app.session.combat.as_ref()) {
        (Overlay::Piles, Some(ui)) => [ui.pile_refs(0), ui.pile_refs(1), ui.pile_refs(2)],
        _ => [Vec::new(), Vec::new(), Vec::new()],
    };

    // Tabs for the three piles, and a way out.
    if which == Overlay::Piles {
        for (i, name) in PILES.iter().enumerate() {
            let rect = Rect::new(inner.x + 1 + i as u16 * (TAB_W + 1), inner.y, TAB_W, 3);
            button(
                f,
                rect,
                &format!("{name} ({})", piles[i].len()),
                i == app.session.viewer.tab,
            );
            app.hits.push(HitRegion {
                rect,
                hit: Hit::LibTab(i),
            });
        }
    }
    if which == Overlay::Deck {
        let labels = app.session.viewer_labels();
        grid::view_chips(f, inner.x + 1, inner.y, &labels, &mut app.hits);
    }
    let back = Rect::new(inner.right().saturating_sub(16), inner.y, 15, 3);
    button(f, back, "Close (Esc)", false);
    app.hits.push(HitRegion {
        rect: back,
        hit: Hit::LibBack,
    });

    let items: Vec<Item> = app
        .session
        .viewer_cards()
        .into_iter()
        .map(|(card, cost)| Item {
            card,
            dim: false,
            cost,
        })
        .collect();
    app.overlay_cursor = app.overlay_cursor.min(items.len().saturating_sub(1));
    let content = Rect::new(
        inner.x + 1,
        inner.y + 4,
        inner.width.saturating_sub(2),
        inner.height.saturating_sub(5),
    );
    if items.is_empty() {
        let what = if which == Overlay::Deck {
            "no card matches these filters"
        } else {
            "empty"
        };
        f.render_widget(
            ratatui::widgets::Paragraph::new(Line::styled(what, fg(theme::DIM))),
            Rect::new(content.x + 1, content.y, 40, 1),
        );
    }
    let smooth = app.session.options.scroll_smooth();
    grid::draw_grid(
        f,
        content,
        &items,
        app.overlay_cursor,
        &mut app.hits,
        Hit::LibItem,
        smooth.then_some(&mut app.session.viewer.grid),
    );
    let extra = if preview {
        Line::styled("u: showing every card upgraded", bold(theme::GOOD))
    } else {
        Line::styled(
            if which == Overlay::Piles {
                "Tab or 1-3 switch piles   u shows upgrades"
            } else {
                "s sort   f type   r rarity   u shows every card upgraded"
            },
            fg(theme::DIM),
        )
    };
    grid::draw_status(
        f,
        content,
        app.overlay_cursor,
        items.len(),
        extra,
        smooth.then_some(&app.session.viewer.grid),
    );
    if let Some(item) = items.get(app.overlay_cursor) {
        grid::draw_panel(f, content, item.card);
    }
}

/// The combat log (`c`): everything that has happened this fight, newest at the bottom,
/// scrolled back with the arrows, PgUp/PgDn, Home/End or the wheel.
pub fn draw_log(f: &mut Frame, area: Rect, app: &mut App) {
    f.render_widget(Clear, area);
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(bold(theme::ACCENT))
        .title(Line::styled(" Combat log ", bold(theme::TEXT)));
    let inner = block.inner(area);
    f.render_widget(block, area);

    let back = Rect::new(inner.right().saturating_sub(16), inner.y, 15, 3);
    button(f, back, "Close (Esc)", false);
    app.hits.push(HitRegion {
        rect: back,
        hit: Hit::LibBack,
    });

    // Room for the text, with a column for the scroll bar and a line for the keys.
    let text = Rect::new(
        inner.x + 2,
        inner.y + 3,
        inner.width.saturating_sub(5),
        inner.height.saturating_sub(5),
    );
    let width = text.width.max(10) as usize;
    let mut rows: Vec<(String, ratatui::style::Color)> = Vec::new();
    for (entry, tone) in &app.session.log_lines() {
        let color = match tone {
            Tone::Bad => theme::BAD,
            Tone::Select => theme::ACCENT,
            _ => theme::TEXT,
        };
        for (i, l) in wrap_text(entry, width.saturating_sub(2))
            .into_iter()
            .enumerate()
        {
            rows.push((format!("{}{l}", if i == 0 { "" } else { "  " }), color));
        }
    }
    let visible = text.height as usize;
    let max_scroll = rows.len().saturating_sub(visible);
    app.session.viewer.scroll = app.session.viewer.scroll.min(max_scroll);
    let scroll = app.session.viewer.scroll;
    let end = rows.len() - scroll;
    let start = end.saturating_sub(visible);
    let lines: Vec<Line<'static>> = rows[start..end]
        .iter()
        .map(|(l, c)| Line::styled(l.clone(), fg(*c)))
        .collect();
    f.render_widget(ratatui::widgets::Paragraph::new(lines), text);

    let mut bar = ScrollbarState::new(max_scroll).position(max_scroll - scroll);
    f.render_stateful_widget(
        Scrollbar::new(ScrollbarOrientation::VerticalRight),
        Rect::new(text.right() + 1, text.y, 1, text.height),
        &mut bar,
    );
    let status = format!(
        "Up/Down, PgUp/PgDn or the wheel scroll   Home oldest   End newest   c or Esc close            lines {}-{} of {}",
        start + 1.min(rows.len()),
        end,
        rows.len()
    );
    f.render_widget(
        ratatui::widgets::Paragraph::new(Line::styled(status, fg(theme::DIM))),
        Rect::new(
            inner.x + 2,
            inner.bottom().saturating_sub(1),
            inner.width - 4,
            1,
        ),
    );
}
