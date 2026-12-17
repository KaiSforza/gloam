//! The combat screen: enemies on top, you on the left, your hand below.

use crate::app::{Hit, HitRegion};
use crate::combat_ui::{enemy_label, CombatUi};
use crate::theme::{self, bold, fg};
use crate::widgets::{
    art_lines, bar, centered, draw_card, enemy_art, orbs, status_spans, CardLook, CARD_H, CARD_W,
    PLAYER_ART,
};
use gloam_core::combat::{Combat, Phase};
use gloam_core::rewards::RoomKind;
use gloam_core::run::Run;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, Padding, Paragraph};
use ratatui::Frame;

const PANEL_W: u16 = 30;
const PANEL_H: u16 = 17;

pub fn draw(f: &mut Frame, area: Rect, run: &Run, ui: &CombatUi, hits: &mut Vec<HitRegion>) {
    let [stage, log, hand, bottom] = Layout::vertical([
        Constraint::Min(PANEL_H),
        Constraint::Length(3),
        Constraint::Length(CARD_H + 1),
        Constraint::Length(1),
    ])
    .areas(area);

    draw_stage(f, stage, ui, hits);
    draw_log(f, log, ui);
    draw_hand(f, hand, ui, hits);
    draw_bottom(f, bottom, ui, hits);

    if ui.is_over() {
        draw_banner(f, stage, run, ui, hits);
    }
}

// ---- stage ---------------------------------------------------------------

fn draw_stage(f: &mut Frame, area: Rect, ui: &CombatUi, hits: &mut Vec<HitRegion>) {
    let c = &ui.combat;
    let y = area.y + (area.height.saturating_sub(PANEL_H)) / 2;

    draw_player(f, Rect::new(area.x + 2, y, PANEL_W, PANEL_H), c);

    let n = c.enemies.len() as u16;
    let gap = 2;
    let total = n * PANEL_W + n.saturating_sub(1) * gap;
    let left = area.x + 2 + PANEL_W + 2;
    let space = area.right().saturating_sub(left);
    let start = left + space.saturating_sub(total) / 2;
    for i in 0..c.enemies.len() {
        let rect = Rect::new(start + i as u16 * (PANEL_W + gap), y, PANEL_W, PANEL_H);
        let targeted = ui.targeting.is_some_and(|t| t.cursor == i);
        draw_enemy(f, rect, c, i, targeted, ui.targeting.is_some());
        if c.enemies[i].is_alive() {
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

fn draw_player(f: &mut Frame, rect: Rect, c: &Combat) {
    let p = &c.player;
    let block = panel_block("The Haunter".to_string(), fg(theme::ACCENT));
    let inner = block.inner(rect);
    f.render_widget(block, rect);

    let mut lines = vec![Line::raw(""), Line::raw("")];
    lines.extend(art_lines(&PLAYER_ART, theme::TEXT));
    lines.push(Line::raw(""));
    lines.push(hp_line(p.hp, p.max_hp, 10));
    lines.push(if p.block > 0 {
        Line::styled(format!("Block {}", p.block), bold(theme::BLOCK))
    } else {
        Line::raw("")
    });
    lines.push(Line::from(status_spans(&p.statuses)));
    lines.push(Line::from(vec![
        Span::styled("Energy ", fg(theme::DIM)),
        Span::styled(orbs(p.energy, 3), bold(theme::ENERGY)),
        Span::styled(format!(" {}/3", p.energy), fg(theme::ENERGY)),
    ]));
    f.render_widget(Paragraph::new(lines), inner);
}

fn intent_line(c: &Combat, i: usize) -> Line<'static> {
    let intent = c.intent(i);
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
    Line::from(parts)
}

fn draw_enemy(f: &mut Frame, rect: Rect, c: &Combat, i: usize, targeted: bool, targeting: bool) {
    let e = &c.enemies[i];
    let label = enemy_label(c, i);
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
    let border = if targeted {
        bold(theme::SELECT)
    } else if targeting {
        fg(theme::TEXT)
    } else {
        fg(theme::ATTACK)
    };
    let block = panel_block(label, border);
    let inner = block.inner(rect);
    f.render_widget(block, rect);

    let mut lines = vec![
        intent_line(c, i),
        Line::styled(e.intent.name().to_string(), fg(theme::DIM)),
        Line::raw(""),
    ];
    lines.extend(art_lines(&enemy_art(e.kind), theme::TEXT));
    lines.push(Line::raw(""));
    lines.push(hp_line(e.hp, e.max_hp, 10));
    lines.push(if e.block > 0 {
        Line::styled(format!("Block {}", e.block), bold(theme::BLOCK))
    } else {
        Line::raw("")
    });
    lines.push(Line::from(status_spans(&e.statuses)));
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
        "←/→ or 1-9 select   Enter play   e end turn   d deck & piles   q quit",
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

fn draw_hand(f: &mut Frame, area: Rect, ui: &CombatUi, hits: &mut Vec<HitRegion>) {
    let c = &ui.combat;
    let n = c.hand.len() as u16;
    if n == 0 {
        return;
    }
    let step = CARD_W + 1;
    let total = n * step - 1;
    let x0 = area.x + area.width.saturating_sub(total) / 2;
    let discarding = matches!(c.phase, Phase::Discarding { .. });
    for (i, card) in c.hand.iter().enumerate() {
        let selected = i == ui.selected && !ui.is_over();
        let x = x0 + i as u16 * step;
        // The selected card is raised one row.
        let y = if selected { area.y } else { area.y + 1 };
        let rect = Rect::new(x, y, CARD_W, CARD_H);
        let playable = discarding || c.can_play(i);
        draw_card(f, rect, card.id, CardLook { selected, playable });
        hits.push(HitRegion {
            rect: Rect::new(x, area.y, CARD_W, CARD_H + 1),
            hit: Hit::Card(i),
        });
    }
}

fn draw_bottom(f: &mut Frame, area: Rect, ui: &CombatUi, hits: &mut Vec<HitRegion>) {
    let c = &ui.combat;
    let piles = Line::from(vec![
        Span::styled(" Draw ", fg(theme::DIM)),
        Span::styled(c.draw.len().to_string(), bold(theme::TEXT)),
        Span::styled("   Discard ", fg(theme::DIM)),
        Span::styled(c.discard.len().to_string(), bold(theme::TEXT)),
        Span::styled("   Exhaust ", fg(theme::DIM)),
        Span::styled(c.exhaust.len().to_string(), bold(theme::TEXT)),
        Span::styled(format!("   Turn {}", c.turn), fg(theme::DIM)),
    ]);
    f.render_widget(Paragraph::new(piles), area);

    let button = Rect::new(area.right().saturating_sub(22), area.y, 20, 1);
    let can_end = c.phase == Phase::PlayerTurn;
    let style = if can_end {
        Style::new()
            .fg(ratatui::style::Color::Black)
            .bg(theme::ACCENT)
            .add_modifier(ratatui::style::Modifier::BOLD)
    } else {
        fg(theme::DIM)
    };
    f.render_widget(
        Paragraph::new(Line::styled(" End Turn (e) ", style)).alignment(Alignment::Center),
        button,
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
