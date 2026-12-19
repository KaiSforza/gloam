use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct Stem;

impl CardSpec for Stem {
    fn id(&self) -> CardId {
        CardId::Stem
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Starter
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Stem",
            1,
            CardKind::Attack,
            CardTarget::Enemy,
            vec![Effect::Damage { amount: 6, hits: 1 }],
        )
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.effects = vec![Effect::Damage { amount: 8, hits: 1 }];
    }
    fn art(&self) -> [&'static str; 5] {
        ["  ╭───╮", " ╱ · · ╲", " ╰─┬─┤━━━╸", "   │││", "  ╱─┴─╲"]
    }
}
