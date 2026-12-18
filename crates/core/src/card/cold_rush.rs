use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct ColdRush;

impl CardSpec for ColdRush {
    fn id(&self) -> CardId {
        CardId::ColdRush
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Rare
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Cold Rush",
            0,
            CardKind::Skill,
            CardTarget::None,
            vec![Effect::Energy(1), Effect::Draw(2)],
        )
        .exhaust()
    }

    fn upgrade(&self, d: &mut CardDef) {
        d.plus_draw(1);
    }
    fn art(&self) -> [&'static str; 5] {
        ["    ╱╲", "   ╱╱╲╲", "  ╱ ╱╲ ╲", "    ╱╲", "   ╱  ╲"]
    }
}
