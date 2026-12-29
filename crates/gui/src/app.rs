//! The game being played and the plumbing around it: running commands, keeping saves, and
//! the pointer's state.

use bevy::prelude::*;
use gloam_middle::command::{CombatCommand, Command};
use gloam_middle::event::GameEvent;
use gloam_middle::session::Session;
use gloam_middle::storage::{Effect, Kept, run_effects_kept};
use gloam_store::Store;
use std::sync::Mutex;

/// The game being played.
#[derive(Resource)]
pub struct Game(pub Session);

/// What the last commands said happened, until an animation takes it.
#[derive(Resource, Default)]
pub struct Happened(pub Vec<GameEvent>);

/// What the pointer is doing, and what Esc and a right click mean on the screen drawn.
#[derive(Resource, Default)]
pub struct Pointer {
    /// What pointing at the thing under the pointer did (so it is done once).
    pub hovering: Option<Command>,
    /// Done when the pointer leaves everything that can be pointed at.
    pub away: Option<Command>,
    /// A hover held back by the Explanations setting, and the seconds still to wait.
    pub waiting: Option<(Command, f32)>,
    /// Esc and the right button.
    pub back: Option<Command>,
    /// Keys, and what each does on the screen drawn.
    pub keys: Vec<(KeyCode, Command)>,
}

/// Where saves and history are kept. Without a store the game runs and keeps nothing.
#[derive(Resource)]
pub struct Saves {
    /// Behind a lock because a database connection can move between threads but not be shared
    /// by them.
    pub store: Mutex<Option<Store>>,
    pub kept: Kept,
}

/// Do a command, as a player's click would: the game does it, the run is scored and saved
/// as it should be, and what happened is kept for the animations.
pub fn run(game: &mut Game, happened: &mut Happened, cmd: Command) {
    // A notice is read until the player does something else; pointing at things is not.
    let only_looking = matches!(
        cmd,
        Command::Tip(_)
            | Command::PeekRoom(_)
            | Command::Combat(
                CombatCommand::HoverCard(_)
                    | CombatCommand::HoverAway
                    | CombatCommand::HoverOffer(_)
            )
    );
    if !only_looking {
        game.0.notice = None;
    }
    let events = game.0.apply(cmd);
    game.0.after_input();
    happened.0.extend(events);
}

/// Count the time played, and write out what the game asks to have kept.
pub fn keep(time: Res<Time>, mut game: ResMut<Game>, mut saves: ResMut<Saves>) {
    // Time passing is not a change to the game, so nothing is drawn again for it.
    let session = &mut game.bypass_change_detection().0;
    session.add_play_time(time.delta().as_millis() as u64);
    let effects = session.take_effects();
    if effects.is_empty() {
        return;
    }
    let saves = &mut *saves;
    // A failure to save must never interrupt the game, so it is ignored.
    let mut store = saves.store.lock().unwrap_or_else(|e| e.into_inner());
    let history = match store.as_mut() {
        Some(store) => run_effects_kept(store, effects, &mut saves.kept),
        None => effects
            .iter()
            .any(|e| matches!(e, Effect::LoadHistory))
            .then(Vec::new),
    };
    if let Some(rows) = history {
        // Through the game itself, so that the screen is drawn again with them.
        game.0.set_history(rows);
    }
}

/// Close the window once the game says it is quit and what it asked to keep is written.
pub fn leave(game: Res<Game>, mut exit: MessageWriter<AppExit>) {
    if game.0.quit {
        exit.write(AppExit::Success);
    }
}
