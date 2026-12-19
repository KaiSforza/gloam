use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct Fade;

impl CardSpec for Fade {
    fn id(&self) -> CardId {
        CardId::Fade
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Starter
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Fade",
            1,
            CardKind::Skill,
            CardTarget::None,
            vec![Effect::Block(7), Effect::Discard(1)],
        )
    }

    fn upgrade(&self, d: &mut CardDef) {
        d.plus_block(3);
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "    ▓▒░     ",
            "   ▒▒░░     ",
            "  ░▒░░      ",
            "   ░░       ",
            "    ░       ",
        ]
    }
}
