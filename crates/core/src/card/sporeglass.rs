use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct Sporeglass;

impl CardSpec for Sporeglass {
    fn id(&self) -> CardId {
        CardId::Sporeglass
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Sporeglass",
            1,
            CardKind::Attack,
            CardTarget::Enemy,
            vec![
                Effect::MushAttack {
                    amount: 5,
                    hp_multiplier: 0,
                    hits: 1,
                },
                Effect::SporeFromMush,
            ],
        )
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.effects = vec![
            Effect::MushAttack {
                amount: 8,
                hp_multiplier: 0,
                hits: 1,
            },
            Effect::SporeFromMush,
        ];
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "   ╭────╮",
            "   │◦  ◦│",
            "   │╭──╮│",
            "   │╰┬─╯│",
            "   ╰─┴──╯",
        ]
    }
}
