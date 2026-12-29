//! The fight: enemies, you, Energy, the piles, the end of the turn, and the hand.

use super::{Ctx, Face};
use crate::theme::{self, Rgb};
use crate::ui::{Click, Drawn, Hover, Reach, VIEW_H, VIEW_W, picture, txt};
use bevy::prelude::*;
use bevy_vello::prelude::*;
use gloam_core::combat::Phase;
use gloam_middle::combat_session::{PromptKind, damage_through_block};
use gloam_middle::command::{CombatCommand, Command};
use gloam_middle::play_text::{card_rules, enemy_intent_text, plain, statuses_text, takes_text};
use gloam_middle::session::{Overlay, Tip};
use gloam_middle::text::PileKind;
use gloam_middle::text::{enemy_label, fight_banner};

const CARD_W: f32 = 240.0;
const CARD_H: f32 = 340.0;
/// How much of a neighbour a card covers in the hand.
const OVERLAP: f32 = 50.0;
/// How big a card is drawn at rest, and when it is lifted.
pub const CARD_SCALE: f32 = 0.7;
const LIFTED_SCALE: f32 = 0.9;
/// The bottom edge of the hand.
const HAND_BOTTOM: f32 = -VIEW_H / 2.0 + 20.0;
const BAR_W: f32 = 200.0;

/// Where hand card `i` of `n` rests: centred, in a row along the bottom. The cards overlap
/// more as the hand grows, to stay inside the view.
fn hand_slot(i: usize, n: usize) -> f32 {
    let card = CARD_W * CARD_SCALE;
    let room = VIEW_W - card - 80.0;
    let step = (card - OVERLAP * CARD_SCALE).min(room / n.saturating_sub(1).max(1) as f32);
    let width = step * n.saturating_sub(1) as f32;
    -width / 2.0 + step * i as f32
}

/// A health bar `BAR_W` wide at `at`. With Block the whole bar turns blue and the amount sits
/// at its left end; `doomed` is the health an attack being aimed would remove.
fn bar(ctx: &mut Ctx, at: Vec3, hp: i32, max: i32, block: i32, doomed: i32) {
    let frac = |v: i32| (v.max(0) as f64 / max.max(1) as f64).min(1.0);
    let (w, h) = (BAR_W as f64, 16.0);
    let mut scene = VelloScene2d::new();
    let mut rect = |from: f64, to: f64, c: Rgb| {
        scene.fill(
            peniko::Fill::NonZero,
            kurbo::Affine::IDENTITY,
            theme::vello(c),
            None,
            &kurbo::RoundedRect::new(-w / 2.0 + from, -h / 2.0, -w / 2.0 + to, h / 2.0, 4.0),
        );
    };
    rect(0.0, w, [40, 36, 48]);
    let colour = if block > 0 { theme::BLOCK } else { theme::HP };
    let doomed = doomed.clamp(0, hp.max(0));
    let kept = frac(hp - doomed) * w;
    let all = frac(hp) * w;
    rect(0.0, kept, colour);
    if doomed > 0 {
        rect(kept, all, [255, 210, 160]);
    }
    ctx.commands
        .spawn((Drawn, scene, Transform::from_translation(at)));
    if block > 0 {
        ctx.text(
            txt(block.to_string())
                .size(15.0)
                .bold()
                .color([15, 13, 20])
                .left(),
            Vec2::new(at.x - BAR_W / 2.0 + 6.0, at.y),
        );
    }
}

/// Where card `i` of a hand of `n` rests.
pub fn hand_spot(i: usize, n: usize) -> Vec2 {
    Vec2::new(hand_slot(i, n), HAND_BOTTOM + CARD_H * CARD_SCALE / 2.0)
}

/// Where enemy `i` stands, with `also` standing too (those that fell a moment ago).
pub fn enemy_spot(c: &gloam_core::combat::Combat, i: usize, also: &[usize]) -> Vec2 {
    let standing: Vec<usize> = (0..c.enemies.len())
        .filter(|&j| c.enemies[j].is_alive() || also.contains(&j))
        .collect();
    let n = standing.iter().position(|&j| j == i).unwrap_or(0);
    Vec2::new(
        100.0 + 250.0 * (n as f32 - (standing.len() as f32 - 1.0) / 2.0),
        120.0,
    )
}

