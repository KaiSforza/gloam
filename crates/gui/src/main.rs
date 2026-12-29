//! The game in Bevy, played through the same `Session` the terminal uses.
//!
//! This holds no game logic and no sentences about the game: the numbers and words come from
//! `gloam-middle`, and every action is a `Command` sent to the `Session`.

mod app;
mod art;
mod enemy_art;
mod fx;
mod input;
mod screens;
mod theme;
mod ui;

use app::{Game, Happened, Pointer, Saves};
use bevy::prelude::*;
use bevy_vello::VelloPlugin;
use gloam_core::character::Character;
use gloam_core::map::NodeKind;
use gloam_core::seed::Seed;
use gloam_middle::command::{CombatCommand, Command};
use gloam_middle::session::{Session, Tip};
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

    // Saves and history. If they can't be kept the game still runs. The ways of looking at a
    // screen without clicking there (GLOAM_SEED, GLOAM_SHOT, GLOAM_DO) keep nothing on disk
    // and read nothing from it, unless GLOAM_KEEP is set.
    let looking = ["GLOAM_SEED", "GLOAM_SHOT", "GLOAM_DO"]
        .iter()
        .any(|k| std::env::var_os(k).is_some());
    let store = if looking && std::env::var_os("GLOAM_KEEP").is_none() {
        Store::open_in_memory().ok()
    } else {
        match gloam_store::db_path(None, |k| std::env::var_os(k)) {
            Ok(path) => Store::open(path).ok(),
            Err(_) => None,
        }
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
        // GLOAM_END=dead|won ends the run at once, for looking at the screen that follows.
        match std::env::var("GLOAM_END").as_deref() {
            Ok("dead") => {
                session.run.dead = true;
                session.run.hp = 0;
            }
            Ok("won") => {
                session.run.won = true;
                session.run.act_complete = true;
            }
            _ => {}
        }
        // GLOAM_GOTO=shop|rest|event|treasure|elite walks into the first room of that kind,
        // as if the way to it had been walked: for looking at the screen it opens.
        if let Ok(want) = std::env::var("GLOAM_GOTO") {
            let kind = match want.as_str() {
                "shop" => NodeKind::Shop,
                "rest" => NodeKind::Rest,
                "event" => NodeKind::Event,
                "treasure" => NodeKind::Treasure,
                _ => NodeKind::Elite,
            };
            let map = session.run.map.clone();
            let found = map.nodes.iter().enumerate().find_map(|(id, n)| {
                (n.kind == kind && n.floor > 0)
                    .then(|| map.nodes.iter().position(|p| p.next.contains(&id)))
                    .flatten()
                    .map(|from| (from, id))
            });
            if let Some((from, id)) = found {
                session.run.position = Some(from);
                session.run.visited.push(from);
                session.apply(Command::EnterNode(id));
            }
        }
    }

    // GLOAM_DO=a,b,c does these commands first, as a click would: StartRun, QuickPlay,
    // PickCharacter:n, EditSeed, Begin, Continue, OpenLibrary, OpenHistory, Choose:n (the nth
    // choice of the screen).
    for word in std::env::var("GLOAM_DO").unwrap_or_default().split(',') {
        let (name, n) = match word.split_once(':') {
            Some((name, n)) => (name, n.parse::<usize>().unwrap_or(0)),
            None => (word, 0),
        };
        let cmd = match name {
            "StartRun" => Command::StartRun,
            "QuickPlay" => Command::QuickPlay,
            "PickCharacter" => Command::PickCharacter(n),
            "EditSeed" => Command::EditSeed,
            "Begin" => Command::Begin,
            "Continue" => Command::Continue,
            "OpenSettings" => Command::OpenSettings,
            "Look" => Command::Look(Some(n)),
            "OpenDeck" => Command::OpenViewer(gloam_middle::session::Overlay::Deck),
            "OpenPile" => Command::OpenPile(n),
            "OpenLog" => Command::OpenViewer(gloam_middle::session::Overlay::Log),
            "Quit" => Command::Quit,
            "OpenMap" => Command::OpenViewer(gloam_middle::session::Overlay::Map),
            "LibraryTab" => Command::LibraryTab(n),
            "LibraryMove" => Command::LibraryMove(n as i32),
            "LibraryFilter" => Command::LibraryFilter(n),
            "BackToMenu" => Command::BackToMenu,
            "TipEnemy" => Command::Tip(Some(Tip::Enemy(n))),
            "TipPlayer" => Command::Tip(Some(Tip::Player)),
            "TipRelic" => Command::Tip(Some(Tip::Relic(n))),
            "TipEnergy" => Command::Tip(Some(Tip::Energy)),
            "OpenIncense" => Command::OpenIncense(n),
            "Play" => Command::Combat(CombatCommand::Play(n)),
            "Select" => Command::Combat(CombatCommand::Select(n)),
            "EndTurn" => Command::Combat(CombatCommand::EndTurn),
            "Leave" => Command::LeaveFight,
            "OpenLibrary" => Command::OpenLibrary,
            "OpenHistory" => Command::OpenHistory,
            "Choose" => {
                session.choose_numbered(n);
                continue;
            }
            _ => continue,
        };
        session.apply(cmd);
    }
    // GLOAM_FAKE_RUNS=n puts n made-up kept runs into the history, for looking at it.
    if let Some(n) = std::env::var("GLOAM_FAKE_RUNS")
        .ok()
        .and_then(|v| v.parse::<i64>().ok())
    {
        let rows = (0..n)
            .map(|i| gloam_middle::save::RunSummary {
                id: i,
                finished_at: 1_766_000_000 + i * 86_400,
                seed: "K7QM-X2PA".to_string(),
                won: i % 3 == 0,
                score: 300 + i * 37,
                secs: 900 + (i as u64) * 61,
                act: 1 + (i as u32 % 3),
                rooms: 5 + i as u32,
                enemies: 6,
                elites: 1,
                bosses: i as u32 % 2,
                hp: 20,
                max_hp: 70,
                gold: 120,
                mode: gloam_core::run::RunMode::Normal,
                lines: vec![("Rooms climbed".to_string(), "10 x 10".to_string(), 100)],
                deck: vec![
                    ("Cut".to_string(), false),
                    ("Cut".to_string(), true),
                    ("Shroud".to_string(), false),
                ],
                relics: vec!["Pale Wick".to_string()],
            })
            .collect();
        session.set_history(rows);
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
        .init_resource::<fx::HandMemo>()
        .insert_resource(ClearColor(theme::bevy(theme::PAGE)))
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (input::type_seed, input::point, screens::draw).chain(),
        )
        .add_systems(Update, (fx::float, fx::fly, fx::fleet))
        .add_systems(Update, fx::spawn.after(screens::draw))
        .add_systems(Update, (app::keep, app::leave).chain())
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
    // GLOAM_LATE=Play:n,EndTurn does these just before the picture, so that what they set
    // moving is in it.
    if *frames == 85
        && let Ok(late) = std::env::var("GLOAM_LATE")
    {
        for word in late.split(',') {
            let (name, n) = match word.split_once(':') {
                Some((name, n)) => (name, n.parse::<usize>().unwrap_or(0)),
                None => (word, 0),
            };
            let cmd = match name {
                "Play" => CombatCommand::Play(n),
                "Select" => CombatCommand::Select(n),
                "Aim" => CombatCommand::AimAndConfirm(n),
                "EndTurn" => CombatCommand::EndTurn,
                _ => continue,
            };
            app::run(&mut game, &mut happened, Command::Combat(cmd));
        }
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
