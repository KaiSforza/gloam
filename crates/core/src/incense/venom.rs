use super::{Incense, IncenseId, Reach, VENOM_POISON};
use crate::character::Character;
use crate::combat::Combat;
use crate::event::Combatant;
use crate::status::Status;

pub struct Venom;

impl Incense for Venom {
    fn id(&self) -> IncenseId {
        IncenseId::Venom
    }
    fn name(&self) -> &'static str {
        "Venom Incense"
    }
    fn description(&self) -> &'static str {
        "Throw: apply 10 Poison to an enemy."
    }
    fn icon(&self) -> char {
        '\u{f188}' // nf-fa-bug
    }
    fn reach(&self) -> Reach {
        Reach::Enemy
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn weight(&self) -> u32 {
        2
    }
    fn price(&self) -> i32 {
        55
    }

    fn take_effect(&self, c: &mut Combat, enemy: Option<usize>) {
        if let Some(e) = enemy {
            let poison = c.poison_with_relics(VENOM_POISON);
            c.apply_status(Combatant::Enemy(e), Status::Poison, poison);
        }
    }
}
