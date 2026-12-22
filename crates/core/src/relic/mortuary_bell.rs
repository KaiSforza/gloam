use super::{Rarity, Relic, RelicId};
use crate::card::{CardDef, CardKind};
use crate::character::Character;

pub struct MortuaryBell;

impl Relic for MortuaryBell {
    fn id(&self) -> RelicId {
        RelicId::MortuaryBell
    }
    fn name(&self) -> &'static str {
        "Mortuary Bell"
    }
    fn description(&self) -> &'static str {
        "Status cards you draw (Burn) are exhausted at once. Curses, like Gnaw, are not."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Common
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f0b7f}' // nf-md-coffin
    }

    fn exhausts_drawn(&self, card: &CardDef) -> bool {
        card.kind == CardKind::StatusCard
    }
}
