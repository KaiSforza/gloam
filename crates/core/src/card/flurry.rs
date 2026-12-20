use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;

pub struct Flurry;

impl CardSpec for Flurry {
    fn id(&self) -> CardId {
        CardId::Flurry
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Flurry", 1, CardKind::Attack, CardTarget::Enemy, vec![])
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.damage(if up > 0 { 4 } else { 3 }, 3);
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "     ╱╱     ",
            "   ╱╱       ",
            "  ━━━━━╸ ✦  ",
            "   ╲╲       ",
            "     ╲╲     ",
        ]
    }
}
