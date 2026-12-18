use super::{Rarity, Relic, RelicId};
use crate::character::Character;

pub struct BrazierCoal;

impl Relic for BrazierCoal {
    fn id(&self) -> RelicId {
        RelicId::BrazierCoal
    }
    fn name(&self) -> &'static str {
        "Brazier Coal"
    }
    fn description(&self) -> &'static str {
        "Gain 1 Energy each turn."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Ancient
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f0e4}' // tachometer
    }

    fn energy_bonus(&self) -> i32 {
        1
    }
}
