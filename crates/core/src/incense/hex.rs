use super::{HEX_STACKS, Incense, IncenseId, Reach};
use crate::combat::Combat;
use crate::event::Combatant;
use crate::status::Status;

pub struct Hex;

impl Incense for Hex {
    fn id(&self) -> IncenseId {
        IncenseId::Hex
    }
    fn name(&self) -> &'static str {
        "Hex Incense"
    }
    fn description(&self) -> &'static str {
        "Throw: apply 3 Weak and 3 Vulnerable to an enemy."
    }
    fn icon(&self) -> char {
        '\u{f12a}' // nf-fa-exclamation
    }
    fn reach(&self) -> Reach {
        Reach::Enemy
    }
    fn weight(&self) -> u32 {
        2
    }
    fn price(&self) -> i32 {
        50
    }

    fn take_effect(&self, c: &mut Combat, enemy: Option<usize>) {
        if let Some(e) = enemy {
            c.apply_status(Combatant::Enemy(e), Status::Weak, HEX_STACKS);
            c.apply_status(Combatant::Enemy(e), Status::Vulnerable, HEX_STACKS);
        }
    }
}
