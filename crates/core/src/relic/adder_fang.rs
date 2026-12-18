use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::combat::Combat;

pub struct AdderFang;

impl Relic for AdderFang {
    fn id(&self) -> RelicId {
        RelicId::AdderFang
    }
    fn name(&self) -> &'static str {
        "Adder Fang"
    }
    fn description(&self) -> &'static str {
        "Whenever you apply Poison to an enemy, apply 1 more."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f0c3}' // flask
    }

    fn on_apply_poison(&self, c: &mut Combat, amount: i32) -> i32 {
        c.relic_triggered(self.id());
        amount + 1
    }
}
