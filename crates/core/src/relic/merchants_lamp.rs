use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::run::Run;

pub struct MerchantsLamp;

impl Relic for MerchantsLamp {
    fn id(&self) -> RelicId {
        RelicId::MerchantsLamp
    }
    fn name(&self) -> &'static str {
        "Merchant's Lamp"
    }
    fn description(&self) -> &'static str {
        "After each fight, gain 25 gold."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Ancient
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f1ea}' // newspaper-o
    }

    fn on_combat_won(&self, run: &mut Run) {
        run.gold += 25;
    }
}
