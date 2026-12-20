use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;

pub struct Sliver;

impl CardSpec for Sliver {
    fn id(&self) -> CardId {
        CardId::Sliver
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Special
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Sliver", 0, CardKind::Attack, CardTarget::Enemy, vec![]).exhaust()
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.damage(if up > 0 { 6 } else { 4 }, 1);
    }
    fn art(&self) -> [&'static str; 5] {
        ["", "     ╱╱", "    ◢╱", "   ╱╱", ""]
    }
}
