use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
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
        CardDef::new("Swift Shadow", 1, CardKind::Power, CardTarget::None, vec![])
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.apply_self(Status::Dexterity, if up > 0 { 3 } else { 2 });
    }
    fn art(&self) -> [&'static str; 5] {
        ["▓▒░", "▓▓▒▒░░  ◢▶", "▓▓▓▒▒▒░░░▶", "▓▓▒▒░░  ◥▶", "▓▒░"]
    }
}
