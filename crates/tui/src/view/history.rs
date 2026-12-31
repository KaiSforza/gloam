//! The run history: every finished run kept in the database.

use crate::app::{App, HISTORY_ROWS, Hit, HitRegion};
use crate::theme::{self, bold, fg};
use gloam_middle::history::{empty_text, position_text, run_detail, run_row};
use gloam_middle::save::RunSummary;
use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Paragraph, Wrap};

const LIST_W: u16 = 78;
const CHIP_W: u16 = 20;

pub fn draw(f: &mut Frame, area: Rect, app: &mut App) {
    use super::grid::button;
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(fg(theme::ACCENT))
        .title(Line::styled(" Run history ", bold(theme::TEXT)));
    let inner = block.inner(area);
    f.render_widget(block, area);

    // The sort and filter chips, and the way back.
    for i in 0..3 {
        let (mut label, active) = app.session.history.view.label(i);
        let typing = i == 2 && app.session.history.searching;
        if typing {
            label = format!("Seed: {}█", app.session.history.view.search);
        }
        let rect = Rect::new(inner.x + 1 + i as u16 * (CHIP_W + 1), inner.y, CHIP_W, 3);
        button(f, rect, &label, active || typing);
        app.hits.push(HitRegion {
            rect,
            hit: Hit::HistChip(i),
        });
    }
    let back = Rect::new(inner.right().saturating_sub(15), inner.y, 14, 3);
    button(f, back, "Back (Esc)", false);
    app.hits.push(HitRegion {
        rect: back,
        hit: Hit::LibBack,
    });

    let content = Rect::new(
        inner.x + 1,
        inner.y + 4,
        inner.width.saturating_sub(2),
        inner.height.saturating_sub(5),
    );
    let runs: Vec<RunSummary> = app.session.history_runs().into_iter().cloned().collect();
    let (cursor, scroll) = (app.session.history.cursor, app.session.history.scroll);
    draw_list(f, content, app, &runs, cursor, scroll);
    if let Some(run) = runs.get(cursor) {
        let x = content.x + LIST_W + 2;
        let detail = Rect::new(
            x,
            content.y,
            content.right().saturating_sub(x),
            content.height,
        );
        draw_detail(f, detail, run);
    }

    f.render_widget(
        Paragraph::new(Line::styled(
            "arrows, PgUp/PgDn, wheel scroll   s sort   f result   / seed   x clear   Esc back",
            fg(theme::DIM),
        ))
        .alignment(Alignment::Center),
        Rect::new(inner.x, inner.bottom().saturating_sub(1), inner.width, 1),
    );
}

fn draw_list(
    f: &mut Frame,
    area: Rect,
    app: &mut App,
    runs: &[RunSummary],
    cursor: usize,
    scroll: usize,
) {
    let w = LIST_W.min(area.width);
    let total = app.session.history.rows.len();
    f.render_widget(
        Paragraph::new(Line::styled(
            format!(
                "  {:<16}  {:<6} {:>6}  {:>7}  {:>3} {:>5}  Seed",
                "Finished (UTC)", "Result", "Score", "Time", "Act", "Rooms"
            ),
            fg(theme::DIM),
        )),
        Rect::new(area.x, area.y, w, 1),
    );
    if runs.is_empty() {
        f.render_widget(
            Paragraph::new(Line::styled(empty_text(total), fg(theme::DIM))),
            Rect::new(area.x + 2, area.y + 2, w.saturating_sub(2), 1),
        );
        return;
    }
    let rows = HISTORY_ROWS.min(area.height.saturating_sub(3) as usize);
    for (slot, run) in runs.iter().skip(scroll).take(rows).enumerate() {
        let i = scroll + slot;
        let selected = i == cursor;
        let row = run_row(run);
        let color = if row.won { theme::GOOD } else { theme::BAD };
        let text = format!(
            "{} {:<16}  {:<6} {:>6}  {:>7}  {:>3} {:>5}  {}",
            if selected { ">" } else { " " },
            row.date,
            row.result,
            row.score,
            row.time,
            row.act,
            row.rooms,
            row.seed,
        );
        let style = if selected {
            Style::new()
                .fg(Color::Black)
                .bg(theme::SELECT)
                .add_modifier(Modifier::BOLD)
        } else {
            fg(color)
        };
        let rect = Rect::new(area.x, area.y + 1 + slot as u16, w, 1);
        f.render_widget(Paragraph::new(Line::styled(text, style)), rect);
        app.hits.push(HitRegion {
            rect,
            hit: Hit::HistRow(i),
        });
    }
    f.render_widget(
        Paragraph::new(Line::styled(
            position_text(cursor, runs.len(), total),
            fg(theme::DIM),
        )),
        Rect::new(area.x, area.y + 2 + rows as u16, w, 1),
    );
}

