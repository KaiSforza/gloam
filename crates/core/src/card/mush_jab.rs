use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct MushJab;

impl CardSpec for MushJab {
    fn id(&self) -> CardId {
        CardId::MushJab
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Starter
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Mush Jab",
            1,
            CardKind::Attack,
            CardTarget::Enemy,
            vec![Effect::MushAttack {
                amount: 1,
                hp_multiplier: 1,
                hits: 1,
            }],
        )
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.effects = vec![Effect::MushAttack {
            amount: 2,
            hp_multiplier: 1,
            hits: 1,
        }];
    }
    fn art(&self) -> [&'static str; 5] {
        ["    ╭─╮", "   ╭┴─┴╮", "   │◦◦ ├━━╸", "   │▒░ │", "   ╰───╯"]
    }
}
