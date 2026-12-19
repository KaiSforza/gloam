use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::combat::Combat;
use crate::event::Combatant;

const HP_LOSS: i32 = 3;
const EXTRA_CARDS: i32 = 2;

pub struct OverfullSatchel;

impl Relic for OverfullSatchel {
    fn id(&self) -> RelicId {
        RelicId::OverfullSatchel
    }
    fn name(&self) -> &'static str {
        "Overfull Satchel"
    }
    fn description(&self) -> &'static str {
        "Draw 2 extra cards each turn. Lose 3 HP at the start of each combat."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Ancient
    }
    /// The part of the description that is the price, shown in red.
    fn drawback_text(&self) -> Option<&'static str> {
        Some("Lose 3 HP at the start of each combat.")
    }
    fn drawback(&self) -> Option<super::Drawback> {
        Some(super::Drawback::Ongoing)
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f0b1}' // briefcase
    }

    fn on_combat_start(&self, c: &mut Combat) {
        c.relic_triggered(self.id());
        // Unblockable: Block doesn't help.
        c.hit(Combatant::Player, HP_LOSS, true);
    }
    fn bonus_draw(&self, _: &mut Combat) -> i32 {
        EXTRA_CARDS
    }
}
