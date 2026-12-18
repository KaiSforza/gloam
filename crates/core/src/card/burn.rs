use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct Burn;

impl CardSpec for Burn {
    fn id(&self) -> CardId {
        CardId::Burn
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Status
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn def(&self) -> CardDef {
        CardDef::new("Burn", 0, CardKind::StatusCard, CardTarget::None, vec![])
            .unplayable()
            .end_of_turn_in_hand(vec![Effect::TakeDamage(2)])
    }
    fn art(&self) -> [&'static str; 5] {
        ["     ╭╮", "    ╱██╲", "   ╱████╲", "   │▓██▓│", "   ╰▀▀▀▀╯"]
    }
}
