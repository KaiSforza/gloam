use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::combat::Combat;
use crate::event::Combatant;
use crate::status::Status;

pub struct WardensKeyring;

impl Relic for WardensKeyring {
    fn id(&self) -> RelicId {
        RelicId::WardensKeyring
    }
    fn name(&self) -> &'static str {
        "Warden's Keyring"
    }
    fn description(&self) -> &'static str {
        "Keep up to 6 Block at the start of your turn."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Ancient
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f0fe}' // plus-square
    }

    fn on_combat_start(&self, c: &mut Combat) {
        c.relic_triggered(self.id());
        c.apply_status(Combatant::Player, Status::Steadfast, 6);
    }
}
