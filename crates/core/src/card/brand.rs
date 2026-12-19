use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget};
use crate::character::Character;

pub struct Brand;

impl CardSpec for Brand {
    fn id(&self) -> CardId {
        CardId::Brand
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Curse
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn def(&self) -> CardDef {
        CardDef::new("Brand", 0, CardKind::Curse, CardTarget::None, vec![])
            .unplayable()
            .eternal()
    }
    fn art(&self) -> [&'static str; 5] {
        [
            " ╱───────╲  ",
            " │ ╲   ╱ │  ",
            " │   ╳   │  ",
            " │ ╱   ╲ │  ",
            " ╲───────╱  ",
        ]
    }
}
