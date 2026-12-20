use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;
use crate::status::Status;

pub struct BriarHide;

impl CardSpec for BriarHide {
    fn id(&self) -> CardId {
        CardId::BriarHide
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Rare
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Briar Hide",
            1,
            CardKind::Power,
            CardTarget::None,
            vec![Effect::ApplySelf {
                status: Status::Thorns,
                amount: 3,
            }],
        )
    }

    fn upgrade(&self, d: &mut CardDef) {
        d.plus_self(Status::Thorns, 1);
    }
    fn art(&self) -> [&'static str; 5] {
        [
            " ▲  ▲  ▲  ▲",
            "╱╲╱╲╱╲╱╲╱╲╲",
            "│▓▓▓▓▓▓▓▓▓│",
            "╲╱╲╱╲╱╲╱╲╱╱",
            " ▼  ▼  ▼  ▼",
        ]
    }
}
