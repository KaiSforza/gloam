use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;

pub struct MushJab;

impl CardSpec for MushJab {
    fn id(&self) -> CardId {
        CardId::MushJab
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Starter
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Mush Jab", 1, CardKind::Attack, CardTarget::Enemy, vec![])
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.mush_attack(if up > 0 { 2 } else { 1 }, 1, 1);
    }
    fn art(&self) -> [&'static str; 5] {
        ["    ╭─╮", "   ╭┴─┴╮", "   │◦◦ ├━━╸", "   │▒░ │", "   ╰───╯"]
    }
}
