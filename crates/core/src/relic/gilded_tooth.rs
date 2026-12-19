use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::run::Run;

pub struct GildedTooth;

impl Relic for GildedTooth {
    fn id(&self) -> RelicId {
        RelicId::GildedTooth
    }
    fn name(&self) -> &'static str {
        "Gilded Tooth"
    }
    fn description(&self) -> &'static str {
        "Upon pickup, gain 80 gold."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Common
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f155}' // usd
    }

    fn gold_return(&self) -> i32 {
        80
    }
    fn on_pickup(&self, run: &mut Run) {
        run.gold += self.gold_return();
    }
}
