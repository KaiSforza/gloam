//! The pointer and the keyboard: what is under the pointer, and what a click or a key does.
//!
//! A screen marks what can be acted on with [`Click`] and [`Hover`] and a [`Reach`]; this
//! finds the one on top and sends its command. It knows nothing of any screen.

use crate::app::{Game, Happened, Pointer, run};
use crate::ui::{Click, Hover, Reach};
use bevy::prelude::*;

// A system takes what it reads as parameters, and there are many of them.
#[allow(clippy::too_many_arguments)]
pub fn point(
    buttons: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    windows: Query<&Window>,
    cameras: Query<(&Camera, &GlobalTransform), With<Camera2d>>,
    things: Query<(&Reach, &GlobalTransform, Option<&Click>, Option<&Hover>)>,
    mut pointer: ResMut<Pointer>,
    mut game: ResMut<Game>,
    mut happened: ResMut<Happened>,
) {
    if (keys.just_pressed(KeyCode::Escape) || buttons.just_pressed(MouseButton::Right))
        && let Some(cmd) = pointer.back
    {
        run(&mut game, &mut happened, cmd);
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
        match (hover, pointer.away) {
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
