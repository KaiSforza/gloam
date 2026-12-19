use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct Flicker;

impl CardSpec for Flicker {
    fn id(&self) -> CardId {
        CardId::Flicker
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Flicker",
            1,
            CardKind::Attack,
            CardTarget::Enemy,
            vec![Effect::Damage { amount: 2, hits: 3 }, Effect::Block(3)],
        )
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.plus_damage(1);
        d.plus_block(1);
    }
    fn art(&self) -> [&'static str; 5] {
        ["   ╻  ╻", "  ╱│╲╱│╲", " ╱ │╳╳│ ╲", "   ╵  ╵", "  ░ ░ ░ "]
    }
}
