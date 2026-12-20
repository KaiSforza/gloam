use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::combat::Combat;

pub struct TinTerrarium;

impl Relic for TinTerrarium {
    fn id(&self) -> RelicId {
        RelicId::TinTerrarium
    }
    fn name(&self) -> &'static str {
        "Tin Terrarium"
    }
    fn description(&self) -> &'static str {
        "Plant Mush at 5/5 at combat start. Each later turn, Grow Mush 1 (this replants him at 1/1 if he is gone)."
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

    fn on_combat_start(&self, c: &mut Combat) {
        c.plant_mush(5);
    }
    fn on_turn_start(&self, c: &mut Combat) {
        if c.turn > 1 {
            c.grow_mush(1);
            c.relic_triggered(self.id());
        }
    }
}
