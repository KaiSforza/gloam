use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct Gnaw;

impl CardSpec for Gnaw {
    fn id(&self) -> CardId {
        CardId::Gnaw
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Curse
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn def(&self) -> CardDef {
        CardDef::new("Gnaw", 0, CardKind::Curse, CardTarget::None, vec![])
            .unplayable()
            .ethereal()
            .end_of_turn_in_hand(vec![Effect::TakeDamage(3)])
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "  ╲╲ ╲╲ ╲╲",
            " ──▼──▼──▼──",
            " ╭╯ ╰╯ ╰╯ ╰╮",
            " ╰╮ ╭╮ ╭╮ ╭╯",
            "   ╲╱ ╲╱ ╲╱",
        ]
    }
}
