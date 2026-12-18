use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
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
            vec![Effect::Damage { amount: 2, hits: 2 }],
        )
        .x_cost(true)
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.plus_damage(1);
    }
    fn art(&self) -> [&'static str; 5] {
        [" ✦   ✦", " ╲ ╲╱ ╱", "──✦  ✦──", " ╱ ╱╲ ╲", " ✦   ✦"]
    }
}
