use super::{Rarity, Relic, RelicId};
use crate::card::CardDef;
use crate::character::Character;
use crate::combat::Combat;

pub struct SootLens;

impl Relic for SootLens {
    fn id(&self) -> RelicId {
        RelicId::SootLens
    }
    fn name(&self) -> &'static str {
        "Soot Lens"
    }
    fn description(&self) -> &'static str {
        "Cards that cost 3 or more cost 1 less."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn icon(&self) -> char {
        '\u{f06e}' // eye
    }

    fn cost_modifier(&self, _c: &Combat, card: &CardDef) -> i32 {
        if card.cost >= 3 && !card.unplayable && !card.x_cost {
            -1
        } else {
            0
        }
    }
}
