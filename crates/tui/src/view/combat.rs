//! The combat screen: enemies on top, you on the left, your hand below.

use crate::anim::{dissolve as dissolve_art, Anchors, Anim, EnemySnap, SlotView};
use crate::app::{Hit, HitRegion};
use crate::combat_ui::{enemy_label, CombatUi};
use crate::icons;
use crate::theme::{self, bold, fg};
use crate::widgets::{
    art_lines, bar, centered, draw_card, draw_card_tooltip, enemy_art, orbs, status_lines,
    CardLook, TipSide, CARD_H, CARD_W, PLAYER_ART,
};
use gloam_core::card::CardRef;
use gloam_core::combat::{Combat, Phase};
use gloam_core::enemy::{EnemyKind, EnemyMove};
use gloam_core::event::Combatant;
use gloam_core::rewards::RoomKind;
use gloam_core::run::Run;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, Padding, Paragraph};
use ratatui::Frame;

const PANEL_W: u16 = 30;
const PANEL_H: u16 = 16;
const BUTTON_W: u16 = 24;
const BUTTON_H: u16 = 3;

#[allow(clippy::too_many_arguments)]
pub fn draw(
    f: &mut Frame,
    area: Rect,
    run: &Run,
    ui: &CombatUi,
    hits: &mut Vec<HitRegion>,
    anchors: &mut Anchors,
    anim: &Anim,
    tip_ok: bool,
) {
    let [stage, log, hand, bottom] = Layout::vertical([
        Constraint::Min(PANEL_H),
        Constraint::Length(3),
        Constraint::Length(CARD_H + 1),
        Constraint::Length(BUTTON_H + 1),
    ])
    .areas(area);

    anchors.bounds = f.area();
    anchors.hand_area = hand;
    anchors.center = stage;

    draw_stage(f, stage, ui, hits, anchors, anim);
    draw_log(f, log, ui);
    draw_hand(f, hand, ui, hits, anchors, anim, tip_ok);
    draw_bottom(f, bottom, ui, hits, anchors);

    // The result banner waits until the fight has finished playing out.
    if ui.is_over() && !anim.busy() {
        draw_banner(f, stage, run, ui, hits);
    }
}

// ---- stage ---------------------------------------------------------------

/// `rect` moved `dx` columns sideways, kept on the screen.
fn nudged(rect: Rect, dx: i16, bounds: Rect) -> Rect {
    let x = (rect.x as i32 + dx as i32).clamp(
        bounds.x as i32,
        (bounds.right().saturating_sub(rect.width)) as i32,
    );
    Rect::new(x as u16, rect.y, rect.width, rect.height)
}

fn draw_stage(
    f: &mut Frame,
    area: Rect,
    ui: &CombatUi,
    hits: &mut Vec<HitRegion>,
    anchors: &mut Anchors,
    anim: &Anim,
) {
    let c = &ui.combat;
    let y = area.y + (area.height.saturating_sub(PANEL_H)) / 2;
    let bounds = f.area();

    let player_rect = Rect::new(area.x + 2, y, PANEL_W, PANEL_H);
    anchors.player = player_rect;
    hits.push(HitRegion {
        rect: player_rect,
        hit: Hit::Player,
    });
    let who = Combatant::Player;
    draw_player(
        f,
        nudged(player_rect, anim.nudge(who), bounds),
        c,
        anim.hp(who, c.player.hp),
        anim.energy(c.player.energy),
        anim.flash(who),
    );

    let n = c.enemies.len() as u16;
    // Four enemies need slimmer panels to fit beside you.
    let (ew, gap) = if n > 3 { (28, 1) } else { (PANEL_W, 2) };
    let total = n * ew + n.saturating_sub(1) * gap;
    let left = area.x + 2 + PANEL_W + 2;
    let space = area.right().saturating_sub(left);
    let start = left + space.saturating_sub(total) / 2;
    anchors.enemies.clear();
    for i in 0..c.enemies.len() {
        let rect = Rect::new(start + i as u16 * (ew + gap), y, ew, PANEL_H);
        let targeted = ui.targeting.is_some_and(|t| t.cursor == i);
        let who = Combatant::Enemy(i);
        let view = anim.slot(i);
        let intent = anim.intent(i, c.enemies[i].intent);
        let shown_kind = match view {
            SlotView::Ghost { kind, .. } => kind,
            _ => c.enemies[i].kind,
        };
        anchors.enemies.push(EnemySnap {
            rect,
            kind: shown_kind,
            intent,
        });
        draw_enemy(
            f,
            nudged(rect, anim.nudge(who), bounds),
            EnemyView {
                combat: c,
                index: i,
                slot: view,
                hp: anim.hp(who, c.enemies[i].hp),
                intent,
                flash: anim.flash(who),
                targeted,
                targeting: ui.targeting.is_some(),
                preview: ui.target_preview(i),
            },
        );
        if c.enemies[i].is_alive() && view == SlotView::Normal {
            hits.push(HitRegion {
                rect,
                hit: Hit::Enemy(i),
            });
        }
    }
}

