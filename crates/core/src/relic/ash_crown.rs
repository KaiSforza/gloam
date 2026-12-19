use super::{Rarity, Relic, RelicId};
use crate::card::CardDef;
use crate::character::Character;
use crate::combat::Combat;

pub struct AshCrown;

impl Relic for AshCrown {
    fn id(&self) -> RelicId {
        RelicId::AshCrown
    }
    fn name(&self) -> &'static str {
        "Ash Crown"
    }
    fn description(&self) -> &'static str {
        "Gain 1 Energy each turn. Cards that cost 0 cost 1."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Ancient
    }
    /// The part of the description that is the price, shown in red.
    fn drawback_text(&self) -> Option<&'static str> {
        Some("Cards that cost 0 cost 1.")
    }
    fn drawback(&self) -> Option<super::Drawback> {
        Some(super::Drawback::Ongoing)
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn icon(&self) -> char {
        '\u{f005}' // star
    }

    fn energy_bonus(&self) -> i32 {
        1
    }
    fn cost_modifier(&self, _c: &Combat, card: &CardDef) -> i32 {
        if card.cost == 0 && !card.unplayable && !card.x_cost {
            1
        } else {
            0
        }
    }
    fn on_turn_start(&self, c: &mut Combat) {
        c.relic_triggered(self.id());
    }
}
