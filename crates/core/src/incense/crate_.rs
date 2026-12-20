use super::{Incense, IncenseId, Reach};
use crate::card::CardRarity;
use crate::combat::Combat;

pub struct Crate;

impl Incense for Crate {
    fn id(&self) -> IncenseId {
        IncenseId::Crate
    }
    fn name(&self) -> &'static str {
        "Crate Incense"
    }
    fn description(&self) -> &'static str {
        "Burn: add 3 random cards to your hand for this combat: one common, one uncommon, one rare."
    }
    fn icon(&self) -> char {
        '\u{f187}' // nf-fa-archive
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
        for rarity in [CardRarity::Common, CardRarity::Uncommon, CardRarity::Rare] {
            if let Some(card) = c.random_card_of(rarity) {
                c.add_to_hand(card);
            }
        }
    }
}