fn panel_block(title: String, border: Style) -> Block<'static> {
    Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(border)
        .padding(Padding::horizontal(1))
        .title(Line::styled(format!(" {title} "), bold(theme::TEXT)))
}

fn hp_line(hp: i32, max: i32, width: usize) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!("HP {hp}/{max} "), bold(theme::HP)),
        Span::styled(bar(hp, max, width), fg(theme::HP)),
    ])
}

fn draw_player(f: &mut Frame, rect: Rect, c: &Combat, hp: i32, energy: i32, flash: Option<Color>) {
    let p = &c.player;
    let max = c.energy_per_turn();
    let border = match flash {
        Some(color) => bold(color),
        None => fg(theme::ACCENT),
    };
    let block = panel_block("The Haunter".to_string(), border);
    let inner = block.inner(rect);
    f.render_widget(block, rect);

    let status = status_lines(&p.statuses, inner.width);
    let mut lines = vec![Line::raw(""), Line::raw("")];
    lines.extend(art_lines(&PLAYER_ART, theme::TEXT, theme::GOOD));
    // A crowd of statuses gives up the spacer to fit.
    if status.len() < 3 {
        lines.push(Line::raw(""));
    }
    lines.push(hp_line(hp, p.max_hp, 10));
    lines.push(if p.block > 0 {
        Line::styled(format!("Block {}", p.block), bold(theme::BLOCK))
    } else {
        Line::raw("")
    });
    lines.extend(status.into_iter().take(3));
    lines.push(Line::from(vec![
        Span::styled("Energy ", fg(theme::DIM)),
        Span::styled(format!("{energy}/{max} "), fg(theme::ENERGY)),
        Span::styled(orbs(energy, max), bold(theme::ENERGY)),
    ]));
    f.render_widget(Paragraph::new(lines), inner);
}

fn intent_line(c: &Combat, i: usize, mv: EnemyMove) -> Line<'static> {
    let intent = c.intent_for(i, mv);
    let mut parts: Vec<Span<'static>> = Vec::new();
    let mut push = |text: String, color| {
        if !parts.is_empty() {
            parts.push(Span::styled(" + ", fg(theme::DIM)));
        }
        parts.push(Span::styled(text, bold(color)));
    };
    if let Some((d, hits)) = intent.attack {
        let text = if hits > 1 {
            format!("Attack {d}x{hits}")
        } else {
            format!("Attack {d}")
        };
        push(text, theme::ATTACK);
    }
    if intent.block {
        push("Defend".to_string(), theme::BLOCK);
    }
    if intent.debuff {
        push("Debuff".to_string(), theme::POWER);
    }
    if intent.buff {
        push("Buff".to_string(), theme::GOOD);
    }
    if intent.steal {
        push("Steal".to_string(), theme::POWER);
    }
    if intent.summon {
        push("Summon".to_string(), theme::POWER);
    }
    Line::from(parts)
}

/// "Takes 9" (or "Takes 4x3"), green if the hit is stronger than printed and
/// red if weaker.
fn preview_line(shown: i32, printed: i32, hits: u32) -> Line<'static> {
    let color = if shown > printed {
        theme::GOOD
    } else if shown < printed {
        theme::BAD
    } else {
        theme::TEXT
    };
    let amount = if hits > 1 {
        format!("{shown}x{hits}")
    } else {
        shown.to_string()
    };
    Line::from(vec![
        Span::styled("Takes ", fg(theme::DIM)),
        Span::styled(amount, bold(color)),
    ])
}

