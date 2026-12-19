use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;
use crate::status::Status;

pub struct CrookedStem;

impl CardSpec for CrookedStem {
    fn id(&self) -> CardId {
        CardId::CrookedStem
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Crooked Stem",
            1,
            CardKind::Attack,
            CardTarget::Enemy,
            vec![
                Effect::Damage { amount: 5, hits: 1 },
                Effect::Apply {
                    status: Status::Weak,
                    amount: 1,
                },
            ],
        )
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.effects = vec![
            Effect::Damage { amount: 6, hits: 1 },
            Effect::Apply {
                status: Status::Weak,
                amount: 2,
            },
        ];
    }
    fn art(&self) -> [&'static str; 5] {
        ["    ╭╮", "    ╰╮╲", "  ╭──╯│", " ╭╯ ╭─╯", " ╰╴ ╰╴"]
    }
}
