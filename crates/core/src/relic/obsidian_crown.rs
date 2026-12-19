use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::combat::Combat;

pub struct ObsidianCrown;

impl Relic for ObsidianCrown {
    fn id(&self) -> RelicId {
        RelicId::ObsidianCrown
    }
    fn name(&self) -> &'static str {
        "Obsidian Crown"
    }
    fn description(&self) -> &'static str {
        "Gain 1 Energy each turn. Draw 1 fewer card each turn."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Ancient
    }
    /// The part of the description that is the price, shown in red.
    fn drawback_text(&self) -> Option<&'static str> {
        Some("Draw 1 fewer card each turn.")
    }
    fn drawback(&self) -> Option<super::Drawback> {
        Some(super::Drawback::Ongoing)
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f091}' // trophy
    }

    fn energy_bonus(&self) -> i32 {
        1
    }
    fn bonus_draw(&self, _: &mut Combat) -> i32 {
        -1
    }
    fn on_turn_start(&self, c: &mut Combat) {
        c.relic_triggered(self.id());
    }
}
