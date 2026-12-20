use super::{Incense, IncenseId, LIFE_HEAL_PERCENT, Reach};
use crate::combat::Combat;

pub struct Life;

impl Incense for Life {
    fn id(&self) -> IncenseId {
        IncenseId::Life
    }
    fn name(&self) -> &'static str {
        "Life Incense"
    }
    fn description(&self) -> &'static str {
        "Burn: heal 20% of your max HP."
    }
    fn icon(&self) -> char {
        '\u{f08a}' // nf-fa-heart_o
    }
    fn reach(&self) -> Reach {
        Reach::Yourself
    }
    fn weight(&self) -> u32 {
        3
    }
    fn price(&self) -> i32 {
        50
    }

    fn take_effect(&self, c: &mut Combat, _enemy: Option<usize>) {
        let amount = (c.player.max_hp * LIFE_HEAL_PERCENT / 100).max(1);
        c.heal_player(amount);
    }
}
