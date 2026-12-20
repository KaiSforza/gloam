use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;

pub struct Ambush;

impl CardSpec for Ambush {
    fn id(&self) -> CardId {
        CardId::Ambush
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Ambush", 1, CardKind::Attack, CardTarget::Enemy, vec![]).innate()
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.damage(if up > 0 { 11 } else { 8 }, 1);
    }
    fn art(&self) -> [&'static str; 5] {
        ["    ▄▄▄", "   ▄███▄", "  ▀▀▀█▀▀▀", "     █", "    ▀▀▀"]
    }
}
