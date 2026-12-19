use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::combat::Combat;

pub struct DewVial;

impl Relic for DewVial {
    fn id(&self) -> RelicId {
        RelicId::DewVial
    }
    fn name(&self) -> &'static str {
        "Dew Vial"
    }
    fn description(&self) -> &'static str {
        "Planting Mush gives him 3 Block."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn icon(&self) -> char {
        '󰜀'
    }

    fn on_mush_planted(&self, c: &mut Combat) {
        c.give_mush_block(3);
        c.relic_triggered(self.id());
    }
}
