use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct SliverStorm;

impl CardSpec for SliverStorm {
    fn id(&self) -> CardId {
        CardId::SliverStorm
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Sliver Storm",
            1,
            CardKind::Skill,
            CardTarget::None,
            vec![Effect::AddToHand {
                card: CardId::Sliver,
                count: 3,
            }],
        )
        .exhaust()
    }

    fn upgrade(&self, d: &mut CardDef) {
        d.exhaust = false;
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "  ╱   ╱   ╱ ",
            " ◢   ◢   ◢  ",
            "    ╱    ╱  ",
            "   ◢    ◢   ",
            "  ·   ·   · ",
        ]
    }
}
