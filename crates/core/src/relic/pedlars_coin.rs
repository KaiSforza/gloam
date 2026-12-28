use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::run::Run;

pub struct PedlarsCoin;

impl Relic for PedlarsCoin {
    fn id(&self) -> RelicId {
        RelicId::PedlarsCoin
    }
    fn name(&self) -> &'static str {
        "Pedlar's Coin"
    }
    fn description(&self) -> &'static str {
        "Choose 1 of 3 gray cards to add to your deck."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Ancient
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f153}' // eur
    }

    fn on_pickup(&self, run: &mut Run) {
        run.offer_gray_choice();
    }
}
