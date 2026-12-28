use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::combat::Combat;

pub struct PressedPosy;

/// HP healed by the first gray card played in a fight.
pub const HEAL: i32 = 5;

impl Relic for PressedPosy {
    fn id(&self) -> RelicId {
        RelicId::PressedPosy
    }
    fn name(&self) -> &'static str {
        "Pressed Posy"
    }
    fn description(&self) -> &'static str {
        "The first gray card you play each fight heals 5 HP."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Ancient
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f024a}' // nf-md-flower
    }

    fn on_first_gray_card_played(&self, c: &mut Combat) {
        c.relic_triggered(self.id());
        c.heal_player(HEAL);
    }
}
