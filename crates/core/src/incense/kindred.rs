use super::{Incense, IncenseId, KINDRED_HEAL, Reach};
use crate::character::Character;
use crate::combat::Combat;

pub struct Kindred;

impl Incense for Kindred {
    fn id(&self) -> IncenseId {
        IncenseId::Kindred
    }
    fn name(&self) -> &'static str {
        "Kindred Incense"
    }
    fn description(&self) -> &'static str {
        "Burn: you and Mush each heal 8."
    }
    fn icon(&self) -> char {
        '\u{f0c0}' // nf-fa-users
    }
    fn reach(&self) -> Reach {
        Reach::AllAllies
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn weight(&self) -> u32 {
        2
    }
    fn price(&self) -> i32 {
        45
    }

    fn take_effect(&self, c: &mut Combat, _enemy: Option<usize>) {
        c.heal_player(KINDRED_HEAL);
        c.heal_mush(KINDRED_HEAL, false);
    }
}
