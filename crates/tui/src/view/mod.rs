//! Drawing. Each frame rebuilds the list of clickable regions as it draws,
//! so mouse input always matches what is on screen.

mod combat;
mod library;
mod map;
mod menu;
mod overlay;
mod title;

use crate::app::{App, ConfirmSel, Hit, HitRegion, Pick, Screen};
use crate::theme::{self, bold, fg};
use crate::widgets::centered;
use crate::{MIN_HEIGHT, MIN_WIDTH};
use gloam_core::run::Run;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, Paragraph};
use ratatui::Frame;

pub fn draw(app: &mut App, f: &mut Frame) {
    app.hits.clear();
    let area = f.area();
    if area.width < MIN_WIDTH || area.height < MIN_HEIGHT {
        draw_too_small(f, area);
        if app.confirm_quit {
            draw_confirm(f, area, app);
        }
        return;
    }
    let screen = app.screen();
    if matches!(screen, Screen::Title | Screen::Library) {
        if screen == Screen::Title {
            title::draw(f, area, app);
        } else {
            library::draw(f, area, app);
        }
        draw_notice(f, area, app);
        return;
    }
    let [top, body] = Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(area);
    draw_top_bar(f, top, app);

    match screen {
        Screen::Combat => {
            if let Some(ui) = app.combat.as_ref() {
                combat::draw(f, body, &app.run, ui, &mut app.hits);
            }
        }
        Screen::Map => map::draw(f, body, app),
        _ => menu::draw(f, body, app),
    }

    draw_notice(f, body, app);
    if let Some(which) = app.overlay {
        overlay::draw(f, body, app, which);
    }
    if app.confirm_quit {
        draw_confirm(f, area, app);
    }
}

/// A one-line message along the bottom of `body`.
fn draw_notice(f: &mut Frame, body: Rect, app: &App) {
    if let Some(notice) = &app.notice {
        let r = Rect::new(body.x, body.bottom().saturating_sub(1), body.width, 1);
        f.render_widget(Clear, r);
        f.render_widget(
            Paragraph::new(Line::styled(format!(" {notice}"), bold(theme::BAD))),
            r,
        );
    }
}

/// "Quit?" dialog. Drawn last, so its buttons are the topmost click targets.
fn draw_confirm(f: &mut Frame, area: Rect, app: &mut App) {
    let r = centered(area, 64, 10);
    f.render_widget(Clear, r);
    let block = Block::bordered()
        .border_type(BorderType::Double)
        .border_style(bold(theme::SELECT))
        .title(Line::styled(" Quit? ", bold(theme::TEXT)));
    let inner = block.inner(r);
    f.render_widget(block, r);
    f.render_widget(
        Paragraph::new(vec![
            Line::raw(""),
            Line::styled("Leave Gloam?", bold(theme::TEXT)),
            Line::styled(
                format!("Seed {} replays this run.", app.run.seed),
                fg(theme::DIM),
            ),
            Line::styled("Menu abandons the run for the main menu.", fg(theme::DIM)),
        ])
        .centered(),
        Rect::new(inner.x, inner.y, inner.width, inner.height.min(4)),
    );

    let (bw, bh, gap) = (16u16, 3u16, 3u16);
    let total = bw * 3 + gap * 2;
    let x0 = inner.x + inner.width.saturating_sub(total) / 2;
    let y = inner.bottom().saturating_sub(bh + 1).max(inner.y);
    for (i, (label, hit, sel)) in [
        ("Yes (y)", Hit::ConfirmYes, ConfirmSel::Yes),
        ("Menu (m)", Hit::ConfirmMenu, ConfirmSel::Menu),
        ("No (n)", Hit::ConfirmNo, ConfirmSel::No),
    ]
    .into_iter()
    .enumerate()
    {
        let selected = sel == app.confirm_sel;
        let rect = Rect::new(x0 + i as u16 * (bw + gap), y, bw, bh);
        let style = if selected {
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
        Pick::RestUpgrade => "Upgrade which card?",
        Pick::RestRemove => "Remove which card?",
        Pick::ShopRemoval => "Pay to remove which card?",
    }
}
