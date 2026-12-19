use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::combat::Combat;

pub struct HollowAcorn;

impl Relic for HollowAcorn {
    fn id(&self) -> RelicId {
        RelicId::HollowAcorn
    }
    fn name(&self) -> &'static str {
        "Hollow Acorn"
    }
    fn description(&self) -> &'static str {
        "When an enemy kills Mush, add an Acorn Seed (a Seed Bed that Exhausts)."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Rare
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn icon(&self) -> char {
        '󰹫'
    }

    fn on_mush_killed(&self, c: &mut Combat) {
        c.add_to_hand(crate::card::CardId::AcornSeedBed);
        c.relic_triggered(self.id());
    }
}
