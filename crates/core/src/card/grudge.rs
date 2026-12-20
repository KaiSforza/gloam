use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;
use crate::status::Status;

pub struct Grudge;

impl CardSpec for Grudge {
    fn id(&self) -> CardId {
        CardId::Grudge
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Rare
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Grudge", 1, CardKind::Power, CardTarget::None, vec![])
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.apply_self(Status::Spite, if up > 0 { 4 } else { 3 });
    }
    fn art(&self) -> [&'static str; 5] {
        ["  ╲╲  ╱╱", "   ╲╲╱╱", "    ╳╳", "   ╱╱╲╲", "  ╱╱  ╲╲"]
    }
}
