use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;
use crate::status::Status;

pub struct SwiftShadow;

impl CardSpec for SwiftShadow {
    fn id(&self) -> CardId {
        CardId::SwiftShadow
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Rare
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Swift Shadow",
            1,
            CardKind::Power,
            CardTarget::None,
            vec![Effect::ApplySelf {
                status: Status::Dexterity,
                amount: 2,
            }],
        )
    }

    fn upgrade(&self, d: &mut CardDef) {
        d.plus_self(Status::Dexterity, 1);
    }
    fn art(&self) -> [&'static str; 5] {
        ["▓▒░", "▓▓▒▒░░  ◢▶", "▓▓▓▒▒▒░░░▶", "▓▓▒▒░░  ◥▶", "▓▒░"]
    }
}
