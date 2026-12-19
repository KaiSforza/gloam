use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct Flurry;

impl CardSpec for Flurry {
    fn id(&self) -> CardId {
        CardId::Flurry
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Flurry",
            1,
            CardKind::Attack,
            CardTarget::Enemy,
            vec![Effect::Damage { amount: 3, hits: 3 }],
        )
    }

    fn upgrade(&self, d: &mut CardDef) {
        d.plus_damage(1);
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "     ╱╱     ",
            "   ╱╱       ",
            "  ━━━━━╸ ✦  ",
            "   ╲╲       ",
            "     ╲╲     ",
        ]
    }
}
