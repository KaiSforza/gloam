use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct ColdFurnace;

impl CardSpec for ColdFurnace {
    fn id(&self) -> CardId {
        CardId::ColdFurnace
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Cold Furnace",
            4,
            CardKind::Attack,
            CardTarget::AllEnemies,
            vec![Effect::Damage {
                amount: 24,
                hits: 1,
            }],
        )
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.plus_damage(6);
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "╭───────╮",
            "│ ░░░░░ │",
            "│ ░███░ │",
            "│ ░░░░░ │",
            "╰──▔▔▔──╯",
        ]
    }
}
