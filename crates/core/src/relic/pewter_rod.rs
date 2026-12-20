use super::{Rarity, Relic, RelicId};
use crate::character::Character;

pub struct PewterRod;

impl Relic for PewterRod {
    fn id(&self) -> RelicId {
        RelicId::PewterRod
    }
    fn name(&self) -> &'static str {
        "Pewter Rod"
    }
    fn description(&self) -> &'static str {
        "Each hit that gets through your Block deals 1 less."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f068}' // minus
    }

    fn hit_reduction(&self) -> i32 {
        1
    }
}
