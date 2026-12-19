use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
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
            vec![Effect::Damage { amount: 2, hits: 1 }],
        )
        .x_cost(true)
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.plus_damage(1);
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
