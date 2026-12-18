use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::combat::Combat;

pub struct BankedFlame;

impl Relic for BankedFlame {
    fn id(&self) -> RelicId {
        RelicId::BankedFlame
    }
    fn name(&self) -> &'static str {
        "Banked Flame"
    }
    fn description(&self) -> &'static str {
        "Unspent Energy (up to 2) carries into the next turn."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Rare
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn icon(&self) -> char {
        '\u{f19c}' // bank
    }

    fn on_turn_end(&self, c: &mut Combat) {
        let kept = c.player.energy.clamp(0, 2);
        if kept > 0 {
            c.next_turn_energy += kept;
            c.relic_triggered(self.id());
        }
    }
}
