use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::combat::Combat;

pub struct BeaconLens;

impl Relic for BeaconLens {
    fn id(&self) -> RelicId {
        RelicId::BeaconLens
    }
    fn name(&self) -> &'static str {
        "Beacon Lens"
    }
    fn description(&self) -> &'static str {
        "Draw 2 extra cards each turn."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Ancient
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f0c8}' // square
    }

    fn bonus_draw(&self, _c: &mut Combat) -> i32 {
        2
    }
}
