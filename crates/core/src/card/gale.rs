use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;

pub struct Gale;

impl CardSpec for Gale {
    fn id(&self) -> CardId {
        CardId::Gale
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Gale", 1, CardKind::Attack, CardTarget::AllEnemies, vec![])
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.damage(if up > 0 { 6 } else { 4 }, 1);
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "  ───────╮",
            " ─────────╯",
            "  ───────╮",
            " ─────────╯",
            "  ─────╮",
        ]
    }
}
