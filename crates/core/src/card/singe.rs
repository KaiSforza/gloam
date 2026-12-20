use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;

pub struct Singe;

impl CardSpec for Singe {
    fn id(&self) -> CardId {
        CardId::Singe
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Starter
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Singe", 1, CardKind::Attack, CardTarget::Enemy, vec![])
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.damage(if up > 0 { 8 } else { 6 }, 1);
    }
    fn art(&self) -> [&'static str; 5] {
        ["     ╭╮", "    ╱╱╲", "   ╱╱ ╲╲", "   ╲╲ ╱╱", "    ╰╰╯"]
    }
}
