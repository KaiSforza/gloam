//! The main menu.

use crate::app::{App, ConfirmSel, Hit, HitRegion};
use crate::theme::{self, bold, fg, mix};
use crate::view::menu::draw_entry;
use crate::widgets::centered;
use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, Paragraph};

pub(super) const TITLE_ART: [&str; 9] = [
    "       ·                                                  ╷",
    "                                                         ╭┴╮",
    "   ╷         ██████  ██       ██████   █████  ███    ███ │✦│",
    " ╲ │ ╱      ██       ██      ██    ██ ██   ██ ████  ████ ╰┬╯",
    "  ╲│╱       ██   ███ ██      ██    ██ ███████ ██ ████ ██  │",
    "   │        ██    ██ ██      ██    ██ ██   ██ ██  ██  ██  │     ╷",
    " ╲ │ ╱       ██████  ███████  ██████  ██   ██ ██      ██  │   ╲ │ ╱",
    "~──┴─────╌╌───────────────────────────────╌╌──────────────┴─────┴──~",
    "                                                          ·",
];
pub(super) const LANTERN_X: usize = 58;
pub(super) const REEDS: Color = Color::Rgb(90, 70, 124);
pub(super) const LANTERN: Color = Color::Rgb(187, 132, 64);
pub(super) const REFLECTION: Color = Color::Rgb(115, 80, 47);
const LANTERN_PERIOD_MS: u64 = 3_200;
const REFLECTION_LAG_MS: u64 = 180;

const ROWS_PER_ENTRY: u16 = 3;
const MENU_W: u16 = 80;

pub fn draw(f: &mut Frame, area: Rect, app: &mut App) {
    app.anim
        .observe_cursor(app.session.screen() as u8, app.cursor);
    let entries = app.session.entries();
    let cursor = app.cursor.min(entries.len().saturating_sub(1));

    let art = draw_title_art(f, area, app.anim.enabled().then_some(app.clock));
    f.render_widget(
        Paragraph::new(vec![
            Line::styled("a deck-building roguelike", fg(theme::DIM)),
            Line::styled("They walk the Mire alone.", fg(theme::TEXT)),
        ])
        .alignment(Alignment::Center),
        Rect::new(area.x, art.bottom() + 1, area.width, 2),
    );

    let height = entries.len() as u16 * ROWS_PER_ENTRY + 2;
    let rect = centered(area, MENU_W, height);
    let rect = Rect::new(rect.x, art.bottom() + 4, rect.width, rect.height);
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
            if app.session.can_quit {
                "↑/↓ choose   Enter select   q quit"
            } else {
                "↑/↓ choose   Enter select"
            },
            fg(theme::DIM),
        ))
        .alignment(Alignment::Center),
        Rect::new(area.x, rect.bottom() + 1, area.width, 1),
    );
}

fn glow_wave(ms: u64) -> f32 {
    let phase = (ms % LANTERN_PERIOD_MS) as f32 / LANTERN_PERIOD_MS as f32;
    (1.0 - (phase * std::f32::consts::TAU).cos()) * 0.5
}

fn draw_title_art(f: &mut Frame, area: Rect, clock: Option<u64>) -> Rect {
    let glow = clock.map_or(0.0, glow_wave);
    let ripple = clock.map_or(0.0, |ms| glow_wave(ms.saturating_sub(REFLECTION_LAG_MS)));
    let flame = bold(mix(theme::GOLD, LANTERN, glow * 0.4));
    let lantern = fg(mix(LANTERN, REFLECTION, glow * 0.22));
    let reflection = fg(mix(REFLECTION, Color::Rgb(0, 0, 0), ripple * 0.18));

    let lines: Vec<Line> = TITLE_ART
        .iter()
        .enumerate()
        .map(|(y, row)| {
            Line::from_iter(row.chars().enumerate().map(|(x, glyph)| {
                let style = match glyph {
                    '█' => bold(theme::ACCENT),
                    '✦' => flame,
                    _ if y < 7 && x.abs_diff(LANTERN_X) <= 1 => lantern,
                    _ if x == LANTERN_X => reflection,
                    _ => fg(REEDS),
                };
                Span::styled(glyph.to_string(), style)
            }))
        })
        .collect();
    let width = lines.iter().map(Line::width).max().unwrap_or_default() as u16;
    let art = centered(area, width, TITLE_ART.len() as u16);
    let art = Rect::new(art.x, area.y + 1, art.width, art.height);
    f.render_widget(Paragraph::new(lines), art);
    art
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
        .session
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
    if app.session.scores.is_empty() {
        return;
    }
    let w = 32u16;
    let x = menu.right() + 1;
    if x + w > area.right() {
        return;
    }
    let panel = Rect::new(x, menu.y, w, app.session.scores.len() as u16 + 4);
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(fg(theme::DIM))
        .title(Line::styled(" Best runs ", bold(theme::TEXT)));
    let inner = block.inner(panel);
    f.render_widget(block, panel);
    let mut lines = vec![Line::styled("score    seed       time", fg(theme::DIM))];
    for e in &app.session.scores {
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
