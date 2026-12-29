//! Drawing the fight: the camera, and a scene built again from the `Session` whenever the
//! game changes. Nothing is kept between frames but the game, so the screen can't drift
//! from it.

use crate::{Game, Reach, Target};
use bevy::prelude::*;
use bevy_vello::prelude::*;
use gloam_middle::play_text::{enemy_intent_text, plain, player_text, statuses_text};
use gloam_middle::text::enemy_label;

const CARD_W: f32 = 240.0;
const CARD_H: f32 = 340.0;
/// How much of a neighbour a card covers in the hand.
const OVERLAP: f32 = 50.0;
/// The view is always this tall (and as wide as the window is), so the layout looks the same
/// at any resolution.
const VIEW_H: f32 = 720.0;
const VIEW_W: f32 = 1280.0;
/// How big a card is drawn at rest, and when it is lifted.
const CARD_SCALE: f32 = 0.7;
const LIFTED_SCALE: f32 = 0.9;
/// The bottom edge of the hand.
const HAND_BOTTOM: f32 = -VIEW_H / 2.0 + 20.0;

/// Everything this module draws, so it can all be cleared and drawn again.
#[derive(Component)]
pub struct Drawn;

pub fn camera(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: bevy::camera::ScalingMode::FixedVertical {
                viewport_height: VIEW_H,
            },
            ..OrthographicProjection::default_2d()
        }),
        VelloView,
    ));
}

/// Where hand card `i` of `n` rests: centred, in a row along the bottom. The cards overlap
/// more as the hand grows, to stay inside the view.
fn hand_slot(i: usize, n: usize) -> f32 {
    let card = CARD_W * CARD_SCALE;
    let room = VIEW_W - card - 80.0;
    let step = (card - OVERLAP * CARD_SCALE).min(room / n.saturating_sub(1).max(1) as f32);
    let width = step * n.saturating_sub(1) as f32;
    -width / 2.0 + step * i as f32
}

/// A piece of centred text, `at` from its parent's centre (up is positive), wrapped at
/// `width` when given.
fn text(value: impl Into<String>, size: f32, width: Option<f32>, at: (f32, f32)) -> impl Bundle {
    (
        VelloText2d {
            value: value.into(),
            style: VelloTextStyle {
                font_size: size,
                ..default()
            },
            max_advance: width,
            text_align: VelloTextAlign::Start,
        },
        VelloTextAnchor::Center,
        Transform::from_xyz(at.0, at.1, 1.0),
    )
}

/// A vector picture at `at`, `scale` times its own size, in front of what has a lower `z`.
fn picture(assets: &AssetServer, file: &'static str, at: Vec3, scale: f32) -> impl Bundle {
    (
        Drawn,
        VelloSvg2d(assets.load(file)),
        VelloSvgAnchor::Center,
        Transform::from_translation(at).with_scale(Vec3::splat(scale)),
    )
}

/// Draw the fight again whenever the game changed.
pub fn draw(
    mut commands: Commands,
    assets: Res<AssetServer>,
    game: Res<Game>,
    old: Query<Entity, With<Drawn>>,
) {
    if !game.is_changed() {
        return;
    }
    old.iter().for_each(|e| commands.entity(e).despawn());
    let Some(fight) = &game.0.combat else {
        return;
    };
    let c = &fight.combat;
    let aiming = fight.targeting.is_some();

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
        commands
            .spawn((
                picture(&assets, "enemy.svg", Vec3::new(x, 140.0, 10.0), scale),
                Target::Enemy(i),
                Reach(Vec2::new(100.0, 100.0) * scale),
            ))
            .with_children(|p| {
                p.spawn(text(enemy_label(c, i), 24.0, Some(240.0), (0.0, 130.0)));
                p.spawn(text(
                    format!("{}/{}{block}{}", e.hp, e.max_hp, statuses_text(&e.statuses)),
                    22.0,
                    Some(240.0),
                    (0.0, -120.0),
                ));
                p.spawn(text(
                    enemy_intent_text(c, i, e).replace(" \u{b7} ", ", "),
                    18.0,
                    Some(240.0),
                    (0.0, -170.0),
                ));
            });
    }

    // You, on the left, with what you have and the Energy to spend.
    commands
        .spawn(picture(
            &assets,
            "player.svg",
            Vec3::new(-420.0, 90.0, 10.0),
            1.1,
        ))
        .with_children(|p| {
            p.spawn(text(player_text(c), 20.0, Some(300.0), (0.0, -135.0)));
        });
    commands
        .spawn(picture(
            &assets,
            "orb.svg",
            Vec3::new(-560.0, -190.0, 10.0),
            1.0,
        ))
        .with_children(|p| {
            p.spawn(text(c.player.energy.to_string(), 44.0, None, (0.0, 0.0)));
        });

    // The end of the turn, on the right.
    commands
        .spawn((
            picture(&assets, "button.svg", Vec3::new(540.0, -60.0, 10.0), 0.8),
            Target::EndTurn,
            Reach(Vec2::new(80.0, 26.0)),
        ))
        .with_children(|p| {
            p.spawn(text("End turn", 28.0, None, (0.0, 0.0)));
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
        commands
            .spawn((
                picture(&assets, "card.svg", Vec3::new(hand_slot(i, n), y, z), scale),
                Target::Card(i),
                Reach(Vec2::new(CARD_W, CARD_H) / 2.0 * scale),
            ))
            .with_children(|p| {
                // Text is drawn by Vello too, in the same pass as the card, so it can't end
                // up under it.
                p.spawn(text(def.display_name(), 26.0, None, (12.0, 126.0)));
                p.spawn(text(
                    c.cost_of(card).to_string(),
                    34.0,
                    None,
                    (-80.0, 130.0),
                ));
                p.spawn(text(rules, 20.0, Some(200.0), (0.0, -50.0)));
            });
    }
}
