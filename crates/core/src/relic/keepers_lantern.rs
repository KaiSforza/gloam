use super::{Rarity, Relic, RelicId};
use crate::card::CardDef;
use crate::character::Character;
use crate::combat::Combat;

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
        '\u{f06d}' // fire
    }

    fn cost_modifier(&self, c: &Combat, _card: &CardDef) -> i32 {
        if c.cards_played == 0 { -1 } else { 0 }
    }
}
