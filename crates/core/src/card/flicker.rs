use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;

pub struct Flicker;

impl CardSpec for Flicker {
    fn id(&self) -> CardId {
        CardId::Flicker
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Flicker", 1, CardKind::Attack, CardTarget::Enemy, vec![])
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.damage(if up > 0 { 3 } else { 2 }, 3)
            .block(if up > 0 { 4 } else { 3 });
    }
    fn art(&self) -> [&'static str; 5] {
        ["   ╻  ╻", "  ╱│╲╱│╲", " ╱ │╳╳│ ╲", "   ╵  ╵", "  ░ ░ ░ "]
    }
}
