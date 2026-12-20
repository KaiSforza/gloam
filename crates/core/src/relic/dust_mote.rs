use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::combat::Combat;

pub struct DustMote;

impl Relic for DustMote {
    fn id(&self) -> RelicId {
        RelicId::DustMote
    }
    fn name(&self) -> &'static str {
        "Dust Mote"
    }
    fn description(&self) -> &'static str {
        "When you reshuffle, add a random Ethereal card to the draw pile."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Rare
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f111}' // circle
    }

    fn on_shuffle(&self, c: &mut Combat) {
        if c.add_ethereal_card_to_draw() {
            c.relic_triggered(self.id());
        }
    }
}
