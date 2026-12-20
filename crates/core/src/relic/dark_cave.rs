use super::{Rarity, Relic, RelicId, Trigger};
use crate::character::Character;
use crate::effect::Script;

/// Tin Terrarium, awakened by a Crucible.
pub struct DarkCave;

impl Relic for DarkCave {
    fn id(&self) -> RelicId {
        RelicId::DarkCave
    }
    fn name(&self) -> &'static str {
        "Dark Cave"
    }
    fn description(&self) -> &'static str {
        "Combat start: Grow Mush 7. Each later turn, Grow Mush 3."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Starter
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn icon(&self) -> char {
        '\u{f183d}' // nf-md-tunnel
    }

    fn script(&self, when: Trigger, s: &mut Script) {
        match when {
            Trigger::CombatStart => {
                s.grow_mush(7);
            }
            Trigger::TurnStart(turn) if turn > 1 => {
                s.grow_mush(3);
            }
            _ => {}
        }
    }
}
