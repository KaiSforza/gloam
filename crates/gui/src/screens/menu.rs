//! Any screen that is a list of choices: each is a button with its title, what it does and its
//! price. The screens that need more than that (the map, the shop with its cards laid out)
//! replace this one by one.

use super::Ctx;
use crate::theme;
use crate::ui::{Click, Reach, panel, txt};
use bevy::prelude::*;

const ROW_W: f32 = 1000.0;
const ROW_H: f32 = 64.0;
const GAP: f32 = 12.0;

pub fn draw(ctx: &mut Ctx) {
    let entries = ctx.session.entries();
    let top = (entries.len() as f32 * (ROW_H + GAP) - GAP) / 2.0;
    if let Some(notice) = &ctx.session.notice {
        ctx.commands.spawn((
            crate::ui::Drawn,
            txt(notice.clone())
                .size(24.0)
                .color(theme::GOLD)
                .at(0.0, top + 60.0)
                .build(ctx.fonts),
        ));
    }
    for (i, e) in entries.iter().enumerate() {
        let y = top - ROW_H / 2.0 - i as f32 * (ROW_H + GAP);
        let size = Vec2::new(ROW_W, ROW_H);
        let edge = if e.enabled {
            theme::tone(e.color)
        } else {
            theme::DIM
        };
        let mut row = ctx.commands.spawn((
            panel(size, theme::PANEL_LIT, edge, 14.0, Vec3::new(0.0, y, 1.0)),
            Reach(size / 2.0),
        ));
        if e.enabled {
            row.insert(Click(e.choice));
        }
        let title_color = if e.enabled {
            theme::tone(e.color)
        } else {
            theme::DIM
        };
        row.with_children(|p| {
            p.spawn(
                txt(e.title.clone())
                    .size(26.0)
                    .bold()
                    .color(title_color)
                    .at(-ROW_W / 2.0 + 24.0 + 200.0, 0.0)
                    .wrap(400.0)
                    .build(ctx.fonts),
            );
            let detail = e
                .why_not
                .map(str::to_string)
                .unwrap_or_else(|| e.detail.clone());
            p.spawn(
                txt(detail)
                    .size(20.0)
                    .color(theme::DIM)
                    .at(120.0, 0.0)
                    .wrap(460.0)
                    .build(ctx.fonts),
            );
            if let Some(price) = e.price {
                p.spawn(
                    txt(format!("{price}"))
                        .size(26.0)
                        .bold()
                        .color(theme::GOLD)
                        .at(ROW_W / 2.0 - 50.0, 0.0)
                        .build(ctx.fonts),
                );
            }
        });
    }
}
