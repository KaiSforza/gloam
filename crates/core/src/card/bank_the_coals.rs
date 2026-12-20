use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;

pub struct BankTheCoals;

impl CardSpec for BankTheCoals {
    fn id(&self) -> CardId {
        CardId::BankTheCoals
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Bank Coals", 1, CardKind::Skill, CardTarget::None, vec![])
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.block(4).energy_next(if up > 0 { 3 } else { 2 });
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "  ▄▄▄▄▄▄",
            "  █░▒▓▒░█",
            "  █▒▓█▓▒█",
            "  ▀▀▀▀▀▀▀",
            "   ░░░░ ",
        ]
    }
}
