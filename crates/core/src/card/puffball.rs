use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;
use crate::status::Status;

pub struct Puffball;

impl CardSpec for Puffball {
    fn id(&self) -> CardId {
        CardId::Puffball
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Puffball",
            1,
            CardKind::Attack,
            CardTarget::AllEnemies,
            vec![
                Effect::Damage { amount: 3, hits: 1 },
                Effect::Apply {
                    status: Status::Spore,
                    amount: 1,
                },
            ],
        )
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.effects = vec![
            Effect::Damage { amount: 4, hits: 1 },
            Effect::Apply {
                status: Status::Spore,
                amount: 2,
            },
        ];
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "    ╭─╮",
            "   ╱░░░╲",
            "  │░◦░◦░│╌◦",
            "   ╲░░░╱ ·",
            "    ╰─╯  ˙",
        ]
    }
}
