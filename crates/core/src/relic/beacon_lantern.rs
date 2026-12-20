use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::combat::Combat;
use crate::event::Combatant;
use crate::status::Status;

/// Keeper's Lantern, awakened by a Crucible.
pub struct BeaconLantern;

impl Relic for BeaconLantern {
    fn id(&self) -> RelicId {
        RelicId::BeaconLantern
    }
    fn name(&self) -> &'static str {
        "Beacon Lantern"
    }
    fn description(&self) -> &'static str {
        "The first card you play each turn costs 2 less."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Starter
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn icon(&self) -> char {
        '\u{f0a8}' // arrow-circle-left
    }

    fn on_turn_start(&self, c: &mut Combat) {
        c.apply_status(Combatant::Player, Status::FirstLight, 2);
    }
}
