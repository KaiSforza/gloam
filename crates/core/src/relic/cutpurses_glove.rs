use super::{Rarity, Relic, RelicId};
use crate::card::CardDef;
use crate::character::Character;
use crate::combat::Combat;

pub struct CutpursesGlove;

impl Relic for CutpursesGlove {
    fn id(&self) -> RelicId {
        RelicId::CutpursesGlove
    }
    fn name(&self) -> &'static str {
        "Cutpurse's Glove"
    }
    fn description(&self) -> &'static str {
        "The first 0-cost card you play each turn draws a card."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f0d6}' // money
    }

    fn on_card_played(&self, c: &mut Combat, _card: &CardDef) {
        if c.cost_paid == 0 && !c.glove_used {
            c.glove_used = true;
            c.relic_triggered(self.id());
            c.draw_cards(1);
        }
    }
}
