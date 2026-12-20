use super::{BLOODY_DAMAGE, Incense, IncenseId, Reach};
use crate::combat::Combat;

pub struct Bloody;

impl Incense for Bloody {
    fn id(&self) -> IncenseId {
        IncenseId::Bloody
    }
    fn name(&self) -> &'static str {
        "Bloody Incense"
    }
    fn description(&self) -> &'static str {
        "Burn: deal 10 damage to ALL enemies."
    }
    fn icon(&self) -> char {
        '\u{f043}' // nf-fa-tint
    }
    fn reach(&self) -> Reach {
        Reach::AllEnemies
    }
    fn weight(&self) -> u32 {
        2
    }
    fn price(&self) -> i32 {
        55
    }

    fn take_effect(&self, c: &mut Combat, _enemy: Option<usize>) {
        c.hurt_every_enemy(BLOODY_DAMAGE);
    }
}
