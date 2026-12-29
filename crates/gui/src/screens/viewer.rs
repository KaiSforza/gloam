//! The deck, piles and log viewers, over whatever screen of a run is drawn.

use super::{Ctx, Face, card_tint, digit, menu};
use crate::theme;
use crate::ui::{Hover, txt};
use bevy::prelude::*;
use gloam_core::card::CardRef;
use gloam_middle::command::Command;
use gloam_middle::play_text::card_rules;
use gloam_middle::session::Overlay;

const PANEL: Vec2 = Vec2::new(1240.0, 640.0);
const PILES: [&str; 3] = ["Draw pile", "Discard pile", "Exhausted"];
const PAGE: i32 = 10;

pub fn draw(ctx: &mut Ctx) {
    let Some(which) = ctx.session.viewer.open else {
        return;
    };
    // What is under it can no longer be done: only the viewer's own keys work.
    ctx.pointer.keys.clear();
    ctx.shade();
    let title = match which {
        Overlay::Deck => format!("Your deck ({})", ctx.session.run.deck.len()),
        Overlay::Piles => "Draw, discard and exhaust piles".to_string(),
        Overlay::Log => "Combat log".to_string(),
        Overlay::Map => String::new(),
    };
    if which == Overlay::Map {
        // The map is its own page, kept from being walked.
        ctx.commands.spawn(crate::ui::panel(
            Vec2::new(1280.0, 720.0),
            theme::PAGE,
            theme::PAGE,
            0.0,
            Vec3::new(0.0, 0.0, ctx.layer + 0.5),
        ));
        super::map::overlay(ctx);
        ctx.pointer.keys.clear();
        ctx.button(
            "Close (Esc)",
            Vec2::new(560.0, 330.0),
            Vec2::new(140.0, 34.0),
            theme::DIM,
            Command::CloseViewer,
        );
        ctx.pointer.back = Some(Command::CloseViewer);
        ctx.pointer.keys.push((KeyCode::KeyM, Command::CloseViewer));
        return;
    }
    ctx.dialog(PANEL, &title);
    ctx.button(
        "Close (Esc)",
        Vec2::new(PANEL.x / 2.0 - 90.0, PANEL.y / 2.0 - 34.0),
        Vec2::new(140.0, 34.0),
        theme::DIM,
        Command::CloseViewer,
    );
    ctx.pointer.back = Some(Command::CloseViewer);
    match which {
        Overlay::Log => log(ctx),
        _ => cards(ctx, which),
    }
}

/// The chips that choose what is shown: the piles, or how the deck is sorted and narrowed.
fn chips(ctx: &mut Ctx, which: Overlay) {
    let y = 235.0;
    let size = Vec2::new(200.0, 36.0);
    let left = -PANEL.x / 2.0 + 30.0 + size.x / 2.0;
    match which {
        Overlay::Piles => {
            let sizes = ctx.session.pile_sizes();
            let tab = ctx.session.viewer.tab;
            for (i, name) in PILES.iter().enumerate() {
                let edge = if i == tab { theme::SELECT } else { theme::DIM };
                ctx.button(
                    &format!("{name} ({})", sizes[i]),
                    Vec2::new(left + 210.0 * i as f32, y),
                    size,
                    edge,
                    Command::ViewerTab(i),
                );
                ctx.pointer.keys.push((digit(i), Command::ViewerTab(i)));
            }
            ctx.pointer
                .keys
                .push((KeyCode::Tab, Command::ViewerTab((tab + 1) % 3)));
        }
        _ => {
            for (i, (label, narrowed)) in ctx.session.viewer_labels().into_iter().enumerate() {
                let edge = if narrowed { theme::SELECT } else { theme::DIM };
                ctx.button(
                    &label,
                    Vec2::new(left + 210.0 * i as f32, y),
                    size,
                    edge,
                    Command::ViewerSort(i),
                );
            }
            let keys = [
                (KeyCode::KeyS, Command::ViewerSort(0)),
                (KeyCode::KeyF, Command::ViewerSort(1)),
                (KeyCode::KeyR, Command::ViewerSort(2)),
            ];
            ctx.pointer.keys.extend(keys);
        }
    }
    let on = ctx.session.viewer.upgrades;
    ctx.button(
        if on {
            "Upgraded: on (U)"
        } else {
            "Upgraded (U)"
        },
        Vec2::new(PANEL.x / 2.0 - 140.0, y),
        Vec2::new(220.0, 36.0),
        if on { theme::GOOD } else { theme::DIM },
        Command::ViewerUpgrades,
    );
    ctx.pointer
        .keys
        .push((KeyCode::KeyU, Command::ViewerUpgrades));
}

