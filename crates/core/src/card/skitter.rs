use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;

pub struct Skitter;

impl CardSpec for Skitter {
    fn id(&self) -> CardId {
        CardId::Skitter
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Skitter", 0, CardKind::Attack, CardTarget::Enemy, vec![])
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.damage(if up > 0 { 3 } else { 2 }, 2);
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "      ◉     ",
            "   ╱╲▟█▙╱╲  ",
            "  ╱╱ ╰─╯ ╲╲ ",
            "  ╵╵     ╵╵ ",
            "    ╵   ╵   ",
        ]
    }
}
