use super::{Rarity, Relic, RelicId};
use crate::card::CardDef;
use crate::character::Character;
use crate::combat::Combat;
use crate::event::Combatant;

pub struct SmolderingWick;

impl Relic for SmolderingWick {
    fn id(&self) -> RelicId {
        RelicId::SmolderingWick
    }
    fn name(&self) -> &'static str {
        "Smoldering Wick"
    }
    fn description(&self) -> &'static str {
        "Whenever you play an X-cost card, gain 4 Block."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn icon(&self) -> char {
        '\u{f1e6}' // plug
    }

    fn on_card_played(&self, c: &mut Combat, card: &CardDef) {
        if card.x_cost {
            c.relic_triggered(self.id());
            c.gain_block(Combatant::Player, 4);
        }
    }
}
