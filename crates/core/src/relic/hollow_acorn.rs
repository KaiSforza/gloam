use super::{Rarity, Relic, RelicId, Trigger};
use crate::card::CardId;
use crate::character::Character;
use crate::effect::Script;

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

    fn script(&self, when: Trigger, s: &mut Script) {
        if when == Trigger::MushKilled {
            s.add_to_hand(CardId::AcornSeedBed, 1);
        }
    }
}
