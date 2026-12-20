use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;

pub struct Shroud;

impl CardSpec for Shroud {
    fn id(&self) -> CardId {
        CardId::Shroud
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Starter
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Shroud", 1, CardKind::Skill, CardTarget::None, vec![])
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.block(if up > 0 { 8 } else { 5 });
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "  ╭───╮  ",
            " ╱ ╲ ╱ ╲ ",
            "│   ╳   │",
            "│  ╱ ╲  │",
            "╰───────╯",
        ]
    }
}
