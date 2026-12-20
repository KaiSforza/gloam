use super::{Rarity, Relic, RelicId};
use crate::card::{CardDef, CardKind};
use crate::character::Character;
use crate::combat::Combat;
use crate::event::Combatant;

pub struct Hailstone;

impl Relic for Hailstone {
    fn id(&self) -> RelicId {
        RelicId::Hailstone
    }
    fn name(&self) -> &'static str {
        "Hailstone"
    }
    fn description(&self) -> &'static str {
        "Whenever you play an Attack, gain 2 Block."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Ancient
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '󰖒' // nf-md-weather_hail
    }

    fn on_card_played(&self, c: &mut Combat, card: &CardDef) {
        if card.kind == CardKind::Attack {
            c.relic_triggered(self.id());
            c.gain_block(Combatant::Player, 2);
        }
    }
}
