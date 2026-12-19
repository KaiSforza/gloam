use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget};
use crate::character::Character;

pub struct Haze;

impl CardSpec for Haze {
    fn id(&self) -> CardId {
        CardId::Haze
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Curse
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn def(&self) -> CardDef {
        CardDef::new("Haze", 0, CardKind::Curse, CardTarget::None, vec![])
            .unplayable()
            .ethereal()
    }
    fn art(&self) -> [&'static str; 5] {
        [
            " ░░░▒▒░░░   ",
            "   ▒▒▒▒░░   ",
            " ░░░░▒▒▒▒   ",
            "  ▒▒▒░░░░   ",
            " ░░░▒▒░░    ",
        ]
    }
}
