use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::run::Run;

pub struct OilPurse;

impl Relic for OilPurse {
    fn id(&self) -> RelicId {
        RelicId::OilPurse
    }
    fn name(&self) -> &'static str {
        "Oil Purse"
    }
    fn description(&self) -> &'static str {
        "After each fight, gain 8 gold."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Ancient
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f0c2}' // cloud
    }

    fn on_combat_won(&self, run: &mut Run) {
        run.gold += 8;
    }
}
