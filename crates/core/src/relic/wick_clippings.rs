use super::{Rarity, Relic, RelicId};
use crate::card::Card;
use crate::character::Character;
use crate::combat::Combat;
use crate::event::Combatant;
use crate::status::Status;

pub struct WickClippings;

impl Relic for WickClippings {
    fn id(&self) -> RelicId {
        RelicId::WickClippings
    }
    fn name(&self) -> &'static str {
        "Wick Clippings"
    }
    fn description(&self) -> &'static str {
        "When you exhaust a card, gain 1 Energized."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn icon(&self) -> char {
        '\u{f0c4}' // scissors
    }

    fn on_exhaust(&self, c: &mut Combat, _card: &Card) {
        c.apply_status(Combatant::Player, Status::Energized, 1);
        c.relic_triggered(self.id());
    }
}
