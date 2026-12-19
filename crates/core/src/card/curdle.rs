use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;
use crate::status::Status;

pub struct Curdle;

impl CardSpec for Curdle {
    fn id(&self) -> CardId {
        CardId::Curdle
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Curdle",
            2,
            CardKind::Skill,
            CardTarget::Enemy,
            vec![Effect::DoubleStatus {
                status: Status::Poison,
            }],
        )
        .exhaust()
    }

    fn upgrade(&self, d: &mut CardDef) {
        d.cost = 1;
    }
    fn art(&self) -> [&'static str; 5] {
        ["  ╭─╮ ╭─╮", "  │◦│ │◦│", "  ╰┬╯ ╰┬╯", "   ╰─╥─╯", "     ╨"]
    }
}
