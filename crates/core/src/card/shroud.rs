use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct Shroud;

impl CardSpec for Shroud {
    fn id(&self) -> CardId {
        CardId::Shroud
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Starter
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Shroud",
            1,
            CardKind::Skill,
            CardTarget::None,
            vec![Effect::Block(5)],
        )
    }

    fn upgrade(&self, d: &mut CardDef) {
        d.plus_block(3);
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "  ╭───╮  ",
            " ╱ ╲ ╱ ╲ ",
            "│   ╳   │",
            "│  ╱ ╲  │",
            "╰───────╯",
        ]
    }
}
