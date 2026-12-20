use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;

pub struct RainJar;

impl CardSpec for RainJar {
    fn id(&self) -> CardId {
        CardId::RainJar
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Rain Jar", 1, CardKind::Skill, CardTarget::None, vec![])
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.grow_mush(3).draw(if up > 0 { 2 } else { 1 });
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "  ╭──────╮",
            "  │╵ ╵ ╵ │",
            "  │  ╭─╮ │",
            "  │≈≈╰┬╯≈│",
            "  ╰───┴──╯",
        ]
    }
}
