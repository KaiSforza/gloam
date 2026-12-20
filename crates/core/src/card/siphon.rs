use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;

pub struct Siphon;

impl CardSpec for Siphon {
    fn id(&self) -> CardId {
        CardId::Siphon
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Siphon", 1, CardKind::Skill, CardTarget::None, vec![]).exhaust()
    }

    fn script(&self, _up: u32, s: &mut Script) {
        s.draw(2);
    }

    fn upgrade(&self, d: &mut CardDef) {
        d.exhaust = false;
    }
    fn art(&self) -> [&'static str; 5] {
        ["╲  │  ╱", " ╲ │ ╱", "  ╲│╱", "   ▼", "  ╰─╯"]
    }
}
