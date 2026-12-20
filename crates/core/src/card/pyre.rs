use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;

pub struct Pyre;

impl CardSpec for Pyre {
    fn id(&self) -> CardId {
        CardId::Pyre
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Pyre", 3, CardKind::Attack, CardTarget::Enemy, vec![]).exhaust()
    }
    fn script(&self, _up: u32, s: &mut Script) {
        s.damage(22, 1).block(6);
    }

    fn upgrade(&self, d: &mut CardDef) {
        d.exhaust = false;
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "  ╲▒▓▒╱",
            "  ╱▓██▓╲",
            " ╱▓████▓╲",
            "▕▓██████▓▏",
            "▔▔▔▔▔▔▔▔▔",
        ]
    }
}
