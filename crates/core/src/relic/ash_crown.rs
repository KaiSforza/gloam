use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::combat::Combat;
use crate::event::Combatant;
use crate::status::Status;

pub struct AshCrown;

impl Relic for AshCrown {
    fn id(&self) -> RelicId {
        RelicId::AshCrown
    }
    fn name(&self) -> &'static str {
        "Ash Crown"
    }
    fn description(&self) -> &'static str {
        "Gain 1 Energy each turn. Cards that cost 0 cost 1."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Ancient
    }
    /// The part of the description that is the price, shown in red.
    fn drawback_text(&self) -> Option<&'static str> {
        Some("Cards that cost 0 cost 1.")
    }
    fn drawback(&self) -> Option<super::Drawback> {
        Some(super::Drawback::Ongoing)
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn icon(&self) -> char {
        '\u{f005}' // star
    }

    fn energy_bonus(&self) -> i32 {
        1
    }
    fn on_combat_start(&self, c: &mut Combat) {
        c.apply_status(Combatant::Player, Status::Ashen, 1);
    }
    fn on_turn_start(&self, c: &mut Combat) {
        c.relic_triggered(self.id());
    }
}
