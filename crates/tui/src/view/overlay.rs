//! The deck viewer (`d`) and the combat piles viewer (`p`): a grid of cards,
//! like the library, with the highlighted one explained beside it.

use crate::app::{App, Hit, HitRegion, Overlay};
use crate::theme::{self, bold, fg};
use crate::view::grid::{self, Item, button};
use gloam_core::card::CardRef;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::{Block, BorderType, Clear};

const TAB_W: u16 = 22;
const PILES: [&str; 3] = ["Draw pile", "Discard pile", "Exhausted"];

pub fn draw(f: &mut Frame, area: Rect, app: &mut App, which: Overlay) {
    f.render_widget(Clear, area);
    let preview = app.show_upgrades;
    let title = match which {
        Overlay::Deck | Overlay::Map => format!(" Your deck ({}) ", app.run.deck.len()),
        Overlay::Piles => " Draw, discard and exhaust piles ".to_string(),
    };
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(bold(theme::ACCENT))
        .title(Line::styled(title, bold(theme::TEXT)));
    let inner = block.inner(area);
    f.render_widget(block, area);

    let piles: [Vec<CardRef>; 3] = match (which, app.combat.as_ref()) {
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
                i == app.overlay_tab,
            );
            app.hits.push(HitRegion {
                rect,
                hit: Hit::LibTab(i),
            });
        }
    }
    if which == Overlay::Deck {
        let view = app.deck_view;
        let labels: Vec<(String, bool)> = (0..3).map(|i| view.label(i)).collect();
        grid::view_chips(f, inner.x + 1, inner.y, &labels, &mut app.hits);
    }
    let back = Rect::new(inner.right().saturating_sub(16), inner.y, 15, 3);
    button(f, back, "Close (Esc)", false);
    app.hits.push(HitRegion {
        rect: back,
        hit: Hit::LibBack,
    });

    let items: Vec<Item> = app
        .overlay_items()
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
    grid::draw_grid(
        f,
        content,
        &items,
        app.overlay_cursor,
        &mut app.hits,
        Hit::LibItem,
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
    grid::draw_status(f, content, app.overlay_cursor, items.len(), extra);
    if let Some(item) = items.get(app.overlay_cursor) {
        grid::draw_panel(f, content, item.card);
    }
}
