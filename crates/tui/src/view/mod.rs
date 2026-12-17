//! Drawing. Each frame rebuilds the list of clickable regions as it draws,
//! so mouse input always matches what is on screen.

mod combat;
mod map;
mod menu;
mod overlay;

use crate::app::{App, Pick, Screen};
use crate::theme::{self, bold, fg};
use crate::widgets::centered;
use crate::{MIN_HEIGHT, MIN_WIDTH};
use gloam_core::run::Run;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Clear, Paragraph};
use ratatui::Frame;

pub fn draw(app: &mut App, f: &mut Frame) {
    app.hits.clear();
    let area = f.area();
    if area.width < MIN_WIDTH || area.height < MIN_HEIGHT {
        draw_too_small(f, area);
        return;
    }
    let [top, body] = Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(area);
    draw_top_bar(f, top, app);

    let screen = app.screen();
    match screen {
        Screen::Combat => {
            if let Some(ui) = app.combat.as_ref() {
                combat::draw(f, body, &app.run, ui, &mut app.hits);
            }
        }
        Screen::Map => map::draw(f, body, app),
        _ => menu::draw(f, body, app),
    }

    if let Some(notice) = &app.notice {
        let r = Rect::new(body.x, body.bottom().saturating_sub(1), body.width, 1);
        f.render_widget(Clear, r);
        f.render_widget(
            Paragraph::new(Line::styled(format!(" {notice}"), bold(theme::BAD))),
            r,
        );
    }
    if app.overlay {
        overlay::draw(f, body, app);
    }
}

fn draw_too_small(f: &mut Frame, area: Rect) {
    let text = vec![
        Line::styled("Terminal too small", bold(theme::BAD)),
        Line::raw(format!(
            "Need {MIN_WIDTH}x{MIN_HEIGHT}, have {}x{}.",
            area.width, area.height
        )),
        Line::styled("Resize the window, or press q to quit.", fg(theme::DIM)),
    ];
    let r = centered(area, 44, 3);
    f.render_widget(Clear, r);
    f.render_widget(Paragraph::new(text).centered(), r);
}

fn draw_top_bar(f: &mut Frame, area: Rect, app: &App) {
    let run: &Run = &app.run;
    let floor = match run.position {
        Some(p) => run.map.node(p).floor + 1,
        None => 0,
    };
    let sep = || Span::styled("  │  ", fg(theme::DIM));
    let mut spans = vec![
        Span::styled(" GLOAM", bold(theme::ACCENT)),
        sep(),
        Span::styled("Seed ", fg(theme::DIM)),
        Span::styled(run.seed.to_string(), bold(theme::SELECT)),
        sep(),
        Span::raw(format!(
            "Act {}  Floor {floor}/{}",
            run.act,
            gloam_core::map::FLOORS
        )),
        sep(),
        Span::styled(format!("HP {}/{}", run.hp, run.max_hp), fg(theme::HP)),
        sep(),
        Span::styled(format!("Gold {}", run.gold), fg(theme::GOLD)),
        sep(),
        Span::styled("Relics ", fg(theme::DIM)),
    ];
    for (i, r) in run.relics.iter().enumerate() {
        if i > 0 {
            spans.push(Span::raw(", "));
        }
        spans.push(Span::styled(r.name(), fg(theme::ACCENT)));
    }
    f.render_widget(Paragraph::new(Line::from(spans)), area);
}

/// Title for the card-removal picker.
pub(crate) fn pick_title(pick: Pick) -> &'static str {
    match pick {
        Pick::RestRemove => "Remove which card?",
        Pick::ShopRemoval => "Pay to remove which card?",
    }
}
