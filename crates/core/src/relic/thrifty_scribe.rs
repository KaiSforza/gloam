use super::{Rarity, Relic, RelicId};
use crate::character::Character;

pub struct ThriftyScribe;

impl Relic for ThriftyScribe {
    fn id(&self) -> RelicId {
        RelicId::ThriftyScribe
    }
    fn name(&self) -> &'static str {
        "Thrifty Scribe"
    }
    fn description(&self) -> &'static str {
        "A card reward has one more choice: take 25 gold instead of a card."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Common
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f040}' // pencil
    }

    fn gold_for_skipped_card_reward(&self) -> i32 {
        25
    }
}
