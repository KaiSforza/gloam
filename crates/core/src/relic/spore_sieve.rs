use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::combat::Combat;

pub struct SporeSieve;

impl Relic for SporeSieve {
    fn id(&self) -> RelicId {
        RelicId::SporeSieve
    }
    fn name(&self) -> &'static str {
        "Spore Sieve"
    }
    fn description(&self) -> &'static str {
        "While Mush is alive, apply 2 extra Spore each time you apply Spore."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn icon(&self) -> char {
        '󰪺'
    }

    fn on_apply_spore(&self, c: &mut Combat, amount: i32) -> i32 {
        if c.mush().is_some() {
            c.relic_triggered(self.id());
            amount + 2
        } else {
            amount
        }
    }
}
