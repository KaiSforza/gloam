//! Drawing. Each frame rebuilds the list of clickable regions as it draws,
//! so mouse input always matches what is on screen.

mod ancient;
mod ancient_look;
pub use ancient_look::PLANT_MS;
mod backdrop;
mod clip;
mod combat;
mod controls;
mod emblem;
mod grid;
mod hand;
mod history;
pub mod intro;
mod library;
pub use library::library_art_rect;
pub mod map;
mod menu;
mod new_run;
mod overlay;
mod picker;
mod quick_pool;
pub mod relics;
mod shop;
mod title;
mod upgrade;

use crate::anim::{Anchor, Anchors, Anim, lerp, lerp_rect, mix};
use crate::app::{App, ConfirmSel, Hit, HitRegion, HoverTarget, OPTION_ROWS};
use crate::icons;
use crate::theme::{self, bold, fg};
use crate::widgets::{
    TIP_W, TipSide, centered, draw_info_tooltip, end_turn_tooltip_lines, enemy_tooltip_lines,
    energy_tooltip_lines, incense_tooltip_lines, mush_tooltip_lines, pile_tooltip_lines,
    player_tooltip_lines, relic_tooltip_lines, wrap_text,
};
use crate::{MIN_HEIGHT, MIN_WIDTH};
use gloam_core::card::CardRef;
use gloam_core::run::{Run, RunMode};
use gloam_middle::options::{CONFIRM_CARDS, SCROLLING, SETTINGS, TOP_BAR};
use gloam_middle::session::{Mode, Screen};
use gloam_middle::text::PileKind;
use gloam_middle::text::enemy_label;
use gloam_middle::text::screens::too_small as screens;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, Paragraph};

pub fn draw(app: &mut App, f: &mut Frame) {
    draw_screen(app, f);
    let bar_h = top_bar_height(app, f.area());
    draw_version(
        f,
        app.session.screen(),
        bar_h,
        &app.session.run.seed.to_string(),
    );
    finish_frame(app, f);
    // Over the screen and its wipe, and not part of the frame the next wipe starts from.
    // The quit dialog, which is the one thing that still works, stays on top of it.
    let area = f.area();
    if area.width >= MIN_WIDTH && area.height >= MIN_HEIGHT && !app.confirm_quit {
        upgrade::draw(f, area, app);
    }
    if app.no_color {
        theme::strip_colors(f.buffer_mut());
    }
}

/// The version and commit, small and dim, in the top right just under the top bar
/// buttons, on every screen. Under it, grayed out, the run's seed (on the screens that
/// have a top bar, that is, in a run).
fn draw_version(f: &mut Frame, screen: Screen, bar_h: u16, seed: &str) {
    let area = f.area();
    if area.width < MIN_WIDTH || area.height < MIN_HEIGHT {
        return;
    }
    // The screens without a top bar have nothing in their first row.
    let bar = !matches!(
        screen,
        Screen::Title | Screen::NewRun | Screen::Library | Screen::History
    );
    let label = crate::version_label();
    let w = label.chars().count() as u16;
    // One column in from the edge, so a frame's corner there survives.
    let r = Rect::new(
        area.right().saturating_sub(w + 1),
        area.y + if bar { bar_h } else { 0 },
        w,
        1,
    );
    f.render_widget(Clear, r);
    f.render_widget(Paragraph::new(Line::styled(label, fg(theme::DIM))), r);
    if bar {
        let sw = seed.chars().count() as u16;
        let sr = Rect::new(area.right().saturating_sub(sw + 1), r.y + 1, sw, 1);
        f.render_widget(Clear, sr);
        f.render_widget(
            Paragraph::new(Line::styled(seed.to_string(), fg(theme::DIM))),
            sr,
        );
    }
}

