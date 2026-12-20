use super::{FERVOR_STRENGTH, Incense, IncenseId, Reach};
use crate::combat::Combat;
use crate::event::Combatant;
use crate::status::Status;

pub struct Fervor;

impl Incense for Fervor {
    fn id(&self) -> IncenseId {
        IncenseId::Fervor
    }
    fn name(&self) -> &'static str {
        "Fervor Incense"
    }
    fn description(&self) -> &'static str {
        "Burn: gain 3 Strength for this combat."
    }
    fn icon(&self) -> char {
        '\u{f006}' // nf-fa-star_o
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
        c.apply_status(Combatant::Player, Status::Strength, FERVOR_STRENGTH);
    }
}
