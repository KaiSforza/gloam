use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;

pub struct Slipstream;

impl CardSpec for Slipstream {
    fn id(&self) -> CardId {
        CardId::Slipstream
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Slipstream", 1, CardKind::Skill, CardTarget::None, vec![])
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.block(if up > 0 { 6 } else { 4 }).draw(1);
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "  ──────╮",
            " ─────╮ │",
            "  ─────╯",
            " ───────╮",
            "  ──────╯",
        ]
    }
}
