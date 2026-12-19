use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct Rekindle;

impl CardSpec for Rekindle {
    fn id(&self) -> CardId {
        CardId::Rekindle
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Rekindle",
            1,
            CardKind::Skill,
            CardTarget::None,
            vec![Effect::Block(5), Effect::CutCostHand { amount: 1 }],
        )
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.cost = 0;
    }
    fn art(&self) -> [&'static str; 5] {
        ["  ╻ ╻ ╻", "  ┃ ┃ ┃", "╭─┴─┴─┴─╮", "│ ▓ ▓ ▓ │", "╰───────╯"]
    }
}
