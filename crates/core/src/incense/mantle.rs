use super::{Incense, IncenseId, Reach};
use crate::card::CardKind;
use crate::combat::Combat;

pub struct Mantle;

impl Incense for Mantle {
    fn id(&self) -> IncenseId {
        IncenseId::Mantle
    }
    fn name(&self) -> &'static str {
        "Mantle Incense"
    }
    fn description(&self) -> &'static str {
        "Burn: choose 1 of 3 Skills to add to your hand for this combat."
    }
    fn icon(&self) -> char {
        '\u{f132}' // nf-fa-shield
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
        c.offer_cards(CardKind::Skill);
    }
}
