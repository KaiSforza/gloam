use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::run::Run;

pub struct TitheChest;

impl Relic for TitheChest {
    fn id(&self) -> RelicId {
        RelicId::TitheChest
    }
    fn name(&self) -> &'static str {
        "Tithe Chest"
    }
    fn description(&self) -> &'static str {
        "Upon pickup, gain 250 gold. Lose 10 max HP."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Ancient
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f1b2}' // cube
    }

    /// The part of the description that is the price, shown in red.
    fn drawback_text(&self) -> Option<&'static str> {
        Some("Lose 10 max HP.")
    }
    fn drawback(&self) -> Option<super::Drawback> {
        Some(super::Drawback::MaxHp(10))
    }
    fn on_pickup(&self, run: &mut Run) {
        run.gold += 250;
    }
}
