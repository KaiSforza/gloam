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
    fn script(&self, up: u32, s: &mut Script) {
        s.damage_from_status(Status::Poison, if up > 0 { 3 } else { 2 });
    }
    fn art(&self) -> [&'static str; 5] {
        ["    ╷ ╷", "  ╷ │ │ ╷", "  │ │ │ │", "  ╰╮│ │╭╯", "   ╰╧═╧╯"]
    }
}
