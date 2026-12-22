use super::{Incense, IncenseId, Reach};
use crate::card::CardKind;
use crate::combat::Combat;

pub struct Talon;

impl Incense for Talon {
    fn id(&self) -> IncenseId {
        IncenseId::Talon
    }
    fn name(&self) -> &'static str {
        "Talon Incense"
    }
    fn description(&self) -> &'static str {
        "Burn: choose 1 of 3 Attacks to add to your hand for this combat."
    }
    fn icon(&self) -> char {
        '\u{f0e7}' // nf-fa-bolt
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
        c.offer_cards(CardKind::Attack);
    }
}
