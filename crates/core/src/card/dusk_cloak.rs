use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;
use crate::status::Status;

pub struct DuskCloak;

impl CardSpec for DuskCloak {
    fn id(&self) -> CardId {
        CardId::DuskCloak
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Rare
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Dusk Cloak",
            1,
            CardKind::Power,
            CardTarget::None,
            vec![Effect::ApplySelf {
                status: Status::Murk,
                amount: 3,
            }],
        )
    }

    fn upgrade(&self, d: &mut CardDef) {
        d.plus_self(Status::Murk, 1);
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "  ╭──────╮",
            " ╱▓▓▓▓▓▓▓▓╲",
            "│▓▓▓▓▓▓▓▓▓▓│",
            "│▓▓▓▓▓▓▓▓▓▓│",
            "╰╲╱╲╱╲╱╲╱╲╱╯",
        ]
    }
}
