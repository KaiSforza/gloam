use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct Ache;

impl CardSpec for Ache {
    fn id(&self) -> CardId {
        CardId::Ache
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Curse
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn def(&self) -> CardDef {
        CardDef::new("Ache", 0, CardKind::Curse, CardTarget::None, vec![])
            .unplayable()
            .end_of_turn_in_hand(vec![Effect::TakeDamage(1)])
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "     ╱╲     ",
            "    ╱  ╲    ",
            "     ╲╱╲    ",
            "     ╱╲╱    ",
            "    ╱  ╲    ",
        ]
    }
}