fn draw_detail(f: &mut Frame, area: Rect, run: &RunSummary) {
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(fg(theme::DIM))
        .title(Line::styled(
            format!(" Seed {} ", run.seed),
            bold(theme::TEXT),
        ));
    let inner = block.inner(area);
    f.render_widget(block, area);

    let d = run_detail(run);
    let color = if d.won { theme::GOOD } else { theme::BAD };
    let mut lines = vec![Line::from(Span::styled(d.result, bold(color)))];
    for (label, value) in &d.facts {
        lines.push(Line::from(vec![
            Span::styled(format!("{label:<9}"), fg(theme::DIM)),
            Span::styled(value.clone(), fg(theme::TEXT)),
        ]));
    }
    lines.push(Line::raw(""));
    lines.push(Line::styled("Score", bold(theme::TEXT)));
    // What is below the score rows: the total, and the relics and the deck (which wrap).
    let text_w = (inner.width.saturating_sub(4) as usize).max(1);
    let wrapped = |s: &str| s.chars().count().div_ceil(text_w).max(1);
    let below = 8 + wrapped(&d.relics) + wrapped(&d.deck) + d.log.len();
    let room = (inner.height.saturating_sub(1) as usize).saturating_sub(lines.len() + below);
    if d.score.len() <= room {
        for (label, detail, points) in &d.score {
            lines.push(Line::from(vec![
                Span::styled(format!("  {label:<16}"), fg(theme::TEXT)),
                Span::styled(format!("{detail:<16}"), fg(theme::DIM)),
                Span::styled(format!("{points:>6}"), fg(theme::TEXT)),
            ]));
        }
    } else {
        // Too many rows for the panel: two to a line, without the counts.
        for pair in d.score.chunks(2) {
            let mut spans = Vec::new();
            for (label, _, points) in pair {
                spans.push(Span::styled(format!("  {label:<16}"), fg(theme::TEXT)));
                spans.push(Span::styled(format!("{points:>5}"), fg(theme::TEXT)));
            }
            lines.push(Line::from(spans));
        }
    }
    lines.push(Line::from(vec![
        Span::styled(format!("  {:<32}", "Total"), bold(theme::GOLD)),
        Span::styled(format!("{:>6}", d.total), bold(theme::GOLD)),
    ]));
    lines.push(Line::raw(""));
    lines.push(Line::styled(d.relics_title, bold(theme::TEXT)));
    lines.push(Line::styled(d.relics, fg(theme::ACCENT)));
    lines.push(Line::raw(""));
    lines.push(Line::styled(d.deck_title, bold(theme::TEXT)));
    lines.push(Line::styled(d.deck, fg(theme::DIM)));
    lines.push(Line::raw(""));
    lines.push(Line::styled("Run log", bold(theme::TEXT)));
    for text in d.log {
        lines.push(Line::styled(text, fg(theme::DIM)));
    }
    f.render_widget(
        Paragraph::new(lines).wrap(Wrap { trim: false }),
        Rect::new(
            inner.x + 2,
            inner.y + 1,
            inner.width.saturating_sub(4),
            inner.height.saturating_sub(1),
        ),
    );
}
