use super::{Character, CharacterSpec};
use crate::card::CardId;
use crate::relic::RelicId;

pub struct Witch;

impl CharacterSpec for Witch {
    fn id(&self) -> Character {
        Character::Witch
    }
    fn name(&self) -> &'static str {
        "The Witch"
    }
    fn tagline(&self) -> &'static str {
        "Tend Mush and turn Spore into damage."
    }
    fn base_energy(&self) -> i32 {
        3
    }
    fn starting_hp(&self) -> i32 {
        64
    }
    fn starter_deck(&self) -> Vec<CardId> {
        let mut deck = vec![CardId::Stem; 4];
        deck.extend([CardId::Cap; 5]);
        deck.extend([CardId::SeedBed, CardId::SporeShot, CardId::MushJab]);
        deck
    }
    fn starter_relic(&self) -> RelicId {
        RelicId::TinTerrarium
    }
}
