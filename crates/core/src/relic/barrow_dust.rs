use super::{Rarity, Relic, RelicId};
use crate::card::{CardDef, CardKind};
use crate::character::Character;
use crate::combat::Combat;
use crate::event::Combatant;

pub struct BarrowDust;

impl Relic for BarrowDust {
    fn id(&self) -> RelicId {
        RelicId::BarrowDust
    }
    fn name(&self) -> &'static str {
        "Barrow Dust"
    }
    fn description(&self) -> &'static str {
        "Whenever you play a Power, gain 6 Block."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Ancient
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f1ce}' // circle-o-notch
    }

    fn on_card_played(&self, c: &mut Combat, card: &CardDef) {
        if card.kind == CardKind::Power {
            c.relic_triggered(self.id());
            c.gain_block(Combatant::Player, 6);
        }
    }
}
