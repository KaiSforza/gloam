use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;

pub struct TheLongNight;

impl CardSpec for TheLongNight {
    fn id(&self) -> CardId {
        CardId::TheLongNight
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Rare
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Long Night", 4, CardKind::Attack, CardTarget::Enemy, vec![]).exhaust()
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.damage(if up > 0 { 50 } else { 42 }, 1)
            .block(if up > 0 { 13 } else { 10 });
    }
    fn art(&self) -> [&'static str; 5] {
        ["  ▄▄▄▄▄", "▄█▀ ░ ▀█▄", "█▌ ░░░ ▐█", "▀█▄ ░ ▄█▀", "  ▀▀▀▀▀"]
    }
}
