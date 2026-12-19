use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;
use crate::status::Status;

pub struct SporeShot;

impl CardSpec for SporeShot {
    fn id(&self) -> CardId {
        CardId::SporeShot
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Starter
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Spore Shot",
            1,
            CardKind::Attack,
            CardTarget::Enemy,
            vec![
                Effect::Damage { amount: 4, hits: 1 },
                Effect::Apply {
                    status: Status::Spore,
                    amount: 2,
                },
            ],
        )
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.effects = vec![
            Effect::Damage { amount: 5, hits: 1 },
            Effect::Apply {
                status: Status::Spore,
                amount: 3,
            },
        ];
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "    ╭─╮",
            "   ╭┴─┴╮",
            "   │◦◦ ├╴··",
            "   │▒░ │  ◦",
            "   ╰───╯",
        ]
    }
}
