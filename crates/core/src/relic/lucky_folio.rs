use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::combat::Combat;

pub struct LuckyFolio;

impl Relic for LuckyFolio {
    fn id(&self) -> RelicId {
        RelicId::LuckyFolio
    }
    fn name(&self) -> &'static str {
        "Lucky Folio"
    }
    fn description(&self) -> &'static str {
        "At the start of combat, add a random card to your hand. It costs 0 and exhausts."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f02e}' // bookmark
    }

    fn on_combat_start(&self, c: &mut Combat) {
        if c.add_free_exhausting_card() {
            c.relic_triggered(self.id());
        }
    }
}