fn cards(ctx: &mut Ctx, which: Overlay) {
    chips(ctx, which);
    let items = ctx.session.viewer_cards();
    let top = 195.0;
    let bottom = -PANEL.y / 2.0 + 40.0;
    if items.is_empty() {
        let what = if which == Overlay::Deck {
            "No card matches these filters."
        } else {
            "Empty."
        };
        ctx.text(txt(what).size(22.0).color(theme::DIM), Vec2::new(0.0, 0.0));
        return;
    }
    let (scale, per_row) = menu::fit(items.len(), PANEL.x - 60.0, top - bottom);
    let (w, h) = (240.0 * scale, 340.0 * scale);
    let (sx, sy) = (w + 10.0, h + 12.0);
    let looked = ctx.session.look.filter(|i| *i < items.len());
    for (k, (card, cost)) in items.iter().enumerate() {
        let (r, c) = (k / per_row, k % per_row);
        let in_row = per_row.min(items.len() - r * per_row) as f32;
        let x = (c as f32 - (in_row - 1.0) / 2.0) * sx;
        let y = top - h / 2.0 - r as f32 * sy;
        let z = ctx.layer + 4.0;
        ctx.card(&face(card, *cost), Vec3::new(x, y, z), scale)
            .insert(Hover(Command::Look(Some(k))));
    }
    // Small cards are read in full when the pointer rests on one, on the other side.
    if scale < 0.7
        && let Some(i) = looked
    {
        let (card, cost) = &items[i];
        let left_half = ((i % per_row) as f32) < per_row as f32 / 2.0;
        let x = if left_half { 440.0 } else { -440.0 };
        let z = ctx.layer + 40.0;
        ctx.card(&face(card, *cost), Vec3::new(x, -10.0, z), 1.0);
    }
    ctx.pointer.away = Some(Command::Look(None));
}

fn face(card: &CardRef, cost: Option<i32>) -> Face {
    let def = card.def();
    Face {
        art: Some(*card),
        name: def.display_name(),
        cost: cost.map_or_else(|| def.cost_label(), |c| c.to_string()),
        rules: card_rules(*card),
        tint: card_tint(def.kind),
        usable: true,
    }
}

fn log(ctx: &mut Ctx) {
    const LINE_H: f32 = 24.0;
    const ACROSS: usize = 118;
    let lines = ctx.session.log_lines();
    let top = 250.0;
    let bottom = -PANEL.y / 2.0 + 50.0;
    let room = ((top - bottom) / LINE_H) as usize;
    // From the newest back, as many lines as fit, `scroll` lines up.
    let scroll = ctx.session.viewer.scroll;
    let mut shown: Vec<(usize, usize)> = Vec::new();
    let mut used = 0;
    for i in (0..lines.len().saturating_sub(scroll)).rev() {
        let rows = lines[i].0.chars().count().div_ceil(ACROSS).max(1);
        if used + rows > room {
            break;
        }
        used += rows;
        shown.push((i, rows));
    }
    let mut y = top;
    for (i, rows) in shown.into_iter().rev() {
        let (text, tone) = &lines[i];
        let at = Vec2::new(
            -PANEL.x / 2.0 + 40.0,
            y - LINE_H * (rows as f32 - 1.0) / 2.0,
        );
        ctx.text(
            txt(text.clone())
                .size(18.0)
                .color(theme::tone(*tone))
                .wrap(PANEL.x - 100.0)
                .left(),
            at,
        );
        y -= LINE_H * rows as f32;
    }
    ctx.text(
        txt(format!(
            "Up/Down, PgUp/PgDn or the wheel scroll   Home oldest   End newest   ({} lines)",
            lines.len()
        ))
        .size(16.0)
        .color(theme::DIM),
        Vec2::new(0.0, -PANEL.y / 2.0 + 24.0),
    );
    let keys = [
        (KeyCode::ArrowUp, Command::ScrollLog(1)),
        (KeyCode::ArrowDown, Command::ScrollLog(-1)),
        (KeyCode::PageUp, Command::ScrollLog(PAGE)),
        (KeyCode::PageDown, Command::ScrollLog(-PAGE)),
        (KeyCode::Home, Command::ScrollLog(i32::MAX / 2)),
        (KeyCode::End, Command::ScrollLog(i32::MIN / 2)),
    ];
    ctx.pointer.keys.extend(keys);
}

/// Keys that open a viewer from a screen of a run.
pub fn open_keys(ctx: &mut Ctx) {
    let mut keys = vec![
        (KeyCode::KeyD, Command::OpenViewer(Overlay::Deck)),
        (KeyCode::KeyM, Command::OpenViewer(Overlay::Map)),
    ];
    if ctx.session.combat.is_some() {
        keys.push((KeyCode::KeyP, Command::OpenViewer(Overlay::Piles)));
        keys.push((KeyCode::KeyC, Command::OpenViewer(Overlay::Log)));
    }
    ctx.pointer.keys.extend(keys);
}
