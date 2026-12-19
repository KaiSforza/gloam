use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::combat::Combat;
use crate::event::Combatant;
use crate::status::Status;

pub struct SootLens;

impl Relic for SootLens {
    fn id(&self) -> RelicId {
        RelicId::SootLens
    }
    fn name(&self) -> &'static str {
        "Soot Lens"
    }
    fn description(&self) -> &'static str {
        "Cards that cost 3 or more cost 1 less."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn icon(&self) -> char {
        '\u{f06e}' // eye
    }

    fn on_combat_start(&self, c: &mut Combat) {
        c.apply_status(Combatant::Player, Status::Soot, 1);
    }
}
