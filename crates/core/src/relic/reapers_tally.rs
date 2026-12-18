use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::combat::Combat;
use crate::event::Combatant;
use crate::status::Status;

pub struct ReapersTally;

impl Relic for ReapersTally {
    fn id(&self) -> RelicId {
        RelicId::ReapersTally
    }
    fn name(&self) -> &'static str {
        "Reaper's Tally"
    }
    fn description(&self) -> &'static str {
        "Whenever an enemy dies, gain 1 Strength."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Ancient
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f0ca}' // list-ul
    }

    fn on_enemy_death(&self, c: &mut Combat, _dead: usize) {
        c.relic_triggered(self.id());
        c.apply_status(Combatant::Player, Status::Strength, 1);
    }
}
