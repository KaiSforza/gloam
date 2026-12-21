use super::bramble_veil::THORNS_FOR_A_TURN;
use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;

pub struct BarbedWick;

impl CardSpec for BarbedWick {
    fn id(&self) -> CardId {
        CardId::BarbedWick
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Barbed Wick", 1, CardKind::Skill, CardTarget::None, vec![])
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.block(if up > 0 { 6 } else { 4 })
            .custom(&THORNS_FOR_A_TURN, 2);
    }
    fn art(&self) -> [&'static str; 5] {
        ["   ╲ ╱ ", "  ─ ▲ ─", "  ╱ │ ╲", "  ─ ┃ ─", "   ╱┃╲ "]
    }
}