/// Everything drawing an enemy panel needs.
struct EnemyView<'a> {
    combat: &'a Combat,
    index: usize,
    /// What the animator says this slot looks like right now.
    slot: SlotView,
    /// HP as it should be shown (it drains smoothly).
    hp: i32,
    intent: EnemyMove,
    flash: Option<Color>,
    targeted: bool,
    targeting: bool,
    preview: Option<(i32, i32, u32)>,
}

/// Art with part of it crumbled away (or none, when `dissolve` is 0).
fn crumbled_art(kind: EnemyKind, dissolve: f32) -> Vec<Line<'static>> {
    let art = enemy_art(kind);
    if dissolve <= 0.0 {
        return art_lines(&art, theme::TEXT, theme::ATTACK);
    }
    let lines = dissolve_art(&art, dissolve);
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    art_lines(&refs, theme::TEXT, theme::ATTACK)
}

fn draw_enemy(f: &mut Frame, rect: Rect, v: EnemyView) {
    let c = v.combat;
    let i = v.index;
    let e = &c.enemies[i];
    let label = enemy_label(c, i);

    match v.slot {
        SlotView::Ghost { kind, dissolve } => {
            // The enemy that is leaving, crumbling away.
            let border = match v.flash {
                Some(color) => bold(color),
                None => fg(theme::ATTACK),
            };
            let block = panel_block(kind.name().to_string(), border);
            let inner = block.inner(rect);
            f.render_widget(block, rect);
            let mut lines = vec![Line::raw(""), Line::raw(""), Line::raw("")];
            lines.extend(crumbled_art(kind, dissolve));
            f.render_widget(Paragraph::new(lines), inner);
            return;
        }
        SlotView::Vacant => {
            let block = panel_block(String::new(), fg(theme::DIM));
            f.render_widget(block, rect);
            return;
        }
        SlotView::Normal | SlotView::Appearing { .. } => {}
    }

    if !e.is_alive() {
        let block = panel_block(label, fg(theme::DIM));
        let inner = block.inner(rect);
        f.render_widget(block, rect);
        f.render_widget(
            Paragraph::new(vec![
                Line::raw(""),
                Line::raw(""),
                Line::raw(""),
                Line::styled("defeated", fg(theme::DIM)),
            ])
            .alignment(Alignment::Center),
            inner,
        );
        return;
    }
    let border = if let Some(color) = v.flash {
        bold(color)
    } else if v.targeted {
        bold(theme::SELECT)
    } else if v.targeting {
        fg(theme::TEXT)
    } else {
        fg(theme::ATTACK)
    };
    let block = panel_block(label, border);
    let inner = block.inner(rect);
    f.render_widget(block, rect);

    let veil = match v.slot {
        SlotView::Appearing { dissolve } => dissolve,
        _ => 0.0,
    };
    let mut lines = vec![
        intent_line(c, i, v.intent),
        Line::styled(v.intent.name().to_string(), fg(theme::DIM)),
        match v.preview {
            Some((shown, printed, hits)) => preview_line(shown, printed, hits),
            None => Line::raw(""),
        },
    ];
    let status = status_lines(&e.statuses, inner.width);
    lines.extend(crumbled_art(e.kind, veil));
    if status.len() < 3 {
        lines.push(Line::raw(""));
    }
    lines.push(hp_line(v.hp, e.max_hp, 10));
    lines.push(if e.block > 0 {
        Line::styled(format!("Block {}", e.block), bold(theme::BLOCK))
    } else {
        Line::raw("")
    });
    lines.extend(status.into_iter().take(3));
    f.render_widget(Paragraph::new(lines), inner);
}

// ---- log, hand, bottom bar ----------------------------------------------

