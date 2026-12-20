use super::{Rarity, Relic, RelicId};
use crate::character::Character;

/// The most HP the enemies can take off you in one turn, all of them together.
const CAP: i32 = 25;

pub struct SaggingPlate;

impl Relic for SaggingPlate {
    fn id(&self) -> RelicId {
        RelicId::SaggingPlate
    }
    fn name(&self) -> &'static str {
        "Sagging Plate"
    }
    fn description(&self) -> &'static str {
        "You can't lose more than 25 HP per enemy turn, in total."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Rare
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f132}' // shield
    }

    fn enemy_turn_hp_cap(&self) -> Option<i32> {
        Some(CAP)
    }
}
