//! The bar across the top of every screen of a run: where you are, your health, gold, relics
//! and incense, and the way to the settings.

use super::Ctx;
use crate::theme::{self, Rgb};
use crate::ui::{Click, Drawn, Hover, Reach, panel, txt};
use bevy::prelude::*;
use gloam_core::combat::Phase;
use gloam_core::map::NodeKind;
use gloam_core::run::RunMode;
use gloam_middle::command::{CombatCommand, Command};
use gloam_middle::session::{Overlay, Screen, Tip};

/// The centre line of the bar, and how tall it is.
pub const Y: f32 = 340.0;

fn sep(ctx: &mut Ctx, x: f32) {
    ctx.text(txt("|").size(20.0).color(theme::DIM), Vec2::new(x, Y));
}

pub fn draw(ctx: &mut Ctx) {
    let s = ctx.session;
    let run = &s.run;
    let fight = s.combat.as_ref().filter(|_| s.screen() == Screen::Combat);
    let hp = fight.map_or(run.hp, |f| f.combat.player.hp);

    ctx.text(
        txt("GLOAM").size(22.0).bold().color(theme::ACCENT).left(),
        Vec2::new(-620.0, Y),
    );
    sep(ctx, -535.0);

    // The incense slots: what is held, or an empty ring.
    let picking = fight.is_some_and(|f| f.combat.phase == Phase::PickingIncense);
    for (slot, held) in s.incense_held().iter().enumerate() {
        let x = -500.0 + 34.0 * slot as f32;
        let (mark, color, edge) = match held {
            Some(id) => (
                id.name().chars().next().unwrap_or('?').to_string(),
                theme::incense(*id),
                theme::incense(*id),
            ),
            None => (String::new(), theme::DIM, theme::DIM),
        };
        let size = Vec2::splat(28.0);
        let mut e = ctx.commands.spawn((
            panel(size, theme::PANEL, edge, 14.0, Vec3::new(x, Y, 2.0)),
            Reach(size / 2.0),
        ));
        if held.is_some() {
            e.insert(Hover(Command::Tip(Some(Tip::Incense(slot)))));
            e.insert(Click(if picking {
                Command::Combat(CombatCommand::PickIncense(slot))
            } else {
                Command::OpenIncense(slot)
            }));
        }
        let fonts = ctx.fonts;
        e.with_children(|p| {
            p.spawn(txt(mark).size(18.0).bold().color(color).build(fonts));
        });
    }
    sep(ctx, -385.0);

    let mut place = format!(
        "Act {}  Floor {}/{}",
        run.act,
        s.floor_shown(),
        run.map.floor_count()
    );
    if let Some(p) = run.position {
        let kind: NodeKind = run.map.node(p).kind;
        place.push_str(&format!("  {}", kind.name()));
    }
    if let Some(f) = fight {
        place.push_str(&format!("  Turn {}", f.combat.turn));
    }
    ctx.text(txt(place).size(20.0).left(), Vec2::new(-370.0, Y));
    sep(ctx, -35.0);
    ctx.text(
        txt(format!("HP {hp}/{}", run.max_hp))
            .size(20.0)
            .color(theme::HP)
            .left(),
        Vec2::new(-20.0, Y),
    );
    // Gold is not given or used in Quick Play.
    if run.mode != RunMode::Quick {
        ctx.text(
            txt(format!("Gold {}", run.gold))
                .size(20.0)
                .color(theme::GOLD)
                .left(),
            Vec2::new(100.0, Y),
        );
    }
    sep(ctx, 190.0);
    ctx.text(
        txt("Relics").size(18.0).color(theme::DIM).left(),
        Vec2::new(205.0, Y),
    );
    for (i, r) in run.relics.iter().enumerate() {
        let c: Rgb = theme::ACCENT;
        let at = Vec2::new(300.0 + 26.0 * i as f32, Y);
        let mark = r.name().chars().next().unwrap_or('?').to_string();
        ctx.text(txt(mark).size(20.0).bold().color(c), at);
        ctx.commands.spawn((
            Drawn,
            Transform::from_translation(at.extend(2.0)),
            Visibility::default(),
            Reach(Vec2::new(13.0, 15.0)),
            Hover(Command::Tip(Some(Tip::Relic(i)))),
        ));
    }

    // The deck, and the settings at the right edge.
    ctx.button(
        &format!("Deck {}", run.deck.len()),
        Vec2::new(520.0, Y),
        Vec2::new(100.0, 30.0),
        theme::DIM,
        Command::OpenViewer(Overlay::Deck),
    );
    ctx.button(
        "Map",
        Vec2::new(435.0, Y),
        Vec2::new(70.0, 30.0),
        theme::DIM,
        Command::OpenViewer(Overlay::Map),
    );
    ctx.button(
        "Menu",
        Vec2::new(605.0, Y),
        Vec2::new(70.0, 30.0),
        theme::DIM,
        Command::OpenSettings,
    );
}