fn prompt(ui: &CombatUi) -> Line<'static> {
    let c = &ui.combat;
    if c.phase == Phase::Won {
        return Line::styled(
            "Victory! Press Enter or click to continue.",
            bold(theme::GOOD),
        );
    }
    if c.phase == Phase::Lost {
        return Line::styled(
            "You have fallen. Press Enter or click to continue.",
            bold(theme::BAD),
        );
    }
    if ui.targeting.is_some() {
        return Line::styled(
            "Choose a target:  ←/→ select   Enter confirm   Esc cancel   (or click an enemy)",
            bold(theme::SELECT),
        );
    }
    if let Phase::Discarding { count } = c.phase {
        return Line::styled(
            format!("Choose {count} card(s) to discard:  ←/→ select   Enter discard"),
            bold(theme::SELECT),
        );
    }
    Line::styled(
        "←/→ or 1-9 select   Enter play   e end turn   d deck   p piles   o options   q quit",
        fg(theme::DIM),
    )
}

fn draw_log(f: &mut Frame, area: Rect, ui: &CombatUi) {
    let n = ui.log.len();
    let recent = &ui.log[n.saturating_sub(2)..];
    let mut lines: Vec<Line<'static>> = Vec::new();
    for (i, l) in recent.iter().enumerate() {
        let newest = i + 1 == recent.len();
        let color = if l.starts_with('!') {
            theme::BAD
        } else if newest {
            theme::TEXT
        } else {
            theme::DIM
        };
        lines.push(Line::styled(format!("  {l}"), fg(color)));
    }
    while lines.len() < 2 {
        lines.insert(0, Line::raw(""));
    }
    lines.push(prompt(ui).alignment(Alignment::Left));
    f.render_widget(Paragraph::new(lines), area);
}

fn draw_hand(
    f: &mut Frame,
    area: Rect,
    ui: &CombatUi,
    hits: &mut Vec<HitRegion>,
    anchors: &mut Anchors,
    anim: &Anim,
    tip_ok: bool,
) {
    let c = &ui.combat;
    let n = c.hand.len() as u16;
    anchors.hand.clear();
    if n == 0 {
        return;
    }
    let step = CARD_W + 1;
    let total = n * step - 1;
    let x0 = area.x + area.width.saturating_sub(total) / 2;
    let discarding = matches!(c.phase, Phase::Discarding { .. });
    let mut tip: Option<(Rect, CardRef)> = None;
    for (i, card) in c.hand.iter().enumerate() {
        let selected = i == ui.selected && !ui.is_over();
        let home = x0 + i as u16 * step;
        anchors
            .hand
            .push((card.uid, Rect::new(home, area.y + 1, CARD_W, CARD_H)));
        // Cards slide sideways to close a gap.
        let x = anim.hand_x(card.uid, home);
        // The selected card is raised one row.
        let y = if selected { area.y } else { area.y + 1 };
        let rect = Rect::new(x, y, CARD_W, CARD_H);
        let playable = discarding || c.can_play(i);
        // A card still flying in from the draw pile isn't there yet.
        let arrived = !anim.hidden(card.uid);
        if arrived {
            draw_card(
                f,
                rect,
                card.card_ref(),
                CardLook { selected, playable },
                &ui.card_segments(i),
            );
        }
        hits.push(HitRegion {
            rect: Rect::new(home, area.y, CARD_W, CARD_H + 1),
            hit: Hit::Card(i),
        });
        if selected && arrived && tip_ok {
            tip = Some((rect, card.card_ref()));
        }
    }
    // Explain the card being looked at (after a short pause), unless the
    // player is busy aiming it (the enemies must stay in view then).
    if let (Some((anchor, card)), None) = (tip, ui.targeting) {
        let bounds = Rect::new(0, 1, f.area().width, f.area().height.saturating_sub(1));
        draw_card_tooltip(f, bounds, anchor, TipSide::Above, card);
    }
}

