use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;

pub struct SparkDance;

impl CardSpec for SparkDance {
    fn id(&self) -> CardId {
        CardId::SparkDance
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Spark Dance",
            0,
            CardKind::Attack,
            CardTarget::Enemy,
            vec![],
        )
        .x_cost(true)
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.damage(if up > 0 { 3 } else { 2 }, 2);
    }
    fn art(&self) -> [&'static str; 5] {
        [" ✦   ✦", " ╲ ╲╱ ╱", "──✦  ✦──", " ╱ ╱╲ ╲", " ✦   ✦"]
    }
}
