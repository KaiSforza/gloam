//! A first look at the game in Bevy: the opening hand of a Haunter fight, drawn from vector
//! art, and a click that plays a card through the same `Session` the terminal uses.
//!
//! This holds no game logic and no sentences about the game: the numbers and words come from
//! `gloam-middle`, and every action is a `Session` call.

use bevy::prelude::*;
use bevy_vello::{VelloPlugin, prelude::*};
use gloam_core::character::Character;
use gloam_core::seed::Seed;
use gloam_middle::play_text::plain;
use gloam_middle::session::Session;

const CARD_W: f32 = 240.0;
const CARD_H: f32 = 340.0;
/// How much of a neighbour a card covers in the hand.
const OVERLAP: f32 = 50.0;

/// The game being played.
#[derive(Resource)]
struct Game(Session);

/// Everything drawn for the hand, so it can be cleared and drawn again after a command.
#[derive(Component)]
struct HandView;

/// Where a card in the hand is, and which one it is (0-based).
#[derive(Component)]
struct HandCard {
    index: usize,
}

fn main() {
    let seed: Seed = "3JTR-5BWM".parse().expect("a valid seed");
    let mut session = Session::new(seed);
    session.menu.character = Character::Haunter;
    session.start_run();
    // The first Ancient, then the first fight.
    session.choose_numbered(1);
    session.enter_node_numbered(1);

    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Gloam".into(),
                resolution: (1280, 720).into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(VelloPlugin::default())
        .insert_resource(Game(session))
        .insert_resource(ClearColor(Color::srgb(0.06, 0.05, 0.08)))
        .add_systems(Startup, setup)
        .add_systems(Update, (click_to_play, draw_hand).chain())
        .add_systems(Update, screenshot_and_quit)
        .run();
}

/// With GLOAM_SHOT=path, save the window to that file after a moment and quit: a way to see
/// what is drawn without a person at the screen.
fn screenshot_and_quit(
    mut commands: Commands,
    mut frames: Local<u32>,
    mut exit: MessageWriter<AppExit>,
) {
    let Ok(path) = std::env::var("GLOAM_SHOT") else {
        return;
    };
    *frames += 1;
    if *frames == 90 {
        commands
            .spawn(bevy::render::view::screenshot::Screenshot::primary_window())
            .observe(bevy::render::view::screenshot::save_to_disk(path));
    }
    if *frames == 150 {
        exit.write(AppExit::Success);
    }
}

/// The view is always 720 units tall (and as wide as the window is), so the layout looks
/// the same at any resolution.
const VIEW_H: f32 = 720.0;
const VIEW_W: f32 = 1280.0;
/// How big a card is drawn.
const CARD_SCALE: f32 = 0.7;

fn setup(mut commands: Commands) {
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

/// Where hand card `i` of `n` is: centred, in a row along the bottom of the view. The cards
/// overlap more as the hand grows, to stay inside it.
fn slot(i: usize, n: usize) -> Vec2 {
    let card = CARD_W * CARD_SCALE;
    let room = VIEW_W - card - 80.0;
    let step = (card - OVERLAP * CARD_SCALE).min(room / (n.saturating_sub(1).max(1)) as f32);
    let width = step * n.saturating_sub(1) as f32;
    let bottom = -VIEW_H / 2.0 + CARD_H * CARD_SCALE / 2.0 + 20.0;
    Vec2::new(-width / 2.0 + step * i as f32, bottom)
}

/// A click on a card plays it, at the first enemy.
fn click_to_play(
    buttons: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
    cameras: Query<(&Camera, &GlobalTransform), With<Camera2d>>,
    cards: Query<(&HandCard, &Transform)>,
    mut game: ResMut<Game>,
) {
    if !buttons.just_pressed(MouseButton::Left) {
        return;
    }
    let (Ok(window), Ok((camera, camera_at))) = (windows.single(), cameras.single()) else {
        return;
    };
    let Some(cursor) = window.cursor_position() else {
        return;
    };
    let Ok(point) = camera.viewport_to_world_2d(camera_at, cursor) else {
        return;
    };
    // The card on top is the one furthest right whose rectangle holds the point.
    let hit = cards
        .iter()
        .filter(|(_, t)| {
            let d = point - t.translation.truncate();
            d.x.abs() <= CARD_W / 2.0 * t.scale.x && d.y.abs() <= CARD_H / 2.0 * t.scale.y
        })
        .map(|(c, _)| c.index)
        .max();
    if let Some(index) = hit {
        let _ = game.0.play_numbered(index + 1, Some(1));
    }
}

/// A piece of centred text on a card, `at` from the card's centre (up is positive), wrapped at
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
            text_align: VelloTextAlign::Middle,
        },
        VelloTextAnchor::Center,
        Transform::from_xyz(at.0, at.1, 1.0),
    )
}

/// Draw the hand again whenever the game changed.
fn draw_hand(
    mut commands: Commands,
    assets: Res<AssetServer>,
    game: Res<Game>,
    old: Query<Entity, With<HandView>>,
) {
    if !game.is_changed() {
        return;
    }
    old.iter().for_each(|e| commands.entity(e).despawn());
    let Some(fight) = &game.0.combat else {
        return;
    };
    let n = fight.combat.hand.len();
    for (i, card) in fight.combat.hand.iter().enumerate() {
        let def = card.def();
        let at = slot(i, n);
        let cost = fight.combat.cost_of(card);
        let rules = plain(&fight.card_segments(i));
        commands
            .spawn((
                HandView,
                HandCard { index: i },
                VelloSvg2d(assets.load("card.svg")),
                VelloSvgAnchor::Center,
                Transform::from_translation(at.extend(i as f32))
                    .with_scale(Vec3::splat(CARD_SCALE)),
            ))
            .with_children(|p| {
                // Text is drawn by Vello too, in the same pass as the card, so it can't end
                // up under it.
                p.spawn(text(def.display_name(), 26.0, None, (12.0, 126.0)));
                p.spawn(text(cost.to_string(), 34.0, None, (-80.0, 130.0)));
                p.spawn(text(rules, 20.0, Some(200.0), (0.0, -50.0)));
            });
    }
}
