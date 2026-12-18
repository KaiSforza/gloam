use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::combat::Combat;

pub struct WayfarersWhistle;

impl Relic for WayfarersWhistle {
    fn id(&self) -> RelicId {
        RelicId::WayfarersWhistle
    }
    fn name(&self) -> &'static str {
        "Wayfarer's Whistle"
    }
    fn description(&self) -> &'static str {
        "Draw 1 extra card each turn."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Rare
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f0a1}' // bullhorn
    }

    fn bonus_draw(&self, _c: &mut Combat) -> i32 {
        1
    }
}
