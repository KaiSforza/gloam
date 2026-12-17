//! Drawing. Each frame rebuilds the list of clickable regions as it draws,
//! so mouse input always matches what is on screen.

mod combat;
mod library;
mod map;
mod menu;
mod overlay;
mod title;

use crate::anim::{lerp_rect, mix, Anchor, Anchors, Anim};
use crate::app::{App, ConfirmSel, Hit, HitRegion, Pick, Screen};
use crate::theme::{self, bold, fg};
use crate::widgets::centered;
use crate::{MIN_HEIGHT, MIN_WIDTH};
use gloam_core::card::CardRef;
use gloam_core::run::Run;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, Paragraph};
use ratatui::Frame;

pub fn draw(app: &mut App, f: &mut Frame) {
    draw_screen(app, f);
    finish_frame(app, f);
}

fn draw_screen(app: &mut App, f: &mut Frame) {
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
    app.anchors.bounds = area;

    match screen {
        Screen::Combat => {
            let tip_ok = app
                .combat
                .as_ref()
                .is_some_and(|ui| app.tip_ready(ui.selected));
            if let Some(ui) = app.combat.as_ref() {
                combat::draw(
                    f,
                    body,
                    &app.run,
                    ui,
                    &mut app.hits,
                    &mut app.anchors,
                    &app.anim,
                    tip_ok,
                );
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

fn draw_top_bar(f: &mut Frame, area: Rect, app: &mut App) {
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
        Span::styled(format!("Deck {}", run.deck.len()), fg(theme::TEXT)),
        sep(),
        Span::styled("Relics ", fg(theme::DIM)),
    ];
    // Where the gold, deck and relics sit, for things that fly to them.
    let mut x = area.x;
    for span in &spans {
        let text = span.content.as_ref();
        let w = text.chars().count() as u16;
        let here = Rect::new(x, area.y, w, 1);
        if text.starts_with("Gold ") {
            app.anchors.gold = here;
        } else if text.starts_with("Deck ") {
            app.anchors.deck = here;
        } else if text.starts_with("Relics") {
            app.anchors.relics = here;
        }
        x += w;
    }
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

// ---- animation on top of a finished screen -----------------------------------

/// Add what the animator draws over the finished screen (cards and numbers
/// in motion) and run the wipe between screens.
fn finish_frame(app: &mut App, f: &mut Frame) {
    let area = f.area();
    if area.width < MIN_WIDTH || area.height < MIN_HEIGHT {
        app.prev_frame = None;
        return;
    }
    draw_motion(f, &app.anim, &app.anchors);

    let clean = f.buffer_mut().clone();
    let key = (app.mode as u8, app.screen());
    if app.last_key.is_some_and(|k| k != key) {
        if let Some(prev) = app.prev_frame.take() {
            app.anim.begin_transition(prev);
        }
    }
    app.last_key = Some(key);
    app.anim.apply_transition(f.buffer_mut());
    app.prev_frame = Some(clean);
}

fn draw_motion(f: &mut Frame, anim: &Anim, anchors: &Anchors) {
    if !anim.enabled() {
        return;
    }
    let bounds = f.area();
    let now = anim.now();
    for fl in anim.flights() {
        let p = fl.progress(now);
        let r = lerp_rect(anchors.resolve(fl.from), anchors.resolve(fl.to), p).intersection(bounds);
        if r.width < 4 || r.height < 3 {
            continue;
        }
        draw_flying_card(f, r, fl.card, fl.tint);
    }

    let mut seen: Vec<Anchor> = Vec::new();
    for (fl, life) in anim.floaters() {
        let (cx, y) = anchors.label_spot(fl.at);
        let stack = seen.iter().filter(|a| **a == fl.at).count() as u16;
        seen.push(fl.at);
        let w = fl.text.chars().count() as u16;
        let rise = (life * if fl.big { 2.0 } else { 3.0 }).round() as u16;
        let row = (y + stack).saturating_sub(rise);
        let color = if life > 0.6 {
            mix(fl.color, theme::DIM, (life - 0.6) / 0.4)
        } else {
            fl.color
        };
        let r = Rect::new(cx.saturating_sub(w / 2), row, w, 1).intersection(bounds);
        if r.width == 0 {
            continue;
        }
        let style = if fl.big {
            bold(color).add_modifier(Modifier::UNDERLINED)
        } else {
            bold(color)
        };
        f.render_widget(Paragraph::new(Line::styled(fl.text.clone(), style)), r);
    }
}

/// A card in the air: the real card when there is room for it, a little
/// labelled box while it is shrunk to a pile.
fn draw_flying_card(f: &mut Frame, r: Rect, card: CardRef, tint: Option<Color>) {
    use crate::widgets::{draw_card, plain_segments, CardLook, CARD_H, CARD_W};
    if r.width >= CARD_W && r.height >= CARD_H {
        draw_card(
            f,
            r,
            card,
            CardLook {
                selected: false,
                playable: true,
            },
            &plain_segments(card),
        );
        if let Some(c) = tint {
            let buf = f.buffer_mut();
            for x in r.x..r.right() {
                buf[(x, r.y)].set_fg(c);
                buf[(x, r.bottom() - 1)].set_fg(c);
            }
            for y in r.y..r.bottom() {
                buf[(r.x, y)].set_fg(c);
                buf[(r.right() - 1, y)].set_fg(c);
            }
        }
        return;
    }
    let def = card.def();
    let color = tint.unwrap_or_else(|| theme::kind_color(def.kind));
    f.render_widget(Clear, r);
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(bold(color));
    let inner = block.inner(r);
    f.render_widget(block, r);
    let name: String = def
        .display_name()
        .chars()
        .take(inner.width as usize)
        .collect();
    if inner.height > 0 {
        f.render_widget(
            Paragraph::new(Line::styled(name, bold(color))).centered(),
            Rect::new(inner.x, inner.y + inner.height / 2, inner.width, 1),
        );
    }
}
