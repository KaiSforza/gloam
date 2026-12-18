use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct Sliver;

impl CardSpec for Sliver {
    fn id(&self) -> CardId {
        CardId::Sliver
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Special
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Sliver",
            0,
            CardKind::Attack,
            CardTarget::Enemy,
            vec![Effect::Damage { amount: 4, hits: 1 }],
        )
        .exhaust()
    }

    fn upgrade(&self, d: &mut CardDef) {
        d.plus_damage(2);
    }
    fn art(&self) -> [&'static str; 5] {
        ["", "     ╱╱", "    ◢╱", "   ╱╱", ""]
    }
}
