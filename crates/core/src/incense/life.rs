use super::{Incense, IncenseId, LIFE_HEAL_PERCENT, Reach};
use crate::combat::Combat;
use crate::run::Run;

pub struct Life;

/// What it heals: [`LIFE_HEAL_PERCENT`]% of max HP, in a fight or out of one.
fn heal_amount(max_hp: i32) -> i32 {
    (max_hp * LIFE_HEAL_PERCENT / 100).max(1)
}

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
    fn reach(&self) -> Reach {
        Reach::Yourself
    }
    fn weight(&self) -> u32 {
        3
    }
    fn price(&self) -> i32 {
        50
    }

    fn usable_out_of_combat(&self) -> bool {
        true
    }
    fn helps_out_of_combat(&self, run: &Run) -> bool {
        run.hp < run.max_hp
    }
    fn take_effect_in_run(&self, run: &mut Run) {
        run.hp = (run.hp + heal_amount(run.max_hp)).min(run.max_hp);
    }

    fn take_effect(&self, c: &mut Combat, _enemy: Option<usize>) {
        c.heal_player(heal_amount(c.player.max_hp));
    }
}
