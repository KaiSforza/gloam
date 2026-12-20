use super::{Rarity, Relic, RelicId, Trigger};
use crate::character::Character;
use crate::effect::Script;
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

    fn script(&self, when: Trigger, s: &mut Script) {
        if when == Trigger::CombatStart {
            s.apply_self(Status::Steadfast, 6);
        }
    }
}
