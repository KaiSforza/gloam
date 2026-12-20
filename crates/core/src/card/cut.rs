use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;

pub struct Cut;

impl CardSpec for Cut {
    fn id(&self) -> CardId {
        CardId::Cut
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Starter
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Cut", 1, CardKind::Attack, CardTarget::Enemy, vec![])
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.damage(if up > 0 { 8 } else { 6 }, 1);
    }
    fn art(&self) -> [&'static str; 5] {
        ["      ╱╱", "     ╱╱", "  ╲ ╱╱", "  ━╋╱", "   ┃"]
    }
}
