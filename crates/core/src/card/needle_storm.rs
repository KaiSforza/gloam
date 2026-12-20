use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;

pub struct NeedleStorm;

impl CardSpec for NeedleStorm {
    fn id(&self) -> CardId {
        CardId::NeedleStorm
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Needle Storm",
            2,
            CardKind::Attack,
            CardTarget::AllEnemies,
            vec![],
        )
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.damage(if up > 0 { 4 } else { 3 }, 2);
    }
    fn art(&self) -> [&'static str; 5] {
        [
            " ▲ ▲ ▲ ▲ ▲  ",
            " │ │ │ │ │  ",
            " ╵ ╵ ╵ ╵ ╵  ",
            "  ▲ ▲ ▲ ▲   ",
            "  │ │ │ │   ",
        ]
    }
}
