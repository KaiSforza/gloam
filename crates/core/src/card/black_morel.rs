use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct BlackMorel;

impl CardSpec for BlackMorel {
    fn id(&self) -> CardId {
        CardId::BlackMorel
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Rare
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Black Morel",
            2,
            CardKind::Attack,
            CardTarget::Enemy,
            vec![
                Effect::MushAttack {
                    amount: 8,
                    hp_multiplier: 2,
                    hits: 1,
                },
                Effect::RemoveMush,
            ],
        )
        .exhaust()
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.effects = vec![
            Effect::MushAttack {
                amount: 14,
                hp_multiplier: 2,
                hits: 1,
            },
            Effect::RemoveMush,
        ];
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "    ╱▓╲",
            "   ╱╳╳╳╲  ✦",
            "  │╳▓╳▓╳╲  ·",
            "   ╲╳╳╳╯  ·",
            "    ╵ ╰╴",
        ]
    }
}
