use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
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
        CardDef::new("Wither", 2, CardKind::Attack, CardTarget::Enemy, vec![]).exhaust()
    }
    fn script(&self, _up: u32, s: &mut Script) {
        s.damage_from_status(Status::Poison, 2, 0);
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.cost = 1;
    }
    fn art(&self) -> [&'static str; 5] {
        ["    ╷ ╷", "  ╷ │ │ ╷", "  │ │ │ │", "  ╰╮│ │╭╯", "   ╰╧═╧╯"]
    }
}
