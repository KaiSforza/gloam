use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::combat::Combat;
use crate::event::Combatant;
use crate::status::Status;

pub struct KeepersLantern;

impl Relic for KeepersLantern {
    fn id(&self) -> RelicId {
        RelicId::KeepersLantern
    }
    fn name(&self) -> &'static str {
        "Keeper's Lantern"
    }
    fn description(&self) -> &'static str {
        "The first card you play each turn costs 1 less."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Starter
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn icon(&self) -> char {
        '󰼙' // nf-md-oil_lamp
    }

    fn awakened(&self) -> Option<RelicId> {
        Some(RelicId::BeaconLantern)
    }

    fn on_turn_start(&self, c: &mut Combat) {
        c.apply_status(Combatant::Player, Status::FirstLight, 1);
    }
}
