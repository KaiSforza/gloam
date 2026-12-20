use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::run::Run;

pub struct HearthTongs;

impl Relic for HearthTongs {
    fn id(&self) -> RelicId {
        RelicId::HearthTongs
    }
    fn name(&self) -> &'static str {
        "Hearth Tongs"
    }
    fn description(&self) -> &'static str {
        "Whenever you rest at a rest site, a random card in your deck is upgraded."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f06b}' // gift
    }

    fn on_rest(&self, run: &mut Run) {
        run.upgrade_random_cards(None, 1);
    }
}
