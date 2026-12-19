use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::combat::Combat;
use crate::event::Combatant;
use crate::status::Status;

const EXTRA_DAMAGE: i32 = 4;

pub struct WhetstoneChip;

impl Relic for WhetstoneChip {
    fn id(&self) -> RelicId {
        RelicId::WhetstoneChip
    }
    fn name(&self) -> &'static str {
        "Whetstone Chip"
    }
    fn description(&self) -> &'static str {
        "Each hit of the first Attack you play each combat deals 4 extra damage."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Common
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f0e7}' // bolt
    }

    fn on_combat_start(&self, c: &mut Combat) {
        c.relic_triggered(self.id());
        c.apply_status(Combatant::Player, Status::Power, EXTRA_DAMAGE);
    }
}
