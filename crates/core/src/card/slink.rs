use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;

pub struct Slink;

impl CardSpec for Slink {
    fn id(&self) -> CardId {
        CardId::Slink
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Slink", 1, CardKind::Skill, CardTarget::None, vec![]).retain()
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.block(if up > 0 { 11 } else { 8 });
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "    ╭─╮",
            "   ╭╯ ╰╮",
            "  ╭╯   ╰─╮",
            " ╭╯  ◉   ╰╮",
            "╰╯╲╱╲╱╲╱╲╱╯",
        ]
    }
}
