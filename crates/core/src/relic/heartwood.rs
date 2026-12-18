use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::run::Run;

const MAX_HP: i32 = 7;

pub struct Heartwood;

impl Relic for Heartwood {
    fn id(&self) -> RelicId {
        RelicId::Heartwood
    }
    fn name(&self) -> &'static str {
        "Heartwood"
    }
    fn description(&self) -> &'static str {
        "Upon pickup, gain 7 max HP."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Common
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f1bb}' // tree
    }

    fn on_pickup(&self, run: &mut Run) {
        run.gain_max_hp(MAX_HP);
    }
}
