use super::{Incense, IncenseId, NEEDLE_DAMAGE, Reach};
use crate::combat::Combat;
use crate::event::Combatant;

pub struct Needle;

impl Incense for Needle {
    fn id(&self) -> IncenseId {
        IncenseId::Needle
    }
    fn name(&self) -> &'static str {
        "Needle Incense"
    }
    fn description(&self) -> &'static str {
        "Throw: deal 20 damage to an enemy."
    }
    fn icon(&self) -> char {
        '\u{f05b}' // nf-fa-crosshairs
    }
    fn reach(&self) -> Reach {
        Reach::Enemy
    }
    fn weight(&self) -> u32 {
        2
    }
    fn price(&self) -> i32 {
        55
    }

    fn take_effect(&self, c: &mut Combat, enemy: Option<usize>) {
        if let Some(e) = enemy {
            c.hit(Combatant::Enemy(e), NEEDLE_DAMAGE, false);
        }
    }
}
