use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::combat::Combat;
use crate::event::Combatant;
use crate::status::Status;

const STRENGTH: i32 = 3;
const MAX_HP_LOSS: i32 = 12;

pub struct BloodiedBanner;

impl Relic for BloodiedBanner {
    fn id(&self) -> RelicId {
        RelicId::BloodiedBanner
    }
    fn name(&self) -> &'static str {
        "Bloodied Banner"
    }
    fn description(&self) -> &'static str {
        "At the start of each combat, gain 3 Strength. Upon pickup, lose 12 max HP."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Ancient
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f024}' // flag
    }

    /// The part of the description that is the price, shown in red.
    fn drawback_text(&self) -> Option<&'static str> {
        Some("Upon pickup, lose 12 max HP.")
    }
    fn drawback(&self) -> Option<super::Drawback> {
        Some(super::Drawback::MaxHp(MAX_HP_LOSS))
    }
    fn on_combat_start(&self, c: &mut Combat) {
        c.relic_triggered(self.id());
        c.apply_status(Combatant::Player, Status::Strength, STRENGTH);
    }
}
