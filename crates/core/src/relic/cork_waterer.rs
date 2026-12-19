use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::combat::Combat;

pub struct CorkWaterer;

impl Relic for CorkWaterer {
    fn id(&self) -> RelicId {
        RelicId::CorkWaterer
    }
    fn name(&self) -> &'static str {
        "Cork Waterer"
    }
    fn description(&self) -> &'static str {
        "At turn start, heal Mush for 3 if an attack cost him HP last turn."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn icon(&self) -> char {
        '󰍃'
    }

    fn on_turn_start(&self, c: &mut Combat) {
        if c.mush_hurt_last_turn() {
            c.heal_mush(3, false);
            c.relic_triggered(self.id());
        }
    }
}
