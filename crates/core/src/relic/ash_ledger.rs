use super::{Rarity, Relic, RelicId, Trigger};
use crate::character::Character;
use crate::effect::Script;

pub struct AshLedger;

impl Relic for AshLedger {
    fn id(&self) -> RelicId {
        RelicId::AshLedger
    }
    fn name(&self) -> &'static str {
        "Ash Ledger"
    }
    fn description(&self) -> &'static str {
        "Whenever you exhaust a card, a random card in your hand costs 1 less this turn."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f02d}' // book
    }

    fn script(&self, when: Trigger, s: &mut Script) {
        if when == Trigger::Exhaust {
            s.cut_cost_random(1);
        }
    }
}
