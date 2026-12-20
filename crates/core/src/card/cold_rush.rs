use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;

pub struct ColdRush;

impl CardSpec for ColdRush {
    fn id(&self) -> CardId {
        CardId::ColdRush
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Rare
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Cold Rush", 0, CardKind::Skill, CardTarget::None, vec![]).exhaust()
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.energy(1).draw(if up > 0 { 3 } else { 2 });
    }
    fn art(&self) -> [&'static str; 5] {
        ["    ╱╲", "   ╱╱╲╲", "  ╱ ╱╲ ╲", "    ╱╲", "   ╱  ╲"]
    }
}
