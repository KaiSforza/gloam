use super::{Rarity, Relic, RelicId};
use crate::card::Card;
use crate::character::Character;
use crate::combat::Combat;
use crate::event::Combatant;

pub struct EmberLocket;

impl Relic for EmberLocket {
    fn id(&self) -> RelicId {
        RelicId::EmberLocket
    }
    fn name(&self) -> &'static str {
        "Ember Locket"
    }
    fn description(&self) -> &'static str {
        "Whenever you exhaust a card, gain 3 Block."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f0a3}' // certificate
    }

    fn on_exhaust(&self, c: &mut Combat, _card: &Card) {
        c.relic_triggered(self.id());
        c.gain_block(Combatant::Player, 3);
    }
}
