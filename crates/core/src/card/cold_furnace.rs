use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;

pub struct ColdFurnace;

impl CardSpec for ColdFurnace {
    fn id(&self) -> CardId {
        CardId::ColdFurnace
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Cold Furnace",
            4,
            CardKind::Attack,
            CardTarget::AllEnemies,
            vec![],
        )
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.damage(if up > 0 { 26 } else { 20 }, 1)
            .block(if up > 0 { 10 } else { 8 });
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "╭───────╮",
            "│ ░░░░░ │",
            "│ ░███░ │",
            "│ ░░░░░ │",
            "╰──▔▔▔──╯",
        ]
    }
}
