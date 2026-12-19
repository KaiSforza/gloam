use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;
use crate::status::Status;

pub struct RingOfRot;

impl CardSpec for RingOfRot {
    fn id(&self) -> CardId {
        CardId::RingOfRot
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Rare
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Ring of Rot",
            2,
            CardKind::Power,
            CardTarget::None,
            vec![Effect::ApplySelf {
                status: Status::RingOfRot,
                amount: 2,
            }],
        )
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.effects = vec![Effect::ApplySelf {
            status: Status::RingOfRot,
            amount: 3,
        }];
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "     ◦",
            "  ╭─╮ ╭─╮",
            " ╭╯▒╰─╯▒╰╮",
            " ╰╮▒◦─◦▒╭╯",
            "  ╰─────╯",
        ]
    }
}
