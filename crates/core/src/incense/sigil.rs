use super::{Incense, IncenseId, Reach};
use crate::card::CardKind;
use crate::combat::Combat;

pub struct Sigil;

impl Incense for Sigil {
    fn id(&self) -> IncenseId {
        IncenseId::Sigil
    }
    fn name(&self) -> &'static str {
        "Sigil Incense"
    }
    fn description(&self) -> &'static str {
        "Burn: choose 1 of 3 Powers to add to your hand for this combat."
    }
    fn icon(&self) -> char {
        '\u{f0d0}' // nf-fa-magic
    }
    fn reach(&self) -> Reach {
        Reach::Yourself
    }
    fn weight(&self) -> u32 {
        1
    }
    fn price(&self) -> i32 {
        70
    }

    fn take_effect(&self, c: &mut Combat, _enemy: Option<usize>) {
        c.offer_cards(CardKind::Power);
    }
}
