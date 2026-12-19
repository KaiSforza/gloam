use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct Guttering;

impl CardSpec for Guttering {
    fn id(&self) -> CardId {
        CardId::Guttering
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Guttering",
            1,
            CardKind::Skill,
            CardTarget::None,
            vec![Effect::Block(4), Effect::Energy(2), Effect::LoseHp(3)],
        )
        .exhaust()
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.effects = vec![Effect::Block(4), Effect::Energy(2), Effect::LoseHp(1)];
    }
    fn art(&self) -> [&'static str; 5] {
        ["    ╻", "   ╱│╲", "  ╱ ▓ ╲", "   ░▒░", "   ░ ░"]
    }
}
