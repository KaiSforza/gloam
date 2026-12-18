use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct Ambush;

impl CardSpec for Ambush {
    fn id(&self) -> CardId {
        CardId::Ambush
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Ambush",
            1,
            CardKind::Attack,
            CardTarget::Enemy,
            vec![Effect::Damage { amount: 8, hits: 1 }],
        )
        .innate()
    }

    fn upgrade(&self, d: &mut CardDef) {
        d.plus_damage(3);
    }
    fn art(&self) -> [&'static str; 5] {
        ["    ▄▄▄", "   ▄███▄", "  ▀▀▀█▀▀▀", "     █", "    ▀▀▀"]
    }
}
