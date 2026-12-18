//! The main menu.

use crate::app::{App, Hit, HitRegion};
use crate::theme::{self, bold, fg};
use crate::view::menu::draw_entry;
use crate::widgets::centered;
use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Paragraph};

/// Placeholder logo, in block characters.
pub const LOGO: [&str; 5] = [
    " ██████  ██       ██████   █████  ███    ███",
    "██       ██      ██    ██ ██   ██ ████  ████",
    "██   ███ ██      ██    ██ ███████ ██ ████ ██",
    "██    ██ ██      ██    ██ ██   ██ ██  ██  ██",
    " ██████  ███████  ██████  ██   ██ ██      ██",
];

const ROWS_PER_ENTRY: u16 = 3;
const MENU_W: u16 = 80;

pub fn draw(f: &mut Frame, area: Rect, app: &mut App) {
    app.anim.observe_cursor(app.screen() as u8, app.cursor);
    let entries = app.entries();
    let cursor = app.cursor.min(entries.len().saturating_sub(1));

    let logo_w = LOGO[0].chars().count() as u16;
    let logo = centered(area, logo_w, LOGO.len() as u16);
    let logo = Rect::new(logo.x, area.y + 4, logo.width, logo.height);
    f.render_widget(
        Paragraph::new(
            LOGO.iter()
                .map(|l| Line::styled(*l, bold(theme::ACCENT)))
                .collect::<Vec<_>>(),
        ),
        logo,
    );
    f.render_widget(
        Paragraph::new(vec![
            Line::styled("a deck-building roguelike", fg(theme::DIM)),
            Line::styled("They walk the Mire alone.", fg(theme::TEXT)),
        ])
        .alignment(Alignment::Center),
        Rect::new(area.x, logo.bottom() + 1, area.width, 2),
    );

    let height = entries.len() as u16 * ROWS_PER_ENTRY + 2;
    let rect = centered(area, MENU_W, height);
    let rect = Rect::new(rect.x, logo.bottom() + 5, rect.width, rect.height);
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(fg(theme::ACCENT));
    let inner = block.inner(rect);
    f.render_widget(block, rect);
    for (i, e) in entries.iter().enumerate() {
        let row = Rect::new(
            inner.x + 1,
            inner.y + i as u16 * ROWS_PER_ENTRY,
            inner.width.saturating_sub(2),
            ROWS_PER_ENTRY - 1,
        );
        draw_entry(f, row, e, i == cursor, app.anim.pulse(i));
        app.hits.push(HitRegion {
            rect: row,
            hit: Hit::Choice(i),
        });
    }

    draw_best_runs(f, area, rect, app);

    let hint = if app.menu.editing.is_some() {
        "Type the seed   Backspace delete   Enter set   Esc cancel"
    } else {
        "↑/↓ choose   Enter select   r random seed   e edit seed   q quit"
    };
    f.render_widget(
        Paragraph::new(Line::styled(hint, fg(theme::DIM))).alignment(Alignment::Center),
        Rect::new(area.x, rect.bottom() + 1, area.width, 1),
    );
}

/// The best finished runs, to the right of the menu when there is room.
fn draw_best_runs(f: &mut Frame, area: Rect, menu: Rect, app: &App) {
    if app.scores.is_empty() {
        return;
    }
    let w = 32u16;
    let x = menu.right() + 1;
    if x + w > area.right() {
        return;
    }
    let panel = Rect::new(x, menu.y, w, app.scores.len() as u16 + 4);
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(fg(theme::DIM))
        .title(Line::styled(" Best runs ", bold(theme::TEXT)));
    let inner = block.inner(panel);
    f.render_widget(block, panel);
    let mut lines = vec![Line::styled("score    seed       time", fg(theme::DIM))];
    for e in &app.scores {
        let (mark, color) = if e.won {
            ("W", theme::GOOD)
        } else {
            ("L", theme::BAD)
        };
        lines.push(Line::from(vec![
            Span::styled(format!("{:>5} ", e.score), bold(theme::GOLD)),
            Span::styled(format!("{mark} "), bold(color)),
            Span::styled(format!("{}  ", e.seed), fg(theme::TEXT)),
            Span::styled(gloam_core::score::format_time(e.secs), fg(theme::DIM)),
        ]));
    }
    f.render_widget(
        Paragraph::new(lines),
        Rect::new(
            inner.x + 1,
            inner.y + 1,
            inner.width.saturating_sub(2),
            inner.height,
        ),
    );
}
