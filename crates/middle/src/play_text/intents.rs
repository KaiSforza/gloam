//! Noticing that something changed what the enemies are about to do.

use super::enemy_text;
use crate::text::enemy_label;
use gloam_core::combat::Combat;
use gloam_core::status::Status;

/// What an enemy's intent comes to, to tell a new plan from a number that moved a little.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IntentShape {
    mv: String,
    /// The attack's total damage (damage times hits).
    damage: i32,
    flags: (bool, bool, bool, bool, bool),
    stunned: bool,
    /// Its Strength: a phase change raises it, which is a new plan even if the number moves
    /// little.
    strength: i32,
}

impl IntentShape {
    /// The same move, doing the same kinds of things, for a total damage within 2.
    fn is_small_change_to(&self, other: &IntentShape) -> bool {
        self.mv == other.mv
            && self.flags == other.flags
            && self.stunned == other.stunned
            && self.strength == other.strength
            && (self.damage - other.damage).abs() < 3
    }
}

/// What each living enemy is about to do: its place (from 0), how the screen words it, and
/// the shape of it.
pub type Intents = Vec<(usize, String, IntentShape)>;

pub fn intents(c: &Combat) -> Intents {
    c.enemies
        .iter()
        .enumerate()
        .filter(|(_, e)| e.is_alive())
        .map(|(i, e)| {
            let line = enemy_text(c, i, e);
            let next = line.split("next: ").last().unwrap_or_default().to_string();
            let it = c.intent(i);
            let shape = IntentShape {
                mv: e.intent.name().to_string(),
                damage: it.attack.map_or(0, |(d, h)| d * h as i32),
                flags: (it.block, it.debuff, it.buff, it.steal, it.summon),
                stunned: e.statuses.get(Status::Stunned) > 0,
                strength: e.statuses.get(Status::Strength),
            };
            (i, format!("{} {next}", enemy_label(c, i)), shape)
        })
        .collect()
}

/// The intents that changed between `before` and `now`, as numbered lines: the ones that
/// are a different move (or an attack that moved by 3 or more), then the ones that only
/// moved a little.
pub fn intents_moved(before: &Intents, now: &Intents) -> (Vec<String>, Vec<String>) {
    let moved = |small: bool| -> Vec<String> {
        now.iter()
            .filter_map(|(i, text, shape)| {
                let (_, was_text, was_shape) = before.iter().find(|(j, ..)| j == i)?;
                (was_text != text && was_shape.is_small_change_to(shape) == small)
                    .then(|| format!("{}. {text}", i + 1))
            })
            .collect()
    };
    (moved(false), moved(true))
}
