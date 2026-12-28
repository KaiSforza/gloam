use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::run::Run;

pub struct GraveRobbersHook;

impl Relic for GraveRobbersHook {
    fn id(&self) -> RelicId {
        RelicId::GraveRobbersHook
    }
    fn name(&self) -> &'static str {
        "Grave-robber's Hook"
    }
    fn description(&self) -> &'static str {
        "After each elite fight, choose 1 of 3 gray cards."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Ancient
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f0c1}' // link
    }

    fn on_elite_won(&self, run: &mut Run) {
        run.queue_gray_choice();
    }
}
