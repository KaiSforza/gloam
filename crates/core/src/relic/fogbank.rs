use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::combat::Combat;
use crate::event::Combatant;
use crate::status::Status;

pub struct Fogbank;

impl Relic for Fogbank {
    fn id(&self) -> RelicId {
        RelicId::Fogbank
    }
    fn name(&self) -> &'static str {
        "Fogbank"
    }
    fn description(&self) -> &'static str {
        "At the start of each of your turns, apply 1 Poison to ALL enemies."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Ancient
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f0d8}' // caret-up
    }

    fn on_turn_start(&self, c: &mut Combat) {
        c.relic_triggered(self.id());
        for i in 0..c.enemies.len() {
            if c.enemies[i].is_alive() {
                c.apply_status(Combatant::Enemy(i), Status::Poison, 1);
            }
        }
    }
}