fn draw_screen(app: &mut App, f: &mut Frame) {
    app.hits.clear();
    let area = f.area();
    app.too_small = area.width < MIN_WIDTH || area.height < MIN_HEIGHT;
    if app.too_small {
        draw_too_small(f, area, app.session.can_quit);
        if app.confirm_quit {
            draw_confirm(f, area, app);
        }
        return;
    }
    let screen = app.session.screen();
    if matches!(
        screen,
        Screen::Title | Screen::NewRun | Screen::Library | Screen::History
    ) {
        match screen {
            Screen::Title => title::draw(f, area, app),
            Screen::NewRun => new_run::draw(f, area, app),
            Screen::Library => library::draw(f, area, app),
            _ => history::draw(f, area, app),
        }
        draw_notice(f, area, app);
        if app.options.is_some() {
            draw_options(f, area, app);
        }
        if app.session.ui.confirm_new {
            title::draw_confirm_new(f, area, app);
        }
        return;
    }
    let bar_h = top_bar_height(app, area);
    let [top, body] = Layout::vertical([Constraint::Length(bar_h), Constraint::Min(0)]).areas(area);
    backdrop::draw(
        f,
        body,
        app.session.run.act,
        app.anim.enabled().then_some(app.clock),
    );
    draw_top_bar(f, top, app);
    app.anchors.bounds = area;

    match screen {
        Screen::Combat => {
            let tip_ok = app
                .session
                .combat
                .as_ref()
                .is_some_and(|ui| app.tip_ready(ui.selected));
            if let Some(ui) = app.session.combat.as_ref() {
                combat::draw(
                    f,
                    body,
                    &app.session.run,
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
    match app.session.ui.viewer.open {
        Some(crate::app::Overlay::Map) => map::draw_overlay(f, body, app),
        Some(crate::app::Overlay::Log) => overlay::draw_log(f, body, app),
        Some(crate::app::Overlay::Relics) => relics::draw(f, body, app),
        Some(which) => overlay::draw(f, body, app, which),
        None => {}
    }
    draw_hover(f, app);
    if app.incense_menu.is_some() {
        draw_incense_menu(f, area, app);
    }
    if app.options.is_some() {
        draw_options(f, area, app);
    }
    if app.confirm_quit {
        draw_confirm(f, area, app);
    }
}

/// A one-line message along the bottom of `body`.
fn draw_notice(f: &mut Frame, body: Rect, app: &App) {
    if let Some(notice) = &app.session.notice {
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
        .title(Line::styled(
            if app.session.can_quit {
                " Quit? "
            } else {
                " Menu? "
            },
            bold(theme::TEXT),
        ));
    let inner = block.inner(r);
    f.render_widget(block, r);
    let q = app.session.quit_dialog();
    f.render_widget(
        Paragraph::new(vec![
            Line::raw(""),
            Line::styled(q.question, bold(theme::TEXT)),
            Line::styled(q.saved, fg(theme::DIM)),
            Line::styled(q.menu, fg(theme::DIM)),
        ])
        .centered(),
        Rect::new(inner.x, inner.y, inner.width, inner.height.min(4)),
    );

    let (bw, bh, gap) = (16u16, 3u16, 3u16);
    // Without Quit (a web page cannot close itself) there is only the menu, or stay.
    let mut buttons = vec![
        ("Menu (m)", Hit::ConfirmMenu, ConfirmSel::Menu),
        ("No (n)", Hit::ConfirmNo, ConfirmSel::No),
    ];
    if q.can_quit {
        buttons.insert(0, ("Yes (y)", Hit::ConfirmYes, ConfirmSel::Yes));
    }
    let total = bw * buttons.len() as u16 + gap * (buttons.len() as u16 - 1);
    let x0 = inner.x + inner.width.saturating_sub(total) / 2;
    let y = inner.bottom().saturating_sub(bh + 1).max(inner.y);
    for (i, (label, hit, sel)) in buttons.into_iter().enumerate() {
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

fn draw_too_small(f: &mut Frame, area: Rect, can_quit: bool) {
    let text = vec![
        Line::styled(screens::HEADING, bold(theme::BAD)),
        Line::raw(screens::needed(
            MIN_WIDTH,
            MIN_HEIGHT,
            area.width,
            area.height,
        )),
        Line::styled(screens::advice(can_quit), fg(theme::DIM)),
    ];
    let r = centered(area, 44, 3);
    f.render_widget(Clear, r);
    f.render_widget(Paragraph::new(text).centered(), r);
}

/// How tall the top bar is: two rows with the Top bar option on Large, when the screen has a
/// row to spare over the minimum (so Large never makes a screen too small); else one.
pub fn top_bar_height(app: &App, area: Rect) -> u16 {
    if app.session.options.large_bar() && area.height > MIN_HEIGHT {
        2
    } else {
        1
    }
}

fn draw_top_bar(f: &mut Frame, area: Rect, app: &mut App) {
    let held = app.incense_held();
    let mut hits: Vec<HitRegion> = Vec::new();
    let run: &Run = &app.session.run;
    let floor = app.session.floor_shown();
    // Large: the buttons fill both rows on a background of their own, and the icons sit a
    // cell further apart, so each is a target a finger can find.
    let large = area.height > 1;
    // The words sit on the bar's last row, next to the screen; the spare row is above them.
    let text_row = Rect::new(area.x, area.bottom().saturating_sub(1), area.width, 1);
    let icon_w: u16 = if large { 3 } else { 2 };
    let icon = |glyph: char| format!("{glyph}{}", " ".repeat(icon_w as usize - 1));
    let button = |style: Style| {
        if large && style.bg.is_none() {
            style.bg(theme::BAR_BUTTON)
        } else {
            style
        }
    };
    // In a fight, the fight's HP (as the animation has got to it): the run only learns
    // it when the fight is over.
    let hp = match (app.session.screen(), app.session.combat.as_ref()) {
        (Screen::Combat, Some(ui)) => app
            .anim
            .hp(gloam_core::event::Combatant::Player, ui.combat.player.hp),
        _ => run.hp,
    };
    let sep = || Span::styled("  │  ", fg(theme::DIM));
    let mut spans = vec![Span::styled(" GLOAM", bold(theme::ACCENT)), sep()];
    // The incense slots: the icon of what is held, or a gray dashed circle for a free one.
    let mut slot_x = area.x
        + spans
            .iter()
            .map(|s| s.content.chars().count() as u16)
            .sum::<u16>();
    for (slot, held) in held.iter().enumerate() {
        match held {
            Some(id) => {
                // Outside a fight, an incense that works only in one is dimmed (it can
                // still be clicked, to discard it).
                let color = if app.session.combat.is_none() && !id.usable_out_of_combat() {
                    theme::DIM
                } else {
                    theme::incense_color(*id)
                };
                spans.push(Span::styled(icon(icons::incense(*id)), bold(color)));
                hits.push(HitRegion {
                    rect: Rect::new(slot_x, area.y, icon_w, area.height),
                    hit: Hit::Incense(slot),
                });
            }
            None => spans.push(Span::styled(icon('◌'), fg(theme::DIM))),
        }
        slot_x += icon_w;
    }
    spans.extend([
        sep(),
        Span::raw(format!(
            "Act {}  Floor {floor}/{}",
            run.act,
            run.map.floor_count()
        )),
    ]);
    // What kind of room you are in, as its map icon.
    if let Some(p) = run.position {
        let kind = run.map.node(p).kind;
        spans.push(Span::styled(
            format!("  {}", icons::room(kind)),
            bold(map::kind_color(kind)),
        ));
    }
    // In a fight, which turn it is.
    if let (Screen::Combat, Some(ui)) = (app.session.screen(), app.session.combat.as_ref()) {
        spans.push(Span::styled(
            format!("  Turn {}", ui.combat.turn),
            fg(theme::TEXT),
        ));
    }
    spans.extend([
        sep(),
        Span::styled(format!("HP {hp}/{}", run.max_hp), fg(theme::HP)),
        sep(),
    ]);
    // Gold is not given or used in Quick Play.
    if run.mode != RunMode::Quick {
        spans.extend([
            Span::styled(format!("Gold {}", run.gold), fg(theme::GOLD)),
            sep(),
        ]);
    }
    spans.push(Span::styled("Relics ", fg(theme::DIM)));
    // Where the gold, deck and relics sit, for things that fly to them.
    let mut x = area.x;
    for span in &spans {
        let text = span.content.as_ref();
        let w = text.chars().count() as u16;
        let here = Rect::new(x, text_row.y, w, 1);
        if text.starts_with("Gold ") {
            app.anchors.gold = here;
        } else if text.starts_with("Relics") {
            app.anchors.relics = here;
            // The word opens the relics window, like the icons after it.
            app.hits.push(HitRegion {
                rect: Rect::new(x, area.y, w, area.height),
                hit: Hit::RelicsLabel,
            });
        }
        x += w;
    }
    // One icon per relic; the mouse resting on one says what it does.
    let mut relic_x = x;
    for (i, r) in run.relics.iter().enumerate() {
        spans.push(Span::styled(icon(icons::relic(*r)), fg(theme::ACCENT)));
        app.hits.push(HitRegion {
            rect: Rect::new(relic_x, area.y, icon_w, area.height),
            hit: Hit::Relic(i),
        });
        relic_x += icon_w;
    }
    f.render_widget(Paragraph::new(Line::from(spans)), text_row);
    app.hits.extend(hits);

    // The deck count and the options gear, at the right edge.
    let gear = format!(" {} ", icons::GEAR);
    let deck = format!(" {} Deck {} ", icons::DECK, run.deck.len());
    let gear_w = gear.chars().count() as u16;
    let deck_w = deck.chars().count() as u16;
    let h = area.height;
    let gear_rect = Rect::new(area.right().saturating_sub(gear_w), area.y, gear_w, h);
    let deck_rect = Rect::new(gear_rect.x.saturating_sub(deck_w + 1), area.y, deck_w, h);
    let map = format!(" {} Map ", icons::MAP);
    let map_w = map.chars().count() as u16;
    let map_rect = Rect::new(deck_rect.x.saturating_sub(map_w + 1), area.y, map_w, h);
    let map_style = if app.session.ui.viewer.open == Some(crate::app::Overlay::Map) {
        Style::new().fg(Color::Black).bg(theme::SELECT)
    } else {
        fg(theme::TEXT)
    };
    let draw_button = |f: &mut Frame, rect: Rect, label: String, style: Style| {
        let style = button(style);
        // The label on the last row, like the words beside it.
        let mut lines = vec![Line::raw(""); rect.height.saturating_sub(1) as usize];
        lines.push(Line::styled(label, style));
        f.render_widget(
            Paragraph::new(lines).style(Style::new().bg(style.bg.unwrap_or_default())),
            rect,
        );
    };
    draw_button(f, map_rect, map, map_style);
    // The leftmost of the buttons.
    let mut bar_left = map_rect.x;
    // The combat log, in a fight, beside the map.
    if app.session.combat.is_some() && app.session.screen() == Screen::Combat {
        let log = format!(" {} Log ", icons::LOG);
        let log_w = log.chars().count() as u16;
        let log_rect = Rect::new(map_rect.x.saturating_sub(log_w + 1), area.y, log_w, h);
        bar_left = log_rect.x;
        let log_style = if app.session.ui.viewer.open == Some(crate::app::Overlay::Log) {
            Style::new().fg(Color::Black).bg(theme::SELECT)
        } else {
            fg(theme::TEXT)
        };
        draw_button(f, log_rect, log, log_style);
        app.hits.push(HitRegion {
            rect: log_rect,
            hit: Hit::Log,
        });
    }
    app.hits.push(HitRegion {
        rect: map_rect,
        hit: Hit::MapButton,
    });
    // Cancel, left of the buttons, whenever there is something to back out of: what Esc
    // and a right click do, for a screen with neither.
    if app.can_cancel() {
        let label = " Cancel ";
        let w = label.chars().count() as u16;
        let cancel_rect = Rect::new(bar_left.saturating_sub(w + 1), area.y, w, h);
        draw_button(
            f,
            cancel_rect,
            label.to_string(),
            Style::new()
                .fg(Color::Black)
                .bg(theme::BAD)
                .add_modifier(Modifier::BOLD),
        );
        app.hits.push(HitRegion {
            rect: cancel_rect,
            hit: Hit::Cancel,
        });
    }
    let gear_style = if app.options.is_some() {
        Style::new().fg(Color::Black).bg(theme::SELECT)
    } else {
        bold(theme::ACCENT)
    };
    draw_button(f, deck_rect, deck, fg(theme::TEXT));
    draw_button(f, gear_rect, gear, gear_style);
    app.anchors.deck = Rect::new(deck_rect.x, text_row.y, deck_rect.width, 1);
    app.hits.push(HitRegion {
        rect: deck_rect,
        hit: Hit::Deck,
    });
    app.hits.push(HitRegion {
        rect: gear_rect,
        hit: Hit::Options,
    });
}

/// What the enemy or relic under a resting mouse says about itself.
fn draw_hover(f: &mut Frame, app: &App) {
    let Some(target) = app.hover_ready() else {
        return;
    };
    let bar_h = top_bar_height(app, f.area());
    let bounds = Rect::new(
        0,
        bar_h,
        f.area().width,
        f.area().height.saturating_sub(bar_h),
    );
    let width = (TIP_W - 4) as usize;
    match target {
        HoverTarget::Player => {
            let Some(ui) = app.session.combat.as_ref() else {
                return;
            };
            draw_info_tooltip(
                f,
                bounds,
                app.anchors.player,
                TipSide::Beside,
                app.session.run.character.name(),
                theme::ACCENT,
                player_tooltip_lines(&ui.combat, width),
            );
        }
        HoverTarget::Mush => {
            let Some(mush) = app.session.combat.as_ref().and_then(|ui| ui.combat.mush()) else {
                return;
            };
            let Some(anchor) = app.hits.iter().find(|h| h.hit == Hit::Mush).map(|h| h.rect) else {
                return;
            };
            draw_info_tooltip(
                f,
                bounds,
                anchor,
                TipSide::Beside,
                "Mush",
                theme::GOOD,
                mush_tooltip_lines(mush, width),
            );
        }
        HoverTarget::Enemy(i) => {
            let (Some(ui), Some(snap)) = (app.session.combat.as_ref(), app.anchors.enemies.get(i))
            else {
                return;
            };
            if i >= ui.combat.enemies.len() {
                return;
            }
            draw_info_tooltip(
                f,
                bounds,
                snap.rect,
                TipSide::Beside,
                &enemy_label(&ui.combat, i),
                theme::ATTACK,
                enemy_tooltip_lines(&ui.combat, i, width),
            );
        }
        HoverTarget::Energy | HoverTarget::Pile(_) | HoverTarget::EndTurn => {
            let Some(ui) = app.session.combat.as_ref() else {
                return;
            };
            let c = &ui.combat;
            let (hit, title, color, lines) = match target {
                HoverTarget::Energy => (
                    Hit::Energy,
                    "Energy".to_string(),
                    theme::ENERGY,
                    energy_tooltip_lines(c, width),
                ),
                HoverTarget::EndTurn => (
                    Hit::EndTurn,
                    "End Turn".to_string(),
                    theme::ACCENT,
                    end_turn_tooltip_lines(c, width),
                ),
                HoverTarget::Pile(kind) => {
                    let name = kind.title();
                    let count = match kind {
                        PileKind::Draw => c.draw.len(),
                        PileKind::Discard => c.discard.len(),
                        PileKind::Exhaust => c.exhaust.len(),
                    };
                    (
                        Hit::Pile(kind),
                        name.to_string(),
                        theme::TEXT,
                        pile_tooltip_lines(kind, count, width),
                    )
                }
                _ => return,
            };
            let Some(anchor) = app.hits.iter().find(|h| h.hit == hit).map(|h| h.rect) else {
                return;
            };
            draw_info_tooltip(f, bounds, anchor, TipSide::Above, &title, color, lines);
        }
        HoverTarget::Incense(i) => {
            let Some(id) = app.incense_held().get(i).copied().flatten() else {
                return;
            };
            let Some(anchor) = app
                .hits
                .iter()
                .find(|h| h.hit == Hit::Incense(i))
                .map(|h| h.rect)
            else {
                return;
            };
            draw_info_tooltip(
                f,
                bounds,
                anchor,
                TipSide::Below,
                &format!("{} {}", icons::incense(id), id.name()),
                theme::incense_color(id),
                incense_tooltip_lines(id, width),
            );
        }
        HoverTarget::Relic(i) => {
            let Some(relic) = app.session.run.relics.get(i).copied() else {
                return;
            };
            let Some(anchor) = app
                .hits
                .iter()
                .find(|h| h.hit == Hit::Relic(i))
                .map(|h| h.rect)
            else {
                return;
            };
            draw_info_tooltip(
                f,
                bounds,
                anchor,
                TipSide::Below,
                &format!("{} {}", icons::relic(relic), relic.name()),
                theme::ACCENT,
                relic_tooltip_lines(relic, width),
            );
        }
    }
}

/// How wide the incense menu is.
const MENU_W: u16 = 34;

/// The menu over one incense: what it does, then burn or throw it, discard it, or go back. It
/// hangs under the incense in the top bar.
fn draw_incense_menu(f: &mut Frame, area: Rect, app: &mut App) {
    let Some(menu) = app.incense_menu else {
        return;
    };
    let Some(id) = app.incense_held().get(menu.slot).copied().flatten() else {
        return;
    };
    let rows = app.incense_rows(menu.slot);
    // A small menu hanging under its incense in the top bar, not in the middle of the screen.
    let w: u16 = MENU_W;
    let text = wrap_text(id.description(), (w - 4) as usize);
    let h = (text.len() + rows.len() + 4) as u16;
    let anchor = app
        .hits
        .iter()
        .find(|hit| hit.hit == Hit::Incense(menu.slot))
        .map_or(Rect::new(area.x, area.y, 2, 1), |hit| hit.rect);
    let x = anchor.x.min(area.right().saturating_sub(w));
    let y = (anchor.bottom()).min(area.bottom().saturating_sub(h));
    let r = Rect::new(x, y, w.min(area.width), h.min(area.height));
    f.render_widget(Clear, r);
    let color = theme::incense_color(id);
    let block = Block::bordered()
        .border_type(BorderType::Double)
        .border_style(bold(theme::SELECT))
        .title(Line::from(vec![
            Span::styled(format!(" {} ", icons::incense(id)), bold(color)),
            Span::styled(format!("{} ", id.name()), bold(theme::TEXT)),
        ]));
    let inner = block.inner(r);
    f.render_widget(block, r);
    let mut y = inner.y;
    for line in &text {
        f.render_widget(
            Paragraph::new(Line::styled(line.clone(), fg(theme::TEXT))),
            Rect::new(inner.x + 1, y, inner.width.saturating_sub(2), 1),
        );
        y += 1;
    }
    y += 1;
    for (i, (_, label, enabled)) in rows.iter().enumerate() {
        let rect = Rect::new(inner.x, y, inner.width, 1);
        let style = if i == menu.sel {
            Style::new()
                .fg(Color::Black)
                .bg(if *enabled { theme::SELECT } else { theme::DIM })
                .add_modifier(Modifier::BOLD)
        } else if *enabled {
            fg(theme::TEXT)
        } else {
            fg(theme::DIM)
        };
        f.render_widget(
            Paragraph::new(Line::styled(format!(" {label}"), style)),
            rect,
        );
        app.hits.push(HitRegion {
            rect,
            hit: Hit::IncenseRow(i),
        });
        y += 1;
    }
}

/// The options menu, opened with the gear or `o`.
fn draw_options(f: &mut Frame, area: Rect, app: &mut App) {
    let sel = app.options.unwrap_or(0);
    // The main menu has just the settings; a run adds leaving it saved for the menu, and quitting.
    let shown = app.option_rows();
    // In a fight the menu also lists the keys, which are no longer written on the screen.
    let keys = if app.session.combat.is_some() {
        combat::key_lines(app.session.can_quit)
    } else {
        Vec::new()
    };
    let key_rows = if keys.is_empty() {
        0
    } else {
        keys.len() as u16 + 2
    };
    let r = centered(area, 46, shown as u16 * 2 + 5 + key_rows);
    f.render_widget(Clear, r);
    let block = Block::bordered()
        .border_type(BorderType::Double)
        .border_style(bold(theme::SELECT))
        .title(Line::styled(
            format!(
                " {} {} ",
                icons::GEAR,
                if app.session.mode == Mode::Run {
                    "Options"
                } else {
                    "Settings"
                }
            ),
            bold(theme::TEXT),
        ));
    let inner = block.inner(r);
    f.render_widget(block, r);
    let rows: [(&str, String); OPTION_ROWS] = [
        ("Animations", format!("◂ {} ▸", app.anim.speed().name())),
        ("Tooltip delay", format!("◂ {} ▸", app.tip_delay.name())),
        (
            SETTINGS[CONFIRM_CARDS].name,
            format!("◂ {} ▸", app.session.options.value(CONFIRM_CARDS)),
        ),
        (
            SETTINGS[SCROLLING].name,
            format!("◂ {} ▸", app.session.options.value(SCROLLING)),
        ),
        (
            SETTINGS[TOP_BAR].name,
            format!("◂ {} ▸", app.session.options.value(TOP_BAR)),
        ),
        ("Main menu", String::new()),
        ("Quit game", String::new()),
    ];
    for (i, (label, value)) in rows.iter().enumerate().take(shown) {
        let rect = Rect::new(inner.x + 1, inner.y + 1 + i as u16 * 2, inner.width - 2, 1);
        let style = if i == sel {
            Style::new()
                .fg(Color::Black)
                .bg(theme::SELECT)
                .add_modifier(Modifier::BOLD)
        } else {
            fg(theme::TEXT)
        };
        let pad =
            (rect.width as usize).saturating_sub(label.chars().count() + value.chars().count() + 2);
        f.render_widget(
            Paragraph::new(Line::styled(
                format!(" {label}{}{value} ", " ".repeat(pad)),
                style,
            )),
            rect,
        );
        app.hits.push(HitRegion {
            rect,
            hit: Hit::OptRow(i),
        });
    }
    if !keys.is_empty() {
        let top = inner.y + 1 + shown as u16 * 2;
        f.render_widget(
            Paragraph::new(Line::styled("Keys", bold(theme::TEXT))),
            Rect::new(inner.x + 2, top, inner.width.saturating_sub(4), 1),
        );
        for (i, (key, does)) in keys.iter().enumerate() {
            f.render_widget(
                Paragraph::new(Line::from(vec![
                    Span::styled(format!("{key:<10}"), bold(theme::KEYWORD)),
                    Span::styled(*does, fg(theme::DIM)),
                ])),
                Rect::new(
                    inner.x + 2,
                    top + 1 + i as u16,
                    inner.width.saturating_sub(4),
                    1,
                ),
            );
        }
    }
    f.render_widget(
        Paragraph::new(Line::styled(
            "↑↓ choose   ←→ or Enter change   Esc closes",
            fg(theme::DIM),
        ))
        .centered(),
        Rect::new(inner.x, inner.bottom().saturating_sub(1), inner.width, 1),
    );
}

/// Title for the card-removal picker.
pub(crate) use gloam_middle::session::pick_title;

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
    let key = (app.session.mode as u8, app.session.screen());
    if app.last_key.is_some_and(|k| k != key)
        && let Some(prev) = app.prev_frame.take()
    {
        // Going into a run from the menus plays the bog; any other change of screen wipes.
        let into_run = key.0 == Mode::Run as u8 && app.last_key.is_some_and(|k| k.0 != key.0);
        if into_run {
            app.anim.begin_intro(prev);
        } else {
            app.anim.begin_transition(prev);
        }
    }
    app.last_key = Some(key);
    app.anim.apply_intro(f.buffer_mut(), app.clock);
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
        if fl.to == Anchor::ExhaustPile {
            draw_exhaust(
                f,
                anchors.resolve(fl.from),
                anchors.exhaust_pile,
                fl.card,
                fl.exhaust_progress(now),
            );
            continue;
        }
        let p = fl.progress(now);
        let whole = lerp_rect(anchors.resolve(fl.from), anchors.resolve(fl.to), p);
        let r = whole.intersection(bounds);
        if r.width < 4 || r.height < 3 {
            continue;
        }
        draw_flying_card(f, whole, fl.card, fl.tint);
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

fn draw_exhaust(f: &mut Frame, source: Rect, pile: Rect, card: CardRef, life: f32) {
    if life >= 1.0 || pile.is_empty() {
        return;
    }
    let bounds = f.area();
    let r = source.intersection(bounds);
    // Let the ember edge read first, then erode the card from right to left.
    let crumble = ((life - 0.10) / 0.25).clamp(0.0, 1.0);
    if crumble < 1.0 && r.width >= 4 && r.height >= 3 {
        let mut revealed = Vec::new();
        for point in r.positions() {
            // Vary the edge by row so it breaks apart rather than wiping in a straight line.
            let edge = r.width as f32 * (1.0 - crumble);
            let ragged = 2.0 * crumble * (point.y % 3) as f32;
            if (point.x - r.x) as f32 + ragged >= edge {
                revealed.push((point, f.buffer_mut()[point].clone()));
            }
        }
        draw_flying_card(f, source, card, Some(theme::STATUS));
        for (point, cell) in revealed {
            f.buffer_mut()[point] = cell;
        }
    }

    const FLECKS: [(f32, f32, f32); 9] = [
        (0.80, 0.15, 0.10),
        (0.75, 0.55, 0.12),
        (0.90, 0.80, 0.14),
        (0.50, 0.35, 0.16),
        (0.60, 0.70, 0.18),
        (0.40, 0.10, 0.20),
        (0.30, 0.87, 0.22),
        (0.20, 0.45, 0.24),
        (0.10, 0.65, 0.26),
    ];
    let target_x = (pile.x + pile.width / 2) as f32;
    let target_y = (pile.y + 1) as f32;
    for (dx, dy, delay) in FLECKS {
        if life < delay {
            continue;
        }
        let t = (life - delay) / (1.0 - delay);
        let x = lerp(source.x as f32 + source.width as f32 * dx, target_x, t);
        let lift = 4.0 * t * (1.0 - t) * (1.0 + 3.0 * dy);
        let y = lerp(source.y as f32 + source.height as f32 * dy, target_y, t) - lift;
        if y < bounds.y as f32 {
            continue;
        }
        let glyph = if t < 0.3 {
            "▒"
        } else if t < 0.65 {
            "░"
        } else {
            "·"
        };
        let color = mix(theme::STATUS, theme::DIM, t);
        if let Some(cell) = f
            .buffer_mut()
            .cell_mut((x.round() as u16, y.round() as u16))
        {
            cell.set_symbol(glyph).set_fg(color);
        }
    }
}

/// A card in the air: the real card when there is room for it, a little
/// labelled box while it is shrunk to a pile.
fn draw_flying_card(f: &mut Frame, area: Rect, card: CardRef, tint: Option<Color>) {
    use crate::widgets::{CARD_H, CARD_W, CardLook, plain_segments, render_card};
    // `area` is the card's whole rect, which may run off the screen (a card going into or
    // out of the lowered hand). The part that is on the screen is `r`.
    let r = area.intersection(f.area());
    if area.width >= CARD_W && area.height >= CARD_H {
        // Draw it whole and show the part that fits, so the edge of the window cuts it
        // instead of squashing it.
        let whole = Rect::new(0, 0, area.width, area.height);
        let mut scratch = ratatui::buffer::Buffer::empty(whole);
        render_card(
            &mut scratch,
            whole,
            card,
            CardLook {
                selected: false,
                playable: true,
            },
            &plain_segments(card),
            None,
        );
        if let Some(c) = tint {
            for x in whole.x..whole.right() {
                scratch[(x, whole.y)].set_fg(c);
                scratch[(x, whole.bottom() - 1)].set_fg(c);
            }
            for y in whole.y..whole.bottom() {
                scratch[(whole.x, y)].set_fg(c);
                scratch[(whole.right() - 1, y)].set_fg(c);
            }
        }
        hand::blit(f.buffer_mut(), &scratch, area.x, area.y, area.height);
        return;
    }
    let def = card.def();
    let color = tint.unwrap_or_else(|| theme::kind_color(def.kind));
    f.render_widget(Clear, r);
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(bold(tint.unwrap_or_else(|| theme::card_border(card.id))));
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
