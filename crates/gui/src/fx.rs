//! What moves: words that float up from whoever was hit, healed or helped, as the fight's
//! events say they were. They are not part of a screen (which is drawn again after every
//! command), so they live on their own until they fade.

use crate::app::{Game, Happened};
use crate::screens::{Face, card_tint, enemy_spot, hand_spot, spawn_card};
use crate::theme;
use crate::ui::{Drawn, Fonts, txt};
use bevy::prelude::*;
use bevy_vello::prelude::*;
use gloam_core::card::Card;
use gloam_core::event::{Combatant, Event};
use gloam_middle::event::GameEvent;
use gloam_middle::float::{banner_text, float_text};
use gloam_middle::play_text::card_rules;

/// Where the player stands, and so where what happens to them floats from.
const PLAYER_SPOT: Vec2 = Vec2::new(-360.0, 110.0);
/// How long a floating word lasts at normal speed, and how far it rises.
const LIFE: f32 = 1.1;
const RISE: f32 = 70.0;

/// The hand as it stood before the last command, so that a card that left it can be seen
/// leaving from where it was.
#[derive(Resource, Default)]
pub struct HandMemo(Vec<Card>);

/// A card in flight to where it goes.
#[derive(Component)]
pub struct Ghost {
    age: f32,
    life: f32,
    from: Vec2,
    to: Vec2,
    scales: (f32, f32),
}

const GHOST_LIFE: f32 = 0.35;
const FROM_SCALE: f32 = 0.7;
const TO_SCALE: f32 = 0.2;
const DISCARD_SPOT: Vec2 = Vec2::new(545.0, -35.0);
const DRAW_SPOT: Vec2 = Vec2::new(-815.0, -30.0);
const EXHAUST_SPOT: Vec2 = Vec2::new(0.0, 300.0);

