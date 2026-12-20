use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;
use crate::status::Status;

pub struct BarbedWick;

impl CardSpec for BarbedWick {
    fn id(&self) -> CardId {
        CardId::BarbedWick
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Barbed Wick",
            1,
            CardKind::Skill,
            CardTarget::None,
            vec![
                Effect::Block(4),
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
            "   ╲ ╱ ",
            "  ─ ▲ ─",
            "  ╱ │ ╲",
            "  ─ ┃ ─",
            "   ╱┃╲ ",
        ]
    }
}
