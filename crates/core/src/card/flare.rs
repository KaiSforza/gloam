use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct Flare;

impl CardSpec for Flare {
    fn id(&self) -> CardId {
        CardId::Flare
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Starter
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Flare",
            0,
            CardKind::Attack,
            CardTarget::Enemy,
            vec![Effect::Damage { amount: 4, hits: 1 }, Effect::Energy(1)],
        )
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.plus_damage(2);
    }
    fn art(&self) -> [&'static str; 5] {
        ["  ╲ │ ╱", "   ╲│╱", " ──◉◉──", "   ╱│╲", "  ╱ │ ╲"]
    }
}
