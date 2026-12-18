use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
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
        CardDef::new(
            "Slink",
            1,
            CardKind::Skill,
            CardTarget::None,
            vec![Effect::Block(8)],
        )
        .retain()
    }

    fn upgrade(&self, d: &mut CardDef) {
        d.plus_block(3);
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
