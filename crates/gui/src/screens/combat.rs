//! The fight: enemies, you, Energy, the end of the turn, and the hand.

use super::Ctx;
use crate::ui::{Click, Hover, Reach, VIEW_H, VIEW_W, picture, txt};
use bevy::prelude::*;
use gloam_middle::command::{CombatCommand, Command};
use gloam_middle::play_text::{enemy_intent_text, plain, player_text, statuses_text};
use gloam_middle::text::enemy_label;

const CARD_W: f32 = 240.0;
const CARD_H: f32 = 340.0;
/// How much of a neighbour a card covers in the hand.
const OVERLAP: f32 = 50.0;
/// How big a card is drawn at rest, and when it is lifted.
const CARD_SCALE: f32 = 0.7;
const LIFTED_SCALE: f32 = 0.9;
/// The bottom edge of the hand.
const HAND_BOTTOM: f32 = -VIEW_H / 2.0 + 20.0;

/// Where hand card `i` of `n` rests: centred, in a row along the bottom. The cards overlap
/// more as the hand grows, to stay inside the view.
fn hand_slot(i: usize, n: usize) -> f32 {
    let card = CARD_W * CARD_SCALE;
    let room = VIEW_W - card - 80.0;
    let step = (card - OVERLAP * CARD_SCALE).min(room / n.saturating_sub(1).max(1) as f32);
    let width = step * n.saturating_sub(1) as f32;
    -width / 2.0 + step * i as f32
}

pub fn draw(ctx: &mut Ctx) {
    let Some(fight) = &ctx.session.combat else {
        return;
    };
    let c = &fight.combat;
    let aiming = fight.targeting.is_some();
    let fonts = ctx.fonts;
    // Esc and the right button stop aiming, and a pointer that leaves the hand lets it rest.
    ctx.pointer.back = aiming.then_some(Command::Combat(CombatCommand::CancelTargeting));
    ctx.pointer.away = (!aiming).then_some(Command::Combat(CombatCommand::HoverAway));

    // The enemies, in a row across the upper right.
    let living: Vec<usize> = (0..c.enemies.len())
        .filter(|&i| c.enemies[i].is_alive())
        .collect();
    for (n, &i) in living.iter().enumerate() {
        let e = &c.enemies[i];
        let x = 100.0 + 250.0 * (n as f32 - (living.len() as f32 - 1.0) / 2.0);
        // Foes you can aim at stand a little taller while you are aiming.
        let scale = if aiming { 1.1 } else { 1.0 };
        let block = if e.block > 0 {
            format!("  [{}]", e.block)
        } else {
            String::new()
        };
        let mut enemy = ctx.commands.spawn((
            picture(ctx.assets, "enemy.svg", Vec3::new(x, 140.0, 10.0), scale),
            Reach(Vec2::new(100.0, 100.0) * scale),
        ));
        if aiming {
            enemy.insert(Click(Command::Combat(CombatCommand::AimAndConfirm(i))));
        }
        enemy.with_children(|p| {
            p.spawn(
                txt(enemy_label(c, i))
                    .size(24.0)
                    .wrap(240.0)
                    .at(0.0, 130.0)
                    .build(fonts),
            );
            p.spawn(
                txt(format!(
                    "{}/{}{block}{}",
                    e.hp,
                    e.max_hp,
                    statuses_text(&e.statuses)
                ))
                .size(22.0)
                .wrap(240.0)
                .at(0.0, -120.0)
                .build(fonts),
            );
            p.spawn(
                txt(enemy_intent_text(c, i, e).replace(" \u{b7} ", ", "))
                    .size(18.0)
                    .wrap(240.0)
                    .at(0.0, -170.0)
                    .build(fonts),
            );
        });
    }

    // You, on the left, with what you have and the Energy to spend.
    ctx.commands
        .spawn(picture(
            ctx.assets,
            "player.svg",
            Vec3::new(-420.0, 90.0, 10.0),
            1.1,
        ))
        .with_children(|p| {
            p.spawn(
                txt(player_text(c))
                    .size(20.0)
                    .wrap(300.0)
                    .at(0.0, -135.0)
                    .build(fonts),
            );
        });
    ctx.commands
        .spawn(picture(
            ctx.assets,
            "orb.svg",
            Vec3::new(-560.0, -190.0, 10.0),
            1.0,
        ))
        .with_children(|p| {
            p.spawn(txt(c.player.energy.to_string()).size(44.0).build(fonts));
        });

    // The end of the turn, on the right.
    ctx.commands
        .spawn((
            picture(ctx.assets, "button.svg", Vec3::new(540.0, -60.0, 10.0), 0.8),
            Click(Command::Combat(CombatCommand::EndTurn)),
            Reach(Vec2::new(80.0, 26.0)),
        ))
        .with_children(|p| {
            p.spawn(txt("End turn").size(28.0).build(fonts));
        });

    // The hand. The card the pointer is on is lifted and shown whole.
    let n = c.hand.len();
    let lifted = fight.focused.then_some(fight.selected);
    for (i, card) in c.hand.iter().enumerate() {
        let def = card.def();
        let is_lifted = lifted == Some(i);
        let scale = if is_lifted { LIFTED_SCALE } else { CARD_SCALE };
        let y = HAND_BOTTOM + CARD_H * scale / 2.0 + if is_lifted { 20.0 } else { 0.0 };
        let z = if is_lifted { 100.0 } else { 20.0 + i as f32 };
        let rules = plain(&fight.card_segments(i));
        ctx.commands
            .spawn((
                picture(
                    ctx.assets,
                    "card.svg",
                    Vec3::new(hand_slot(i, n), y, z),
                    scale,
                ),
                Click(Command::Combat(CombatCommand::Play(i))),
                Hover(Command::Combat(CombatCommand::HoverCard(i))),
                Reach(Vec2::new(CARD_W, CARD_H) / 2.0 * scale),
            ))
            .with_children(|p| {
                p.spawn(
                    txt(def.display_name())
                        .size(26.0)
                        .at(12.0, 126.0)
                        .build(fonts),
                );
                p.spawn(
                    txt(c.cost_of(card).to_string())
                        .size(34.0)
                        .at(-80.0, 130.0)
                        .build(fonts),
                );
                p.spawn(
                    txt(rules)
                        .size(20.0)
                        .wrap(200.0)
                        .at(0.0, -50.0)
                        .build(fonts),
                );
            });
    }
}
