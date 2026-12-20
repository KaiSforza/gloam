use super::{Rarity, Relic, RelicId};
use crate::character::Character;

pub struct AnvilTooth;

impl Relic for AnvilTooth {
    fn id(&self) -> RelicId {
        RelicId::AnvilTooth
    }
    fn name(&self) -> &'static str {
        "Anvil Tooth"
    }
    fn description(&self) -> &'static str {
        "Cards offered in rewards and shops are upgraded 50% of the time, not 25%."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Common
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f0e3}' // gavel
    }

    fn upgraded_card_chance_bonus(&self) -> u32 {
        25
    }
}
