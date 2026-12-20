use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;

pub struct CinderPass;

impl CardSpec for CinderPass {
    fn id(&self) -> CardId {
        CardId::CinderPass
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Cinder Pass", 0, CardKind::Skill, CardTarget::None, vec![])
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.block(if up > 0 { 5 } else { 3 })
            .cut_next_card(if up > 0 { 3 } else { 2 });
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "   ░   ░    ",
            "  ░▒░  ░    ",
            "   ▒▓▒ ──▶  ",
            "  ░▒░  ░    ",
            "    ░   ░   ",
        ]
    }
}
