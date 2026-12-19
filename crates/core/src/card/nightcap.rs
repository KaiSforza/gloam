use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;
use crate::status::Status;

pub struct Nightcap;

impl CardSpec for Nightcap {
    fn id(&self) -> CardId {
        CardId::Nightcap
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Nightcap",
            1,
            CardKind::Skill,
            CardTarget::Enemy,
            vec![
                Effect::Apply {
                    status: Status::Spore,
                    amount: 3,
                },
                Effect::MushBlock(5),
            ],
        )
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.effects = vec![
            Effect::Apply {
                status: Status::Spore,
                amount: 4,
            },
            Effect::MushBlock(6),
        ];
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "    ☾    ·",
            "  ╭─────╮",
            " ╱▓ · ░  ╲",
            " ╰───┬───╯",
            "   · │ ◦",
        ]
    }
}
