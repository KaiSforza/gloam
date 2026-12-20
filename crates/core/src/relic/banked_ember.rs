use super::{Rarity, Relic, RelicId};
use crate::character::Character;

pub struct BankedEmber;

impl Relic for BankedEmber {
    fn id(&self) -> RelicId {
        RelicId::BankedEmber
    }
    fn name(&self) -> &'static str {
        "Banked Ember"
    }
    fn description(&self) -> &'static str {
        "The first card you would exhaust each combat goes to your discard pile instead."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Rare
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f0f2}' // suitcase
    }

    fn saves_first_exhaust(&self) -> bool {
        true
    }
}
