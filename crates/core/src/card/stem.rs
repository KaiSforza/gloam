use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;

pub struct Stem;

impl CardSpec for Stem {
    fn id(&self) -> CardId {
        CardId::Stem
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Starter
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Stem", 1, CardKind::Attack, CardTarget::Enemy, vec![])
    }
    fn script(&self, up: bool, s: &mut Script) {
        s.damage(if up { 8 } else { 6 }, 1);
    }
    fn art(&self) -> [&'static str; 5] {
        ["  ╭───╮", " ╱ · · ╲", " ╰─┬─┤━━━╸", "   │││", "  ╱─┴─╲"]
    }
}
