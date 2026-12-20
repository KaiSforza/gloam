use super::{Rarity, Relic, RelicId, Trigger};
use crate::character::Character;
use crate::effect::Script;

pub struct TinTerrarium;

impl Relic for TinTerrarium {
    fn id(&self) -> RelicId {
        RelicId::TinTerrarium
    }
    fn name(&self) -> &'static str {
        "Tin Terrarium"
    }
    fn description(&self) -> &'static str {
        "Combat start: Grow Mush 5. Each later turn, Grow Mush 1."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Starter
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn icon(&self) -> char {
        '󰟟'
    }

    fn awakened(&self) -> Option<RelicId> {
        Some(RelicId::DarkCave)
    }

    fn script(&self, when: Trigger, s: &mut Script) {
        match when {
            Trigger::CombatStart => {
                s.grow_mush(5);
            }
            Trigger::TurnStart(turn) if turn > 1 => {
                s.grow_mush(1);
            }
            _ => {}
        }
    }
}
