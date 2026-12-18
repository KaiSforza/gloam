use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct RecklessDash;

impl CardSpec for RecklessDash {
    fn id(&self) -> CardId {
        CardId::RecklessDash
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Wild Dash",
            0,
            CardKind::Skill,
            CardTarget::None,
            vec![Effect::Draw(3), Effect::DiscardRandom(2)],
        )
    }

    fn upgrade(&self, d: &mut CardDef) {
        d.fewer_random_discards(1);
    }
    fn art(&self) -> [&'static str; 5] {
        ["  ╱╱ ╱╱ ╱╱▶", " ╱╱ ╱╱ ╱╱▶", "  ╱╱ ╱╱ ╱╱▶", " ╱╱ ╱╱ ╱╱▶", ""]
    }
}
