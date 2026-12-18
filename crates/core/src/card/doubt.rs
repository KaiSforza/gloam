use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget};
use crate::character::Character;

pub struct Doubt;

impl CardSpec for Doubt {
    fn id(&self) -> CardId {
        CardId::Doubt
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Curse
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn def(&self) -> CardDef {
        CardDef::new("Doubt", 0, CardKind::Curse, CardTarget::None, vec![]).unplayable()
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "   ╭────╮",
            "  ╱  ?   ╲",
            " │  ?  ?  │",
            "  ╲   ?  ╱",
            "   ╰────╯",
        ]
    }
}
