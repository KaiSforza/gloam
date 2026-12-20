use super::{Rarity, Relic, RelicId};
use crate::character::Character;

pub struct ProspectorsLens;

impl Relic for ProspectorsLens {
    fn id(&self) -> RelicId {
        RelicId::ProspectorsLens
    }
    fn name(&self) -> &'static str {
        "Prospector's Lens"
    }
    fn description(&self) -> &'static str {
        "Rare cards appear twice as often when cards are offered."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f002}' // search
    }

    fn rare_card_boost(&self) -> u32 {
        2
    }
}
