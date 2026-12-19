use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;
use crate::status::Status;

pub struct HedgeOfGills;

impl CardSpec for HedgeOfGills {
    fn id(&self) -> CardId {
        CardId::HedgeOfGills
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Hedge of Gills",
            1,
            CardKind::Power,
            CardTarget::None,
            vec![Effect::ApplySelf {
                status: Status::HedgeOfGills,
                amount: 2,
            }],
        )
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.effects = vec![Effect::ApplySelf {
            status: Status::HedgeOfGills,
            amount: 3,
        }];
    }
    fn art(&self) -> [&'static str; 5] {
        [
            " ▲   ▲   ▲",
            " ╭╮ ╭╮ ╭╮",
            "╱▓▓╲▓▓╲▓▓╲",
            "╰┬┬┴┬┬┴┬┬╯",
            " ││ ││ ││",
        ]
    }
}