pub fn draw(ctx: &mut Ctx) {
    let Some(fight) = &ctx.session.combat else {
        return;
    };
    let c = &fight.combat;
    let aiming = fight.targeting.is_some();
    let over = fight.is_over();
    // Esc and the right button stop aiming, and a pointer that leaves the hand lets it rest.
    ctx.pointer.back = aiming.then_some(Command::Combat(CombatCommand::CancelTargeting));
    ctx.pointer.away = (!aiming).then_some(Command::Combat(CombatCommand::HoverAway));
    let fonts = ctx.fonts;
    let through = c.attacks_getting_through();

    // The enemies, in a row across the upper right.
    let living: Vec<usize> = (0..c.enemies.len())
        .filter(|&i| c.enemies[i].is_alive())
        .collect();
    for (n, &i) in living.iter().enumerate() {
        let e = &c.enemies[i];
        let x = 100.0 + 250.0 * (n as f32 - (living.len() as f32 - 1.0) / 2.0);
        // Foes you can aim at stand a little taller while you are aiming.
        let scale = if aiming { 1.1 } else { 1.0 };
        let mut enemy = ctx.commands.spawn((
            (
                Drawn,
                crate::enemy_art::enemy_art(e.kind),
                Transform::from_xyz(x, 100.0, 10.0).with_scale(Vec3::splat(scale)),
            ),
            Reach(Vec2::new(100.0, 100.0) * scale),
        ));
        enemy.insert(Hover(Command::Tip(Some(Tip::Enemy(i)))));
        if aiming {
            enemy.insert(Click(Command::Combat(CombatCommand::AimAndConfirm(i))));
        }
        let hurts = through.get(i).copied().unwrap_or(false);
        let attacking = c.intent_shown(i, e.intent).attack.is_some();
        let intent_color = match (attacking, hurts) {
            (true, true) => theme::ATTACK,
            (true, false) => [140, 70, 70],
            _ => theme::TEXT,
        };
        enemy.with_children(|p| {
            p.spawn(
                txt(enemy_label(c, i))
                    .size(24.0)
                    .bold()
                    .wrap(300.0)
                    .at(0.0, 140.0)
                    .build(fonts),
            );
            p.spawn(
                txt(enemy_intent_text(c, i, e).replace(" \u{b7} ", ", "))
                    .size(16.0)
                    .color(intent_color)
                    .wrap(300.0)
                    .at(0.0, 103.0)
                    .build(fonts),
            );
        });
        let preview = fight.target_preview(i).filter(|_| aiming);
        let doomed = preview.map_or(0, |(shown, _, hits)| {
            damage_through_block(shown, hits, e.block)
        });
        bar(
            ctx,
            Vec3::new(x, -35.0, 11.0),
            e.hp,
            e.max_hp,
            e.block,
            doomed,
        );
        ctx.text(
            txt(format!("HP {}/{}", e.hp, e.max_hp))
                .size(18.0)
                .color(theme::HP),
            Vec2::new(if preview.is_some() { x - 55.0 } else { x }, -60.0),
        );
        let statuses = statuses_text(&e.statuses);
        if !statuses.trim().is_empty() {
            ctx.text(txt(statuses).size(17.0).wrap(240.0), Vec2::new(x, -84.0));
        }
        if let Some((shown, printed, hits)) = preview {
            let color = if shown > printed {
                theme::GOOD
            } else if shown < printed {
                theme::BAD
            } else {
                theme::TEXT
            };
            ctx.text(
                txt(takes_text(shown, hits)).size(20.0).bold().color(color),
                Vec2::new(x + 60.0, -60.0),
            );
        }
    }

    // You, on the left, with your health and the Energy to spend.
    ctx.commands.spawn((
        picture(ctx.assets, "player.svg", Vec3::new(-360.0, 90.0, 10.0), 1.1),
        Reach(Vec2::new(70.0, 100.0)),
        Hover(Command::Tip(Some(Tip::Player))),
    ));
    bar(
        ctx,
        Vec3::new(-360.0, -35.0, 11.0),
        c.player.hp,
        c.player.max_hp,
        c.player.block,
        0,
    );
    ctx.text(
        txt(format!("HP {}/{}", c.player.hp, c.player.max_hp))
            .size(18.0)
            .color(theme::HP),
        Vec2::new(-360.0, -60.0),
    );
    let statuses = statuses_text(&c.player.statuses);
    if !statuses.trim().is_empty() {
        ctx.text(
            txt(statuses).size(17.0).wrap(300.0),
            Vec2::new(-360.0, -84.0),
        );
    }
    if let Some(mush) = c.mush() {
        ctx.commands.spawn((
            Drawn,
            Transform::from_xyz(-240.0, 40.0, 12.0),
            Visibility::default(),
            Reach(Vec2::new(80.0, 20.0)),
            Hover(Command::Tip(Some(Tip::Mush))),
        ));
        ctx.text(
            txt(format!("Mush {}/{}", mush.hp, mush.max_hp))
                .size(20.0)
                .bold()
                .color(theme::GOOD),
            Vec2::new(-240.0, 40.0),
        );
    }

    // The Energy, the draw pile at the left; End turn, the discard and exhaust piles at the
    // right.
    ctx.commands
        .spawn((
            picture(ctx.assets, "orb.svg", Vec3::new(-565.0, 60.0, 10.0), 1.0),
            Reach(Vec2::splat(45.0)),
            Hover(Command::Tip(Some(Tip::Energy))),
        ))
        .with_children(|p| {
            p.spawn(
                txt(format!("{}/{}", c.player.energy, c.energy_per_turn()))
                    .size(34.0)
                    .build(fonts),
            );
        });
    let pile = Vec2::new(150.0, 40.0);
    ctx.button_tip(
        &format!("Draw {}", c.draw.len()),
        (Vec2::new(-545.0, -20.0), pile, theme::DIM),
        Some(Command::OpenPile(0)),
        Tip::Pile(PileKind::Draw),
    );
    ctx.button_tip(
        &format!("Discard {}", c.discard.len()),
        (Vec2::new(545.0, -35.0), pile, theme::DIM),
        Some(Command::OpenPile(1)),
        Tip::Pile(PileKind::Discard),
    );
    if !c.exhaust.is_empty() {
        ctx.button_tip(
            &format!("Exhaust {}", c.exhaust.len()),
            (Vec2::new(545.0, -83.0), pile, theme::STATUS),
            Some(Command::OpenPile(2)),
            Tip::Pile(PileKind::Exhaust),
        );
    }
    ctx.button(
        "Log",
        Vec2::new(-545.0, -68.0),
        Vec2::new(150.0, 36.0),
        theme::DIM,
        Command::OpenViewer(Overlay::Log),
    );
    let can_end = c.phase == Phase::PlayerTurn;
    let end_edge = if can_end { theme::ACCENT } else { theme::DIM };
    ctx.button_tip(
        "End turn",
        (Vec2::new(545.0, 20.0), Vec2::new(170.0, 56.0), end_edge),
        Some(Command::Combat(CombatCommand::EndTurn)),
        Tip::EndTurn,
    );

    // The hand. The card the pointer is on is lifted and shown whole.
    let n = c.hand.len();
    let lifted = fight.focused.then_some(fight.selected);
    let discarding = matches!(c.phase, Phase::Discarding { .. });
    for (i, card) in c.hand.iter().enumerate() {
        let def = card.def();
        let is_lifted = lifted == Some(i) && !over;
        let scale = if is_lifted { LIFTED_SCALE } else { CARD_SCALE };
        let y = HAND_BOTTOM + CARD_H * scale / 2.0 + if is_lifted { 20.0 } else { 0.0 };
        let z = if is_lifted { 100.0 } else { 20.0 + i as f32 };
        let aiming_elsewhere = fight
            .targeting
            .is_some_and(|t| t.incense.is_some() || t.hand_index != i);
        let face = Face {
            art: Some(card.card_ref()),
            name: def.display_name(),
            cost: c.cost_of(card).to_string(),
            rules: plain(&fight.card_segments(i)),
            tint: if discarding {
                theme::BAD
            } else {
                super::card_tint(def.kind)
            },
            usable: fight.card_usable(i) && !aiming_elsewhere,
        };
        ctx.card(&face, Vec3::new(hand_slot(i, n), y, z), scale)
            .insert((
                Click(Command::Combat(CombatCommand::Play(i))),
                Hover(Command::Combat(CombatCommand::HoverCard(i))),
            ));
    }

    // What is being asked of you.
    let mut keys: Vec<(KeyCode, Command)> = Vec::new();
    let cmd = |c: CombatCommand| Command::Combat(c);
    let offered = fight.offered();
    let step = |d: i32| {
        if aiming {
            cmd(CombatCommand::MoveTarget(d))
        } else if offered.is_some() {
            cmd(CombatCommand::MoveOffer(d))
        } else {
            cmd(CombatCommand::MoveSelection(d))
        }
    };
    keys.push((KeyCode::ArrowLeft, step(-1)));
    keys.push((KeyCode::ArrowRight, step(1)));
    keys.push((
        KeyCode::Enter,
        if over {
            Command::LeaveFight
        } else if aiming {
            cmd(CombatCommand::ConfirmTarget)
        } else if offered.is_some() {
            cmd(CombatCommand::ChooseOffered(fight.offer_cursor))
        } else {
            cmd(CombatCommand::PlaySelected)
        },
    ));
    if over {
        keys.push((KeyCode::Space, Command::LeaveFight));
    }
    keys.push((KeyCode::KeyE, cmd(CombatCommand::EndTurn)));
    for (i, k) in [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
        KeyCode::Digit7,
        KeyCode::Digit8,
        KeyCode::Digit9,
    ]
    .into_iter()
    .enumerate()
    .take(n)
    {
        keys.push((k, cmd(CombatCommand::Select(i))));
    }
    let picking_incense = c.phase == Phase::PickingIncense;
    for (slot, k) in [KeyCode::F1, KeyCode::F2, KeyCode::F3]
        .into_iter()
        .enumerate()
    {
        if ctx.session.incense_in(slot).is_some() {
            keys.push((
                k,
                cmd(if picking_incense {
                    CombatCommand::PickIncense(slot)
                } else {
                    CombatCommand::UseIncense { slot, target: None }
                }),
            ));
        }
    }
    ctx.pointer.keys.extend(keys);

    if let Some(choices) = offered {
        ctx.shade();
        for (i, id) in choices.into_iter().enumerate() {
            let card = gloam_core::card::CardRef::new(id);
            let def = card.def();
            let face = Face {
                art: Some(card),
                name: def.display_name(),
                cost: def.cost_label(),
                rules: card_rules(card),
                tint: super::card_tint(def.kind),
                usable: true,
            };
            let at = Vec3::new(-250.0 + 250.0 * i as f32, -10.0, ctx.layer + 5.0);
            let scale = if i == fight.offer_cursor { 0.95 } else { 0.8 };
            ctx.card(&face, at, scale).insert((
                Click(Command::Combat(CombatCommand::ChooseOffered(i))),
                Hover(Command::Combat(CombatCommand::HoverOffer(i))),
            ));
        }
    }
    if let Some(p) = fight.prompt() {
        let color = if p.kind == PromptKind::Discarding {
            theme::BAD
        } else {
            theme::SELECT
        };
        let text = format!("{}   {}", p.tag, p.text);
        let layer = ctx.layer;
        ctx.commands.spawn(crate::ui::panel(
            Vec2::new(940.0, 46.0),
            theme::PANEL,
            color,
            14.0,
            Vec3::new(0.0, 285.0, layer + 2.0),
        ));
        ctx.text(
            txt(text).size(22.0).bold().color(color),
            Vec2::new(0.0, 285.0),
        );
    }
    if over {
        let won = c.phase == Phase::Won;
        let (title, sub) = fight_banner(won, fight.kind);
        let color = if won { theme::GOOD } else { theme::BAD };
        ctx.shade();
        ctx.dialog(Vec2::new(620.0, 340.0), title);
        ctx.text(txt(sub).size(26.0), Vec2::new(0.0, 40.0));
        ctx.text(
            txt(format!("HP {}/{}", c.player.hp, ctx.session.run.max_hp))
                .size(24.0)
                .color(theme::HP),
            Vec2::new(0.0, -5.0),
        );
        ctx.button(
            "Continue",
            Vec2::new(0.0, -85.0),
            Vec2::new(240.0, 60.0),
            color,
            Some(Command::LeaveFight),
        );
    }
}
