use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct Torpor;

impl CardSpec for Torpor {
    fn id(&self) -> CardId {
        CardId::Torpor
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Curse
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn def(&self) -> CardDef {
        CardDef::new("Torpor", 0, CardKind::Curse, CardTarget::None, vec![])
            .unplayable()
            .end_of_turn_in_hand(vec![Effect::DrawLess(2)])
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "   ╭─────╮  ",
            "  ╭╯ z z ╰╮ ",
            "  │  z  z │ ",
            "  ╰╮░░░░░╭╯ ",
            "   ╰─────╯  ",
        ]
    }
}
