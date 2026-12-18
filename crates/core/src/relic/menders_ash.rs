use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::run::Run;

pub struct MendersAsh;

impl Relic for MendersAsh {
    fn id(&self) -> RelicId {
        RelicId::MendersAsh
    }
    fn name(&self) -> &'static str {
        "Mender's Ash"
    }
    fn description(&self) -> &'static str {
        "After each fight, heal 6 HP."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Ancient
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f12e}' // puzzle-piece
    }

    fn on_combat_won(&self, run: &mut Run) {
        run.hp = (run.hp + 6).min(run.max_hp);
    }
}
