use super::{Rarity, Relic, RelicId};
use crate::character::Character;

pub struct WideLoom;

impl Relic for WideLoom {
    fn id(&self) -> RelicId {
        RelicId::WideLoom
    }
    fn name(&self) -> &'static str {
        "Wide Loom"
    }
    fn description(&self) -> &'static str {
        "Every other combat, a second card reward follows the first."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Rare
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f0ce}' // table
    }

    fn extra_card_reward_every(&self) -> u32 {
        2
    }
}
