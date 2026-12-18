use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct Singe;

impl CardSpec for Singe {
    fn id(&self) -> CardId {
        CardId::Singe
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Starter
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Singe",
            1,
            CardKind::Attack,
            CardTarget::Enemy,
            vec![Effect::Damage { amount: 6, hits: 1 }],
        )
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.plus_damage(2);
    }
    fn art(&self) -> [&'static str; 5] {
        ["     ╭╮", "    ╱╱╲", "   ╱╱ ╲╲", "   ╲╲ ╱╱", "    ╰╰╯"]
    }
}
