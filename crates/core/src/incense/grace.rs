use super::{GRACE_DEXTERITY, Incense, IncenseId, Reach};
use crate::combat::Combat;
use crate::event::Combatant;
use crate::status::Status;

pub struct Grace;

impl Incense for Grace {
    fn id(&self) -> IncenseId {
        IncenseId::Grace
    }
    fn name(&self) -> &'static str {
        "Grace Incense"
    }
    fn description(&self) -> &'static str {
        "Burn: gain 3 Dexterity for this combat."
    }
    fn icon(&self) -> char {
        '\u{f0a3}' // nf-fa-certificate
    }
    fn reach(&self) -> Reach {
        Reach::Yourself
    }
    fn weight(&self) -> u32 {
        2
    }
    fn price(&self) -> i32 {
        60
    }

    fn take_effect(&self, c: &mut Combat, _enemy: Option<usize>) {
        c.apply_status(Combatant::Player, Status::Dexterity, GRACE_DEXTERITY);
    }
}
