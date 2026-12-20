use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;

pub struct AcornSeedBed;

impl CardSpec for AcornSeedBed {
    fn id(&self) -> CardId {
        CardId::AcornSeedBed
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Special
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Acorn Seed", 1, CardKind::Skill, CardTarget::None, vec![]).exhaust()
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.grow_mush(if up > 0 { 3 } else { 2 });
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
