//! The game in Bevy: a fight, drawn from vector art, played through the same `Session` the
//! terminal uses.
//!
//! This holds no game logic and no sentences about the game: the numbers and words come from
//! `gloam-middle`, and every action is a `Command` sent to the `Session`.

mod scene;

use bevy::prelude::*;
use bevy_vello::VelloPlugin;
use gloam_core::character::Character;
use gloam_core::seed::Seed;
use gloam_middle::command::{CombatCommand, Command};
use gloam_middle::session::Session;

/// The game being played.
#[derive(Resource)]
struct Game(Session);

/// Something on the screen the pointer can act on.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
enum Target {
    Card(usize),
    Enemy(usize),
    EndTurn,
}

/// Half the size of a [`Target`]'s box, in view units, around its position.
#[derive(Component)]
struct Reach(Vec2);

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
        .add_systems(Startup, scene::camera)
        .add_systems(Update, (point, scene::draw).chain())
        .add_systems(Update, screenshot_and_quit)
        .run();
}

/// The pointer: what it is over, and what a click does. Hovering a card lifts it (the
/// session keeps which card is lifted); a click plays a card, aims at an enemy, or ends the
/// turn; a right click stops aiming.
fn point(
    buttons: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    windows: Query<&Window>,
    cameras: Query<(&Camera, &GlobalTransform), With<Camera2d>>,
    targets: Query<(&Target, &Reach, &GlobalTransform)>,
    mut game: ResMut<Game>,
) {
    // A look at the screen is not a change to the game: only a command is.
    let mut changed = false;
    let session = &mut game.bypass_change_detection().0;
    let mut send = |session: &mut Session, cmd: CombatCommand| {
        session.apply(Command::Combat(cmd));
        changed = true;
    };
    if keys.just_pressed(KeyCode::Escape) || buttons.just_pressed(MouseButton::Right) {
        send(session, CombatCommand::CancelTargeting);
    }
    // With the pointer outside the window there is nothing to react to: the hand stays as it is.
    if windows
        .single()
        .is_ok_and(|w| w.cursor_position().is_none())
    {
        if changed {
            game.set_changed();
        }
        return;
    }
    let over = (|| {
        let window = windows.single().ok()?;
        let (camera, camera_at) = cameras.single().ok()?;
        let point = camera
            .viewport_to_world_2d(camera_at, window.cursor_position()?)
            .ok()?;
        // The one on top is the one nearest the camera.
        targets
            .iter()
            .filter(|(_, reach, at)| {
                let d = point - at.translation().truncate();
                d.x.abs() <= reach.0.x && d.y.abs() <= reach.0.y
            })
            .max_by(|a, b| a.2.translation().z.total_cmp(&b.2.translation().z))
            .map(|(t, _, _)| *t)
    })();

    let Some(fight) = session.combat.as_ref() else {
        return;
    };
    let aiming = fight.targeting.is_some();
    let lifted = fight.focused.then_some(fight.selected);
    match over {
        Some(Target::Card(i)) if !aiming && lifted != Some(i) => {
            send(session, CombatCommand::HoverCard(i))
        }
        Some(Target::Card(_)) => {}
        _ if !aiming && lifted.is_some() => send(session, CombatCommand::HoverAway),
        _ => {}
    }
    if buttons.just_pressed(MouseButton::Left) {
        match over {
            Some(Target::Card(i)) => send(session, CombatCommand::Play(i)),
            Some(Target::Enemy(i)) if aiming => send(session, CombatCommand::AimAndConfirm(i)),
            Some(Target::EndTurn) => send(session, CombatCommand::EndTurn),
            _ => {}
        }
    }
    if changed {
        game.set_changed();
    }
}

/// With GLOAM_SHOT=path, save the window to that file after a moment and quit: a way to see
/// what is drawn without a person at the screen.
fn screenshot_and_quit(
    mut commands: Commands,
    mut frames: Local<u32>,
    mut exit: MessageWriter<AppExit>,
    mut game: ResMut<Game>,
) {
    let Ok(path) = std::env::var("GLOAM_SHOT") else {
        return;
    };
    *frames += 1;
    // GLOAM_HOVER=n puts the pointer on card n first (a card is lifted), by the same command.
    if *frames == 20
        && let Some(n) = std::env::var("GLOAM_HOVER")
            .ok()
            .and_then(|v| v.parse().ok())
    {
        game.0.apply(Command::Combat(CombatCommand::HoverCard(n)));
    }
    if *frames == 90 {
        commands
            .spawn(bevy::render::view::screenshot::Screenshot::primary_window())
            .observe(bevy::render::view::screenshot::save_to_disk(path));
    }
    if *frames == 150 {
        exit.write(AppExit::Success);
    }
}
