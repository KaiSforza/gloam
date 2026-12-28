//! The run history: every finished run kept in the database.

use crate::app::{App, HISTORY_ROWS, Hit, HitRegion};
use crate::theme::{self, bold, fg};
use gloam_core::run::RunMode;
use gloam_core::score::format_time;
use gloam_middle::history::format_date;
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
        let (mut label, active) = app.history.view.label(i);
        let typing = i == 2 && app.history.searching;
        if typing {
            label = format!("Seed: {}█", app.history.view.search);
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
    let runs: Vec<RunSummary> = app.history_runs().into_iter().cloned().collect();
    let (cursor, scroll) = (app.history.cursor, app.history.scroll);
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
    let total = app.history.rows.len();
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
        let text = if total == 0 {
            "No runs yet. A run is kept when it ends."
        } else {
            "No run matches these filters. Press x to clear them."
        };
        f.render_widget(
            Paragraph::new(Line::styled(text, fg(theme::DIM))),
            Rect::new(area.x + 2, area.y + 2, w.saturating_sub(2), 1),
        );
        return;
    }
    let rows = HISTORY_ROWS.min(area.height.saturating_sub(3) as usize);
    for (slot, run) in runs.iter().skip(scroll).take(rows).enumerate() {
        let i = scroll + slot;
        let selected = i == cursor;
        let (result, color) = if run.won {
            ("Won", theme::GOOD)
        } else {
            ("Died", theme::BAD)
        };
        let text = format!(
            "{} {:<16}  {:<6} {:>6}  {:>7}  {:>3} {:>5}  {}{}",
            if selected { ">" } else { " " },
            format_date(run.finished_at),
            result,
            run.score,
            format_time(run.secs),
            run.act,
            run.rooms,
            run.seed,
            if run.mode == RunMode::Quick {
                "  Quick"
            } else {
                ""
            },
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
            format!(
                "{} of {}   ({} kept in all)",
                (cursor + 1).min(runs.len()),
                runs.len(),
                total
            ),
            fg(theme::DIM),
        )),
        Rect::new(area.x, area.y + 2 + rows as u16, w, 1),
    );
}

/// "Cut ×5, Shroud ×4, Sting+": the deck as names with counts.
fn deck_text(deck: &[(String, bool)]) -> String {
    let mut counted: Vec<(String, usize)> = Vec::new();
    for (name, up) in deck {
        let label = if *up {
            format!("{name}+")
        } else {
            name.clone()
        };
        match counted.iter_mut().find(|(l, _)| *l == label) {
            Some((_, n)) => *n += 1,
            None => counted.push((label, 1)),
        }
    }
    counted
        .into_iter()
        .map(|(l, n)| if n > 1 { format!("{l} ×{n}") } else { l })
        .collect::<Vec<_>>()
        .join(", ")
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

    let (result, color) = if run.won {
        ("Victory", theme::GOOD)
    } else {
        ("Died", theme::BAD)
    };
    let stat = |label: &str, value: String| {
        Line::from(vec![
            Span::styled(format!("{label:<9}"), fg(theme::DIM)),
            Span::styled(value, fg(theme::TEXT)),
        ])
    };
    let mut lines = vec![
        Line::from(Span::styled(result, bold(color))),
        stat("Finished", format!("{} UTC", format_date(run.finished_at))),
        stat("Time", format_time(run.secs)),
        stat("Reached", format!("act {}, {} rooms", run.act, run.rooms)),
        stat(
            "Killed",
            format!(
                "{} enemies, {} elites, {} bosses",
                run.enemies, run.elites, run.bosses
            ),
        ),
        stat("HP", format!("{}/{}", run.hp.max(0), run.max_hp)),
        Line::raw(""),
        Line::styled("Score", bold(theme::TEXT)),
    ];
    // Gold is not used in Quick Play; its runs are marked instead.
    if run.mode == RunMode::Quick {
        lines.insert(1, stat("Mode", "Quick Play".to_string()));
    } else {
        lines.insert(6, stat("Gold", run.gold.to_string()));
    }
    for (label, detail, points) in &run.lines {
        lines.push(Line::from(vec![
            Span::styled(format!("  {label:<16}"), fg(theme::TEXT)),
            Span::styled(format!("{detail:<16}"), fg(theme::DIM)),
            Span::styled(format!("{points:>6}"), fg(theme::TEXT)),
        ]));
    }
    lines.push(Line::from(vec![
        Span::styled(format!("  {:<32}", "Total"), bold(theme::GOLD)),
        Span::styled(format!("{:>6}", run.score), bold(theme::GOLD)),
    ]));
    lines.push(Line::raw(""));
    lines.push(Line::styled(
        format!("Relics ({})", run.relics.len()),
        bold(theme::TEXT),
    ));
    lines.push(Line::styled(
        if run.relics.is_empty() {
            "none".to_string()
        } else {
            run.relics.join(", ")
        },
        fg(theme::ACCENT),
    ));
    lines.push(Line::raw(""));
    lines.push(Line::styled(
        format!("Deck ({})", run.deck.len()),
        bold(theme::TEXT),
    ));
    lines.push(Line::styled(deck_text(&run.deck), fg(theme::DIM)));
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
