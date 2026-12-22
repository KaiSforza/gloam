use super::{Incense, IncenseId, Reach, WILDFIRE_ENEMY_DAMAGE, WILDFIRE_OWN_DAMAGE};
use crate::character::Character;
use crate::combat::Combat;
use crate::event::Combatant;

pub struct Wildfire;

impl Incense for Wildfire {
    fn id(&self) -> IncenseId {
        IncenseId::Wildfire
    }
    fn name(&self) -> &'static str {
        "Wildfire Incense"
    }
    fn description(&self) -> &'static str {
        "Burn: deal 14 damage to all enemies and 7 damage to allies."
    }
    fn icon(&self) -> char {
        '\u{f1e2}' // nf-fa-bomb
    }
    fn reach(&self) -> Reach {
        Reach::AllUnits
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn weight(&self) -> u32 {
        1
    }
    fn price(&self) -> i32 {
        60
    }

    fn take_effect(&self, c: &mut Combat, _enemy: Option<usize>) {
        c.hurt_every_enemy(WILDFIRE_ENEMY_DAMAGE);
        c.hit(Combatant::Player, WILDFIRE_OWN_DAMAGE, false);
        c.hurt_mush(WILDFIRE_OWN_DAMAGE);
    }
}
