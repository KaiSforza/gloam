use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct Skitter;

impl CardSpec for Skitter {
    fn id(&self) -> CardId {
        CardId::Skitter
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Skitter",
            0,
            CardKind::Attack,
            CardTarget::Enemy,
            vec![Effect::Damage { amount: 2, hits: 2 }],
        )
    }

    fn upgrade(&self, d: &mut CardDef) {
        d.plus_damage(1);
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "      ◉     ",
            "   ╱╲▟█▙╱╲  ",
            "  ╱╱ ╰─╯ ╲╲ ",
            "  ╵╵     ╵╵ ",
            "    ╵   ╵   ",
        ]
    }
}
