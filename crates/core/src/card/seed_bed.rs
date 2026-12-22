use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;

pub struct SeedBed;

impl CardSpec for SeedBed {
    fn id(&self) -> CardId {
        CardId::SeedBed
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Starter
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Seed Bed", 1, CardKind::Skill, CardTarget::None, vec![])
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.grow_mush(if up > 0 { 4 } else { 3 });
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "     ╭─╮",
            "    ╰─┬─╯",
            "      │",
            "  ▒▒▒▒┼▒▒▒▒",
            "    ╱─┴─╲",
        ]
    }
}
