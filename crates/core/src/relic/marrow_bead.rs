use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::run::Run;

const HEAL: i32 = 4;

pub struct MarrowBead;

impl Relic for MarrowBead {
    fn id(&self) -> RelicId {
        RelicId::MarrowBead
    }
    fn name(&self) -> &'static str {
        "Marrow Bead"
    }
    fn description(&self) -> &'static str {
        "After winning a fight, heal 4 HP."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Common
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f004}' // heart
    }

    fn on_combat_won(&self, run: &mut Run) {
        run.hp = (run.hp + HEAL).min(run.max_hp);
    }
}
