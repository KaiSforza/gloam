use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;

pub struct Guttering;

impl CardSpec for Guttering {
    fn id(&self) -> CardId {
        CardId::Guttering
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Guttering", 1, CardKind::Skill, CardTarget::None, vec![]).exhaust()
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.block(4).energy(2).lose_hp(if up > 0 { 1 } else { 3 });
    }
    fn art(&self) -> [&'static str; 5] {
        ["    ╻", "   ╱│╲", "  ╱ ▓ ╲", "   ░▒░", "   ░ ░"]
    }
}