fn draw_bottom(
    f: &mut Frame,
    area: Rect,
    ui: &CombatUi,
    hits: &mut Vec<HitRegion>,
    anchors: &mut Anchors,
) {
    let c = &ui.combat;

    // The draw and exhaust piles sit on the left, the discard pile under the
    // End Turn button on the right, so cards cross the screen differently
    // going out and coming back. The deck count lives in the top bar.
    let y = area.y + BUTTON_H / 2;
    let draw_label = format!("{} Draw {}", icons::DRAW, c.draw.len());
    let exhaust_label = format!("{} Exhaust {}", icons::EXHAUST, c.exhaust.len());
    let discard_label = format!("{} Discard {}", icons::DISCARD, c.discard.len());
    let w = |s: &str| s.chars().count() as u16;
    let draw_rect = Rect::new(area.x + 1, y, w(&draw_label), 1);
    let exhaust_rect = Rect::new(draw_rect.right() + 3, y, w(&exhaust_label), 1);
    let button_x = area.right().saturating_sub(BUTTON_W + 2);
    let discard_rect = Rect::new(
        (button_x + BUTTON_W).saturating_sub(w(&discard_label)),
        area.y + BUTTON_H,
        w(&discard_label),
        1,
    );
    anchors.draw_pile = draw_rect;
    anchors.exhaust_pile = exhaust_rect;
    anchors.discard_pile = discard_rect;
    let turn = format!("Turn {}", c.turn);
    f.render_widget(
        Paragraph::new(Line::styled(draw_label, fg(theme::TEXT))),
        draw_rect,
    );
    f.render_widget(
        Paragraph::new(Line::styled(exhaust_label, fg(theme::TEXT))),
        exhaust_rect,
    );
    f.render_widget(
        Paragraph::new(Line::styled(discard_label, fg(theme::TEXT))),
        discard_rect,
    );
    f.render_widget(
        Paragraph::new(Line::styled(turn.clone(), fg(theme::DIM))),
        Rect::new(exhaust_rect.right() + 3, y, w(&turn), 1),
    );
    for rect in [draw_rect, exhaust_rect, discard_rect] {
        hits.push(HitRegion {
            rect,
            hit: Hit::Piles,
        });
    }

    // A big End Turn button.
    let button = Rect::new(button_x, area.y, BUTTON_W, BUTTON_H.min(area.height));
    let can_end = c.phase == Phase::PlayerTurn;
    let (block_style, text_style) = if can_end {
        (
            Style::new().fg(Color::Black).bg(theme::ACCENT),
            Style::new()
                .fg(Color::Black)
                .bg(theme::ACCENT)
                .add_modifier(Modifier::BOLD),
        )
    } else {
        (fg(theme::DIM), fg(theme::DIM))
    };
    let block = Block::bordered()
        .border_type(BorderType::Thick)
        .style(block_style);
    let inner = block.inner(button);
    f.render_widget(block, button);
    f.render_widget(
        Paragraph::new(Line::styled("End Turn  (e)", text_style)).alignment(Alignment::Center),
        inner,
    );
    if can_end {
        hits.push(HitRegion {
            rect: button,
            hit: Hit::EndTurn,
        });
    }
}

fn draw_banner(f: &mut Frame, stage: Rect, run: &Run, ui: &CombatUi, hits: &mut Vec<HitRegion>) {
    let won = ui.combat.phase == Phase::Won;
    let (title, color) = if won {
        ("VICTORY", theme::GOOD)
    } else {
        ("DEFEATED", theme::BAD)
    };
    let sub = if won {
        match ui.kind {
            RoomKind::Normal => "The way is clear.",
            RoomKind::Elite => "A great foe falls.",
            RoomKind::Boss => "The Mire loosens its grip.",
        }
    } else {
        "The Mire claims another."
    };
    let r = centered(stage, 44, 7);
    f.render_widget(Clear, r);
    let block = Block::bordered()
        .border_type(BorderType::Double)
        .border_style(bold(color));
    let inner = block.inner(r);
    f.render_widget(block, r);
    f.render_widget(
        Paragraph::new(vec![
            Line::raw(""),
            Line::styled(title.to_string(), bold(color)),
            Line::styled(sub.to_string(), fg(theme::TEXT)),
            Line::raw(""),
            Line::styled(
                format!("HP {}/{}", ui.combat.player.hp, run.max_hp),
                fg(theme::HP),
            ),
        ])
        .alignment(Alignment::Center),
        inner,
    );
    hits.push(HitRegion {
        rect: stage,
        hit: Hit::Anywhere,
    });
}
