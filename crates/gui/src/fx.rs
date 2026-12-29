//! What moves: words that float up from whoever was hit, healed or helped, as the fight's
//! events say they were. They are not part of a screen (which is drawn again after every
//! command), so they live on their own until they fade.

use crate::app::{Game, Happened};
use crate::screens::enemy_spot;
use crate::theme;
use crate::ui::{Fonts, txt};
use bevy::prelude::*;
use bevy_vello::prelude::*;
use gloam_core::event::Combatant;
use gloam_middle::event::GameEvent;
use gloam_middle::float::float_text;

/// Where the player stands, and so where what happens to them floats from.
const PLAYER_SPOT: Vec2 = Vec2::new(-360.0, 110.0);
/// How long a floating word lasts at normal speed, and how far it rises.
const LIFE: f32 = 1.1;
const RISE: f32 = 70.0;

/// A word floating up.
#[derive(Component)]
pub struct Float {
    age: f32,
    life: f32,
    from: Vec2,
    color: theme::Rgb,
}

/// How long things take: the animation setting (off, fast, normal) as a fraction of normal.
fn pace(game: &Game) -> Option<f32> {
    match game.0.options.at[0] {
        0 => None,
        1 => Some(0.55),
        _ => Some(1.0),
    }
}

/// Start the floating words for what just happened.
pub fn spawn(
    mut commands: Commands,
    mut happened: ResMut<Happened>,
    game: Res<Game>,
    fonts: Res<Fonts>,
) {
    if happened.0.is_empty() {
        return;
    }
    let events = std::mem::take(&mut happened.0);
    let (Some(pace), Some(fight)) = (pace(&game), game.0.combat.as_ref()) else {
        return;
    };
    let c = &fight.combat;
    // Those that fell in this very batch stood in their places a moment ago.
    let acted: Vec<usize> = events
        .iter()
        .filter_map(|e| match e {
            GameEvent::Combat(gloam_core::event::Event::Damage {
                target: Combatant::Enemy(i),
                ..
            }) => Some(*i),
            _ => None,
        })
        .collect();
    // Several words from one place are stacked, not piled on each other.
    let mut seen: Vec<(Combatant, usize)> = Vec::new();
    for event in &events {
        let GameEvent::Combat(event) = event else {
            continue;
        };
        let Some((who, text, tone)) = float_text(event) else {
            continue;
        };
        let n = seen.iter().filter(|(w, _)| *w == who).count();
        seen.push((who, n));
        let spot = match who {
            Combatant::Player => PLAYER_SPOT,
            Combatant::Enemy(i) => enemy_spot(c, i, &acted),
        };
        let from = spot + Vec2::new(0.0, 18.0 * n as f32);
        let color = theme::tone(tone);
        commands
            .spawn(
                txt(text)
                    .size(30.0)
                    .bold()
                    .color(color)
                    .at(from.x, from.y)
                    .build(&fonts),
            )
            .insert((
                Transform::from_translation(from.extend(600.0)),
                Float {
                    age: -0.12 * n as f32,
                    life: LIFE * pace,
                    from,
                    color,
                },
            ));
    }
}

/// Move the floating words up and fade them out.
pub fn float(
    time: Res<Time>,
    mut commands: Commands,
    mut words: Query<(Entity, &mut Float, &mut Transform, &mut VelloText2d)>,
) {
    for (id, mut f, mut at, mut text) in &mut words {
        f.age += time.delta_secs();
        if f.age >= f.life {
            commands.entity(id).despawn();
            continue;
        }
        let t = (f.age / f.life).max(0.0);
        // Quick at first, then settling.
        let rise = RISE * (1.0 - (1.0 - t) * (1.0 - t));
        at.translation = (f.from + Vec2::new(0.0, rise)).extend(600.0);
        // Whole for the first half, then fading.
        let a = if t < 0.5 { 1.0 } else { 2.0 * (1.0 - t) };
        let [r, g, b] = f.color;
        text.style.brush = peniko::Brush::Solid(peniko::Color::new([
            r as f32 / 255.0,
            g as f32 / 255.0,
            b as f32 / 255.0,
            a,
        ]));
    }
}
