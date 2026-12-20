use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::combat::Combat;

pub struct AmberGills;

impl Relic for AmberGills {
    fn id(&self) -> RelicId {
        RelicId::AmberGills
    }
    fn name(&self) -> &'static str {
        "Amber Gills"
    }
    fn description(&self) -> &'static str {
        "When your Block stops an entire attack hit while Mush is out, apply 3 Spore to the attacker."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Rare
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn icon(&self) -> char {
        '󰋏'
    }

    fn on_mush_blocked_hit(&self, c: &mut Combat, enemy: usize) {
        c.apply_spore(enemy, 3);
        c.relic_triggered(self.id());
    }
}
