//! What the pointer rests on says what it is, in a panel at the right; and the menu over an
//! incense.

use super::Ctx;
use crate::theme;
use crate::ui::txt;
use bevy::prelude::*;
use gloam_middle::command::Command;
use gloam_middle::text::Line;

const X: f32 = 485.0;
const W: f32 = 290.0;
const TOP: f32 = 305.0;
const LINE_H: f32 = 22.0;
/// Letters that fit across the panel at the size used.
const ACROSS: usize = 30;

/// The rows a line takes once it is broken to the panel's width.
fn rows(line: &Line) -> usize {
    line.text().chars().count().div_ceil(ACROSS).max(1)
}

/// The popup for what is being pointed at, if there is one.
pub fn tip(ctx: &mut Ctx) {
    let Some(p) = ctx.session.popup() else {
        return;
    };
    // Above everything, even a lifted card.
    ctx.layer += 150.0;
    let total: usize = p.lines.iter().map(rows).sum();
    let h = 70.0 + LINE_H * total as f32;
    let layer = ctx.layer;
    let tone = theme::tone(p.tone);
    ctx.commands.spawn(crate::ui::panel(
        Vec2::new(W, h),
        theme::PANEL,
        tone,
        12.0,
        Vec3::new(X, TOP - h / 2.0, layer + 2.0),
    ));
    ctx.text(
        txt(p.title.trim()).size(22.0).bold().color(tone),
        Vec2::new(X, TOP - 24.0),
    );
    let mut y = TOP - 58.0;
    for line in &p.lines {
        let n = rows(line);
        if let Some(span) = line.spans.iter().find(|s| !s.text.trim().is_empty()) {
            let mut t = txt(line.text())
                .size(17.0)
                .color(theme::tone(span.tone))
                .wrap(W - 30.0);
            if span.bold {
                t = t.bold();
            }
            let at = Vec2::new(X - W / 2.0 + 15.0, y - LINE_H * (n as f32 - 1.0) / 2.0);
            ctx.text(t.left(), at);
        }
        y -= LINE_H * n as f32;
    }
}

/// The menu over the incense in `slot`: what it does, then what can be done with it.
pub fn incense_menu(ctx: &mut Ctx) {
    let Some(slot) = ctx.session.incense_menu else {
        return;
    };
    let Some(id) = ctx.session.incense_in(slot) else {
        return;
    };
    ctx.pointer.keys.clear();
    ctx.pointer.away = None;
    ctx.pointer.back = Some(Command::CloseIncense);
    ctx.shade();
    let rows = ctx.session.incense_rows(slot);
    let h = 230.0 + 70.0 * rows.len() as f32;
    ctx.dialog(Vec2::new(560.0, h), id.name());
    let color = theme::incense(id);
    ctx.text(
        txt(id.description()).size(20.0).wrap(500.0).color(color),
        Vec2::new(0.0, h / 2.0 - 100.0),
    );
    for (i, (_, label, enabled)) in rows.iter().enumerate() {
        let y = h / 2.0 - 190.0 - 70.0 * i as f32;
        let edge = if *enabled { theme::SELECT } else { theme::DIM };
        let size = Vec2::new(300.0, 56.0);
        ctx.button(
            label,
            Vec2::new(0.0, y),
            size,
            edge,
            Command::IncenseRow(slot, i),
        );
    }
}
