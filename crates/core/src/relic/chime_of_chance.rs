use super::{Rarity, Relic, RelicId};
use crate::card::CardDef;
use crate::character::Character;
use crate::combat::Combat;

/// A card comes back for every this many cards you play in a fight.
const EVERY: u32 = 5;

pub struct ChimeOfChance;

impl Relic for ChimeOfChance {
    fn id(&self) -> RelicId {
        RelicId::ChimeOfChance
    }
    fn name(&self) -> &'static str {
        "Chime of Chance"
    }
    fn description(&self) -> &'static str {
        "Every 5th card you play in a combat returns a random card from your discard pile to your hand."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Rare
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f074}' // random
    }

    fn on_card_played(&self, c: &mut Combat, _card: &CardDef) {
        if c.plays.is_multiple_of(EVERY) && c.return_card_from_discard() {
            c.relic_triggered(self.id());
        }
    }
}
