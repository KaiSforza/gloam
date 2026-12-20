use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;

pub struct Wildfire;

impl CardSpec for Wildfire {
    fn id(&self) -> CardId {
        CardId::Wildfire
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Wildfire",
            0,
            CardKind::Attack,
            CardTarget::AllEnemies,
            vec![],
        )
        .x_cost(true)
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.damage(if up > 0 { 3 } else { 2 }, 1);
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "  ╱╲  ╱╲    ",
            " ╱▓▓╲╱▓▓╲   ",
            " ▓██▓██▓██  ",
            " ▓▓▓▓▓▓▓▓▓  ",
            " ░░░░░░░░░  ",
        ]
    }
}
