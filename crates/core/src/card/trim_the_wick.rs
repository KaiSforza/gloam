use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;

pub struct TrimTheWick;

impl CardSpec for TrimTheWick {
    fn id(&self) -> CardId {
        CardId::TrimTheWick
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Trim Wick", 0, CardKind::Skill, CardTarget::None, vec![]).exhaust()
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.block(3).energy(1);
        if up > 0 {
            s.draw(1);
        }
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "     ╻      ",
            "    ╱│╲     ",
            "   ╱ ╳ ╲    ",
            "  ╲ ╱┃      ",
            "   ╳ ┴      ",
        ]
    }
}
