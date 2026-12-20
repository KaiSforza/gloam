use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;
use crate::status::Status;

pub struct BrambleVeil;

impl CardSpec for BrambleVeil {
    fn id(&self) -> CardId {
        CardId::BrambleVeil
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Bramble Veil",
            1,
            CardKind::Skill,
            CardTarget::None,
            vec![
                Effect::Block(5),
                Effect::ApplySelf {
                    status: Status::Thorns,
                    amount: 2,
                },
            ],
        )
    }

    fn upgrade(&self, d: &mut CardDef) {
        d.plus_block(2);
    }
    fn art(&self) -> [&'static str; 5] {
        [
            " ╲│╱ ╲│╱ ╲ ",
            "╱─┼──┼──┼─╲",
            "│ ╳  ╳  ╳ │",
            "│╱ ╲╱ ╲╱ ╲│",
            "╰─────────╯",
        ]
    }
}
