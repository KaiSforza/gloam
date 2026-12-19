use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;
use crate::status::Status;

pub struct Fangs;

impl CardSpec for Fangs {
    fn id(&self) -> CardId {
        CardId::Fangs
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Rare
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Fangs",
            1,
            CardKind::Power,
            CardTarget::None,
            vec![Effect::ApplySelf {
                status: Status::Fangs,
                amount: 1,
            }],
        )
    }

    fn upgrade(&self, d: &mut CardDef) {
        d.cost = 0;
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "  ╭──────╮  ",
            " ╱ ▼    ▼ ╲ ",
            " │        │ ",
            " ╲ ▲    ▲ ╱ ",
            "  ╰──────╯  ",
        ]
    }
}
