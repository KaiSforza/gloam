use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::combat::Combat;
use crate::event::Combatant;
use crate::status::Status;

pub struct SextonsSpade;

impl Relic for SextonsSpade {
    fn id(&self) -> RelicId {
        RelicId::SextonsSpade
    }
    fn name(&self) -> &'static str {
        "Sexton's Spade"
    }
    fn description(&self) -> &'static str {
        "Enemies start each combat with 2 Vulnerable."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Ancient
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f1fd}' // birthday-cake
    }

    fn on_combat_start(&self, c: &mut Combat) {
        c.relic_triggered(self.id());
        for i in 0..c.enemies.len() {
            c.apply_status(Combatant::Enemy(i), Status::Vulnerable, 2);
        }
    }
}
