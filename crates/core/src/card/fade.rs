use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;

pub struct Fade;

impl CardSpec for Fade {
    fn id(&self) -> CardId {
        CardId::Fade
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Starter
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Fade", 1, CardKind::Skill, CardTarget::None, vec![])
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.block(if up > 0 { 10 } else { 7 }).discard(1);
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "    ▓▒░     ",
            "   ▒▒░░     ",
            "  ░▒░░      ",
            "   ░░       ",
            "    ░       ",
        ]
    }
}
