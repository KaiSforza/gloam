use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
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
        CardDef::new(
            "Trim Wick",
            0,
            CardKind::Skill,
            CardTarget::None,
            vec![Effect::Block(3), Effect::Energy(1)],
        )
        .exhaust()
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.effects.push(Effect::Draw(1));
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
