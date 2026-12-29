//! The game in Bevy, played through the same `Session` the terminal uses.
//!
//! This holds no game logic and no sentences about the game: the numbers and words come from
//! `gloam-middle`, and every action is a `Command` sent to the `Session`.

mod app;
mod input;
mod screens;
mod theme;
mod ui;

use app::{Game, Happened, Pointer, Saves};
use bevy::prelude::*;
use bevy_vello::VelloPlugin;
use gloam_core::character::Character;
use gloam_core::seed::Seed;
use gloam_middle::command::{CombatCommand, Command};
use gloam_middle::session::Session;
use gloam_middle::storage::Kept;
use gloam_store::Store;
use std::sync::Mutex;
use ui::{Fonts, VIEW_H, VIEW_W};

fn main() {
    // GLOAM_SEED=seed starts a run at once as the Haunter, GLOAM_NODE=n then walks into the
    // map's room n: a way to a screen without clicking there, for looking at it.
    let seed: Seed = std::env::var("GLOAM_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or_else(Seed::random);
    let mut session = Session::new(seed);

    // Saves and history. If they can't be kept the game still runs.
    let store = match gloam_store::db_path(None, |k| std::env::var_os(k)) {
        Ok(path) => Store::open(path).ok(),
        Err(_) => None,
    };
    if let Some(store) = &store {
        session.load(store);
    }
    if std::env::var("GLOAM_SEED").is_ok() {
        session.menu.character = Character::Haunter;
        session.start_run();
        session.choose_numbered(1);
        if let Some(n) = std::env::var("GLOAM_NODE")
            .ok()
            .and_then(|v| v.parse().ok())
        {
            session.enter_node_numbered(n);
        }
    }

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
        .insert_resource(Saves {
            store: Mutex::new(store),
            kept: Kept::default(),
        })
        .init_resource::<Happened>()
        .init_resource::<Pointer>()
        .insert_resource(ClearColor(theme::bevy(theme::PAGE)))
        .add_systems(Startup, setup)
        .add_systems(Update, (input::point, screens::draw).chain())
        .add_systems(Update, app::keep)
        .add_systems(Update, screenshot_and_quit)
        .run();
}

fn setup(mut commands: Commands, assets: Res<AssetServer>) {
    commands.insert_resource(Fonts {
        regular: assets.load("fonts/DejaVuSans.ttf"),
        bold: assets.load("fonts/DejaVuSans-Bold.ttf"),
    });
    // The view is never smaller than 1280 by 720, whatever the window is shaped like.
    commands.spawn((
        Camera2d,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: bevy::camera::ScalingMode::AutoMin {
                min_width: VIEW_W,
                min_height: VIEW_H,
            },
            ..OrthographicProjection::default_2d()
        }),
        bevy_vello::prelude::VelloView,
    ));
}

/// With GLOAM_SHOT=path, save the window to that file after a moment and quit: a way to see
/// what is drawn without a person at the screen. GLOAM_HOVER=n first puts the pointer on card
/// n, by the same command.
fn screenshot_and_quit(
    mut commands: Commands,
    mut frames: Local<u32>,
    mut exit: MessageWriter<AppExit>,
    mut game: ResMut<Game>,
    mut happened: ResMut<Happened>,
) {
    let Ok(path) = std::env::var("GLOAM_SHOT") else {
        return;
    };
    *frames += 1;
    if *frames == 20
        && let Some(n) = std::env::var("GLOAM_HOVER")
            .ok()
            .and_then(|v| v.parse().ok())
    {
        app::run(
            &mut game,
            &mut happened,
            Command::Combat(CombatCommand::HoverCard(n)),
        );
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
