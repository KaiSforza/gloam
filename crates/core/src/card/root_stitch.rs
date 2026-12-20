use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;

pub struct RootStitch;

impl CardSpec for RootStitch {
    fn id(&self) -> CardId {
        CardId::RootStitch
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Root Stitch", 1, CardKind::Skill, CardTarget::None, vec![])
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.grow_mush(5).block(if up > 0 { 7 } else { 4 });
    }
    fn art(&self) -> [&'static str; 5] {
        ["    ╭──╮", "    ╰┬─╯", "     │", "  ╲  │  ╱", "  ═╪═╧═╪══"]
    }
}
