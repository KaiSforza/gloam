use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct Kindling;

impl CardSpec for Kindling {
    fn id(&self) -> CardId {
        CardId::Kindling
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Starter
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Kindling",
            0,
            CardKind::Skill,
            CardTarget::None,
            vec![Effect::EnergyNext(1), Effect::Draw(1)],
        )
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.plus_draw(1);
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "     ╷      ",
            "    ╱╲      ",
            "   ╱░░╲     ",
            "    ╲╱      ",
            "   ╱╳╲      ",
        ]
    }
}
