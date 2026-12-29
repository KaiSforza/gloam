//! The pointer and the keyboard: what is under the pointer, and what a click or a key does.
//!
//! A screen marks what can be acted on with [`Click`] and [`Hover`] and a [`Reach`]; this
//! finds the one on top and sends its command. It knows nothing of any screen.

use crate::app::{Game, Happened, Pointer, run};
use crate::ui::{Click, Hover, Reach};
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::mouse::MouseWheel;
use bevy::prelude::*;
use gloam_middle::command::Command;
use gloam_middle::session::{Overlay, Screen};

// A system takes what it reads as parameters, and there are many of them.
#[allow(clippy::too_many_arguments)]
pub fn point(
    buttons: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    windows: Query<&Window>,
    cameras: Query<(&Camera, &GlobalTransform), With<Camera2d>>,
    things: Query<(&Reach, &GlobalTransform, Option<&Click>, Option<&Hover>)>,
    mut wheel: MessageReader<MouseWheel>,
    time: Res<Time>,
    mut pointer: ResMut<Pointer>,
    mut game: ResMut<Game>,
    mut happened: ResMut<Happened>,
) {
    // The wheel scrolls the log, when it is open.
    for turn in wheel.read() {
        let up = turn.y > 0.0;
        if game.0.viewer.open == Some(Overlay::Log) {
            let by = if up { 3 } else { -3 };
            run(&mut game, &mut happened, Command::ScrollLog(by));
        } else if game.0.screen() == Screen::Library {
            let step = if game.0.library.tab == gloam_middle::session::LibTab::Cards {
                gloam_middle::session::LibraryScreen::CARD_COLS as i32
            } else {
                1
            };
            let by = if up { -step } else { step };
            run(&mut game, &mut happened, Command::LibraryMove(by));
        } else if game.0.screen() == Screen::History {
            let by = if up { -3 } else { 3 };
            run(&mut game, &mut happened, Command::HistoryMove(by));
        }
    }
    if (keys.just_pressed(KeyCode::Escape) || buttons.just_pressed(MouseButton::Right))
        && let Some(cmd) = pointer.back
    {
        run(&mut game, &mut happened, cmd);
    }
    for &(key, cmd) in &pointer.keys.clone() {
        if keys.just_pressed(key) {
            run(&mut game, &mut happened, cmd);
        }
    }
    if let Some((cmd, left)) = pointer.waiting {
        if left <= time.delta_secs() {
            pointer.waiting = None;
            run(&mut game, &mut happened, cmd);
        } else {
            pointer.waiting = Some((cmd, left - time.delta_secs()));
        }
    }
    let Ok(window) = windows.single() else {
        return;
    };
    // With the pointer outside the window there is nothing to react to.
    let Some(cursor) = window.cursor_position() else {
        return;
    };
    let Ok((camera, camera_at)) = cameras.single() else {
        return;
    };
    let Ok(point) = camera.viewport_to_world_2d(camera_at, cursor) else {
        return;
    };
    // The one on top is the one nearest the camera.
    let over = things
        .iter()
        .filter(|(reach, at, _, _)| {
            let d = point - at.translation().truncate();
            d.x.abs() <= reach.0.x && d.y.abs() <= reach.0.y
        })
        .max_by(|a, b| a.1.translation().z.total_cmp(&b.1.translation().z));

    let hover = over.and_then(|(_, _, _, hover)| hover).map(|h| h.0);
    if hover != pointer.hovering {
        pointer.hovering = hover;
        pointer.waiting = None;
        // An explanation waits as long as the Explanations setting says.
        let delay = [0.0, 0.3, 0.8][game.0.options.at[1].min(2)];
        match (hover, pointer.away) {
            (Some(cmd @ Command::Tip(Some(_))), _) if delay > 0.0 => {
                pointer.waiting = Some((cmd, delay));
            }
            (Some(cmd), _) | (None, Some(cmd)) => run(&mut game, &mut happened, cmd),
            (None, None) => {}
        }
    }
    if buttons.just_pressed(MouseButton::Left)
        && let Some((_, _, Some(click), _)) = over
    {
        run(&mut game, &mut happened, click.0);
    }
}

/// Typing into the seed field: characters go into it, Backspace takes one out, Enter sets it.
/// (Esc gives up, as the screen's back key.)
pub fn type_seed(
    mut typed: MessageReader<KeyboardInput>,
    mut game: ResMut<Game>,
    mut happened: ResMut<Happened>,
) {
    let searching = game.0.history.searching;
    let editing = game.0.menu.editing.is_some() || searching;
    for key in typed.read() {
        if !editing || !key.state.is_pressed() {
            continue;
        }
        let cmd = match &key.logical_key {
            Key::Character(s) => s.chars().next().map(|c| {
                if searching {
                    Command::SearchChar(c)
                } else {
                    Command::SeedChar(c)
                }
            }),
            Key::Backspace if searching => Some(Command::SearchBackspace),
            Key::Backspace => Some(Command::SeedBackspace),
            Key::Enter if searching => Some(Command::SearchDone),
            Key::Enter => Some(Command::CommitSeed),
            _ => None,
        };
        if let Some(cmd) = cmd {
            run(&mut game, &mut happened, cmd);
        }
    }
}
