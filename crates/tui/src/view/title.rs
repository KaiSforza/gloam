//! The main menu.

use crate::app::{App, ConfirmSel, Hit, HitRegion};
use crate::theme::{self, bold, fg};
use crate::view::menu::draw_entry;
use crate::widgets::centered;
use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, Paragraph};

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

    f.render_widget(
        Paragraph::new(Line::styled(
            "↑/↓ choose   Enter select   q quit",
            fg(theme::DIM),
        ))
        .alignment(Alignment::Center),
        Rect::new(area.x, rect.bottom() + 1, area.width, 1),
    );
}

/// "Start a new run?" when a saved run would be replaced. Drawn last.
pub fn draw_confirm_new(f: &mut Frame, area: Rect, app: &mut App) {
    let r = centered(area, 64, 10);
    f.render_widget(Clear, r);
    let block = Block::bordered()
        .border_type(BorderType::Double)
        .border_style(bold(theme::SELECT))
        .title(Line::styled(" Start a new run? ", bold(theme::TEXT)));
    let inner = block.inner(r);
    f.render_widget(block, r);
    let saved = app
        .resume
        .as_ref()
        .map(|s| {
            format!(
                "Your saved run (seed {}, act {}) will be lost.",
                s.run.seed, s.run.act
            )
        })
        .unwrap_or_default();
    f.render_widget(
        Paragraph::new(vec![
            Line::raw(""),
            Line::styled(
                "Are you sure you want to start a new run?",
                bold(theme::TEXT),
            ),
            Line::styled(saved, fg(theme::BAD)),
            Line::styled("Continue run keeps it.", fg(theme::DIM)),
        ])
        .centered(),
        Rect::new(inner.x, inner.y, inner.width, inner.height.min(4)),
    );
    let (bw, bh, gap) = (16u16, 3u16, 3u16);
    let total = bw * 2 + gap;
    let x0 = inner.x + inner.width.saturating_sub(total) / 2;
    let y = inner.bottom().saturating_sub(bh + 1).max(inner.y);
    for (i, (label, hit, sel)) in [
        ("Yes (y)", Hit::ConfirmYes, ConfirmSel::Yes),
        ("No (n)", Hit::ConfirmNo, ConfirmSel::No),
    ]
    .into_iter()
    .enumerate()
    {
        let rect = Rect::new(x0 + i as u16 * (bw + gap), y, bw, bh);
        let style = if sel == app.confirm_sel {
            Style::new()
                .fg(Color::Black)
                .bg(theme::SELECT)
                .add_modifier(Modifier::BOLD)
        } else {
            fg(theme::TEXT)
        };
        let button = Block::bordered()
            .border_type(BorderType::Thick)
            .style(style);
        let inside = button.inner(rect);
        f.render_widget(button, rect);
        f.render_widget(
            Paragraph::new(Line::styled(label, style)).centered(),
            inside,
        );
        app.hits.push(HitRegion { rect, hit });
    }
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
