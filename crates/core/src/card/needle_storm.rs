use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct NeedleStorm;

impl CardSpec for NeedleStorm {
    fn id(&self) -> CardId {
        CardId::NeedleStorm
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Needle Storm",
            2,
            CardKind::Attack,
            CardTarget::AllEnemies,
            vec![Effect::Damage { amount: 3, hits: 2 }],
        )
    }

    fn upgrade(&self, d: &mut CardDef) {
        d.plus_damage(1);
    }
    fn art(&self) -> [&'static str; 5] {
        [
            " ▲ ▲ ▲ ▲ ▲  ",
            " │ │ │ │ │  ",
            " ╵ ╵ ╵ ╵ ╵  ",
            "  ▲ ▲ ▲ ▲   ",
            "  │ │ │ │   ",
        ]
    }
}
