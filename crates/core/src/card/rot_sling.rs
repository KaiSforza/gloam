use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;
use crate::status::Status;

pub struct RotSling;

impl CardSpec for RotSling {
    fn id(&self) -> CardId {
        CardId::RotSling
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Rot Sling",
            2,
            CardKind::Attack,
            CardTarget::AllEnemies,
            vec![
                Effect::Damage { amount: 9, hits: 1 },
                Effect::Apply {
                    status: Status::Spore,
                    amount: 2,
                },
            ],
        )
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.effects = vec![
            Effect::Damage {
                amount: 12,
                hits: 1,
            },
            Effect::Apply {
                status: Status::Spore,
                amount: 3,
            },
        ];
    }
    fn art(&self) -> [&'static str; 5] {
        [
            " ╲   ╱",
            "  ╲ ╱  ╭─╮",
            "   ╳───╰┬╯",
            "   │  ·  ◦",
            "   ╵ · ◦",
        ]
    }
}
