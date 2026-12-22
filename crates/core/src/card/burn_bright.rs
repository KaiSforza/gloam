use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;
use crate::status::Status;

pub struct BurnBright;

impl CardSpec for BurnBright {
    fn id(&self) -> CardId {
        CardId::BurnBright
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Rare
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Burn Bright", 0, CardKind::Skill, CardTarget::None, vec![])
            .x_cost(true)
            .exhaust()
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.apply_self(Status::Strength, if up > 0 { 2 } else { 1 });
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "  ✦  ✧  ✦   ",
            "     ╱╲     ",
            "    ╱▓▓╲    ",
            "   │▓██▓│   ",
            "    ╲▓▓╱    ",
        ]
    }
}
