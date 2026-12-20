use super::{Rarity, Relic, RelicId};
use crate::card::CardKind;
use crate::character::Character;
use crate::run::Run;

pub struct SmithsAnvil;

impl Relic for SmithsAnvil {
    fn id(&self) -> RelicId {
        RelicId::SmithsAnvil
    }
    fn name(&self) -> &'static str {
        "Smith's Anvil"
    }
    fn description(&self) -> &'static str {
        "On pickup, upgrade 2 random Attacks in your deck."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Common
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f0a4}' // hand-o-right
    }

    fn on_pickup(&self, run: &mut Run) {
        run.upgrade_random_cards(Some(CardKind::Attack), 2);
    }
}
