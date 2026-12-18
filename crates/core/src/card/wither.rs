use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;
use crate::status::Status;

pub struct Wither;

impl CardSpec for Wither {
    fn id(&self) -> CardId {
        CardId::Wither
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Rare
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Wither",
            2,
            CardKind::Attack,
            CardTarget::Enemy,
            vec![Effect::DamageFromStatus {
                status: Status::Poison,
                multiplier: 2,
            }],
        )
        .exhaust()
    }

    fn upgrade(&self, d: &mut CardDef) {
        d.plus_multiplier(1);
    }
    fn art(&self) -> [&'static str; 5] {
        ["    ╷ ╷", "  ╷ │ │ ╷", "  │ │ │ │", "  ╰╮│ │╭╯", "   ╰╧═╧╯"]
    }
}
