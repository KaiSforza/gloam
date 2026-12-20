use super::{Rarity, Relic, RelicId};
use crate::card::Card;
use crate::character::Character;
use crate::combat::Combat;

/// How many cards must be exhausted in a turn for each point of Dexterity.
const EVERY: u32 = 3;

pub struct TallyStick;

impl Relic for TallyStick {
    fn id(&self) -> RelicId {
        RelicId::TallyStick
    }
    fn name(&self) -> &'static str {
        "Tally Stick"
    }
    fn description(&self) -> &'static str {
        "Every 3 cards you exhaust in a turn: gain 1 Dexterity this turn."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Rare
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f0cb}' // list-ol
    }

    fn on_exhaust(&self, c: &mut Combat, _card: &Card) {
        if c.exhausts_turn > 0 && c.exhausts_turn.is_multiple_of(EVERY) {
            c.relic_triggered(self.id());
            c.gain_dexterity_this_turn(1);
        }
    }
}