/// A flash over someone who was hit, or an enemy shrinking away as it falls.
#[derive(Component)]
pub struct Fleeting {
    age: f32,
    life: f32,
    shrinks: bool,
    /// Where a lunging copy of an enemy stands, which it springs from and returns to.
    lunge: Option<Vec3>,
}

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
    assets: Res<AssetServer>,
    mut happened: ResMut<Happened>,
    mut memo: ResMut<HandMemo>,
    game: Res<Game>,
    fonts: Res<Fonts>,
) {
    let events = std::mem::take(&mut happened.0);
    let Some(fight) = game.0.combat.as_ref() else {
        memo.0.clear();
        return;
    };
    let c = &fight.combat;
    // What the hand was is kept for the next command, whatever this one did.
    let was = if events.is_empty() && !game.is_changed() {
        return;
    } else {
        std::mem::replace(&mut memo.0, c.hand.clone())
    };
    let Some(pace) = pace(&game) else {
        return;
    };
    if events.is_empty() {
        return;
    }
    ghosts(&mut commands, &assets, &fonts, &events, &was, c, pace);
    dealt(&mut commands, &assets, &fonts, &events, c, pace);
    hits(&mut commands, &events, c, pace);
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
    // A new turn is announced across the fight.
    for event in &events {
        if let GameEvent::Combat(event) = event
            && let Some(text) = banner_text(event)
        {
            let from = Vec2::new(0.0, 420.0);
            commands
                .spawn(
                    txt(text)
                        .size(64.0)
                        .bold()
                        .color(theme::TEXT)
                        .at(from.x, from.y)
                        .build(&fonts),
                )
                .insert((
                    Transform::from_translation(from.extend(600.0)),
                    Float {
                        age: 0.0,
                        life: 1.4 * pace,
                        from,
                        color: theme::TEXT,
                    },
                ));
        }
    }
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

/// Cards that left the hand go where they were going, small and quick.
fn ghosts(
    commands: &mut Commands,
    assets: &AssetServer,
    fonts: &Fonts,
    events: &[GameEvent],
    was: &[Card],
    c: &gloam_core::combat::Combat,
    pace: f32,
) {
    let mut taken = vec![false; was.len()];
    for event in events {
        let GameEvent::Combat(event) = event else {
            continue;
        };
        let (card, to) = match event {
            Event::CardPlayed { card, target } => (
                card,
                match target {
                    Some(i) => enemy_spot(c, *i, &[*i]),
                    None => Vec2::new(0.0, 60.0),
                },
            ),
            Event::CardDiscarded { card } => (card, DISCARD_SPOT),
            Event::CardExhausted { card } => (card, EXHAUST_SPOT),
            _ => continue,
        };
        let Some(i) = (0..was.len()).find(|&i| !taken[i] && was[i] == *card) else {
            continue;
        };
        taken[i] = true;
        let from = hand_spot(i, was.len());
        let def = card.def();
        let face = Face {
            art: Some(card.card_ref()),
            name: def.display_name(),
            cost: def.cost_label(),
            rules: card_rules(card.card_ref()),
            tint: card_tint(def.kind),
            usable: true,
        };
        spawn_card(
            commands,
            assets,
            fonts,
            &face,
            from.extend(590.0),
            FROM_SCALE,
        )
        .remove::<Drawn>()
        .insert((Ghost {
            age: -0.05 * (i as f32).min(6.0) * pace,
            life: GHOST_LIFE * pace,
            from,
            to,
            scales: (FROM_SCALE, TO_SCALE),
        },));
    }
}

/// Cards just drawn fly in from the draw pile to where they rest.
fn dealt(
    commands: &mut Commands,
    assets: &AssetServer,
    fonts: &Fonts,
    events: &[GameEvent],
    c: &gloam_core::combat::Combat,
    pace: f32,
) {
    let drawn: Vec<&Card> = events
        .iter()
        .filter_map(|e| match e {
            GameEvent::Combat(Event::CardDrawn { card }) => Some(card),
            _ => None,
        })
        .collect();
    let n = c.hand.len();
    for (k, card) in drawn.iter().enumerate() {
        let Some(i) = (n + k).checked_sub(drawn.len()) else {
            continue;
        };
        if i >= n {
            continue;
        }
        let def = card.def();
        let face = Face {
            art: Some(card.card_ref()),
            name: def.display_name(),
            cost: def.cost_label(),
            rules: card_rules(card.card_ref()),
            tint: card_tint(def.kind),
            usable: true,
        };
        let to = hand_spot(i, n);
        spawn_card(
            commands,
            assets,
            fonts,
            &face,
            DRAW_SPOT.extend(590.0),
            TO_SCALE,
        )
        .remove::<Drawn>()
        .insert((Ghost {
            age: -0.06 * k as f32 * pace,
            life: GHOST_LIFE * pace,
            from: DRAW_SPOT,
            to,
            scales: (TO_SCALE, crate::screens::CARD_SCALE),
        },));
    }
}

/// Fly the cards: quick off the mark, shrinking as they go.
pub fn fly(
    time: Res<Time>,
    mut commands: Commands,
    mut cards: Query<(Entity, &mut Ghost, &mut Transform)>,
) {
    for (id, mut g, mut at) in &mut cards {
        g.age += time.delta_secs();
        if g.age >= g.life {
            commands.entity(id).despawn();
            continue;
        }
        let t = (g.age / g.life).max(0.0);
        let e = 1.0 - (1.0 - t) * (1.0 - t);
        at.translation = g.from.lerp(g.to, e).extend(590.0);
        at.scale = Vec3::splat(g.scales.0 + (g.scales.1 - g.scales.0) * e);
    }
}

/// A flash over whoever lost health, and an enemy that fell shrinking away.
fn hits(commands: &mut Commands, events: &[GameEvent], c: &gloam_core::combat::Combat, pace: f32) {
    let mut lunges = 0;
    for event in events {
        let GameEvent::Combat(event) = event else {
            continue;
        };
        match event {
            Event::Damage {
                target, hp_loss, ..
            } if *hp_loss > 0 => {
                let (at, size) = match target {
                    Combatant::Player => (Vec2::new(-360.0, 90.0), Vec2::new(150.0, 220.0)),
                    Combatant::Enemy(i) => (
                        enemy_spot(c, *i, &acted_of(events)) - Vec2::new(0.0, 20.0),
                        Vec2::new(190.0, 220.0),
                    ),
                };
                let mut scene = VelloScene2d::new();
                let (w, h) = (size.x as f64 / 2.0, size.y as f64 / 2.0);
                scene.fill(
                    peniko::Fill::NonZero,
                    kurbo::Affine::IDENTITY,
                    peniko::Color::new([1.0, 1.0, 1.0, 0.28]),
                    None,
                    &kurbo::RoundedRect::new(-w, -h, w, h, 40.0),
                );
                commands.spawn((
                    scene,
                    Transform::from_translation(at.extend(580.0)),
                    Fleeting {
                        age: 0.0,
                        life: 0.14 * pace,
                        shrinks: false,
                        lunge: None,
                    },
                ));
            }
            Event::EnemyActed { enemy, .. } => {
                let at = enemy_spot(c, *enemy, &acted_of(events));
                let base = Vec3::new(at.x, 100.0, 575.0);
                lunges += 1;
                commands.spawn((
                    crate::enemy_art::enemy_art(c.enemies[*enemy].kind),
                    Transform::from_translation(base),
                    Fleeting {
                        age: -0.45 * (lunges - 1) as f32 * pace,
                        life: 0.3 * pace,
                        shrinks: false,
                        lunge: Some(base),
                    },
                ));
            }
            Event::EnemyDied { enemy } => {
                let at = enemy_spot(c, *enemy, &acted_of(events));
                commands
                    .spawn((
                        crate::enemy_art::enemy_art(c.enemies[*enemy].kind),
                        Transform::from_xyz(at.x, 100.0, 570.0),
                    ))
                    .insert(Fleeting {
                        age: 0.0,
                        life: 0.4 * pace,
                        shrinks: true,
                        lunge: None,
                    });
            }
            _ => {}
        }
    }
}

/// The enemies a batch of events says something of, which stood where they did a moment ago
/// even if they have fallen since.
fn acted_of(events: &[GameEvent]) -> Vec<usize> {
    events
        .iter()
        .filter_map(|e| match e {
            GameEvent::Combat(Event::Damage {
                target: Combatant::Enemy(i),
                ..
            }) => Some(*i),
            GameEvent::Combat(Event::EnemyDied { enemy }) => Some(*enemy),
            _ => None,
        })
        .collect()
}

/// Run the flashes and the falls.
pub fn fleet(
    time: Res<Time>,
    mut commands: Commands,
    mut things: Query<(Entity, &mut Fleeting, &mut Transform)>,
) {
    for (id, mut f, mut at) in &mut things {
        f.age += time.delta_secs();
        if f.age >= f.life {
            commands.entity(id).despawn();
        } else if let Some(base) = f.lunge {
            let t = (f.age / f.life).max(0.0);
            at.translation = base - Vec3::new(120.0 * (t * std::f32::consts::PI).sin(), 0.0, 0.0);
        } else if f.shrinks {
            at.scale = Vec3::splat(1.0 - f.age / f.life);
        }
    }
}
