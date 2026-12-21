use super::{Character, CharacterSpec};
use crate::card::{CardId, keeper_starter_deck};
use crate::relic::RelicId;

/// A lamp-keeper. Energy is flame: start with little, burn it well.
pub struct Keeper;

impl CharacterSpec for Keeper {
    fn id(&self) -> Character {
        Character::Keeper
    }
    fn name(&self) -> &'static str {
        "The Keeper"
    }
    fn tagline(&self) -> &'static str {
        "Keeps a lamp. Starts with 2 Energy; everything is about getting more."
    }
    fn base_energy(&self) -> i32 {
        2
    }
    fn starter_deck(&self) -> Vec<CardId> {
        keeper_starter_deck()
    }
    fn starter_relic(&self) -> RelicId {
        RelicId::KeepersLantern
    }
    /// Seen from the side, facing right (towards the enemies). The letters in the poses:
    /// H hood, F face, E eye, C cloak, A arm, L the lamp's frame, G its flame and sparks,
    /// B hem.
    fn poses(&self) -> &'static str {
        include_str!("keeper.poses")
    }
}
