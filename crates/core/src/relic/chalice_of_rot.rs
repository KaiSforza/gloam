use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::combat::Combat;
use crate::event::Combatant;
use crate::status::Status;

const POISON: i32 = 6;

pub struct ChaliceOfRot;

impl Relic for ChaliceOfRot {
    fn id(&self) -> RelicId {
        RelicId::ChaliceOfRot
    }
    fn name(&self) -> &'static str {
        "Chalice of Rot"
    }
    fn description(&self) -> &'static str {
        "Apply 6 Poison to ALL enemies at the start of combat. You can't heal at rest sites."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Ancient
    }
    /// The part of the description that is the price, shown in red.
    fn drawback_text(&self) -> Option<&'static str> {
        Some("You can't heal at rest sites.")
    }
    fn drawback(&self) -> Option<super::Drawback> {
        Some(super::Drawback::Ongoing)
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f000}' // glass
    }

    fn on_combat_start(&self, c: &mut Combat) {
        c.relic_triggered(self.id());
        // Like anything you apply, it gets Adder Fang's extra.
        let poison = c.poison_with_relics(POISON);
        for i in 0..c.enemies.len() {
            c.apply_status(Combatant::Enemy(i), Status::Poison, poison);
        }
    }
    fn blocks_rest_heal(&self) -> bool {
        true
    }
}
