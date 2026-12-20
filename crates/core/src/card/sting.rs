use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;
use crate::status::Status;

pub struct Sting;

impl CardSpec for Sting {
    fn id(&self) -> CardId {
        CardId::Sting
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Starter
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Sting", 0, CardKind::Attack, CardTarget::Enemy, vec![])
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.damage(if up > 0 { 4 } else { 3 }, 1)
            .apply(Status::Weak, if up > 0 { 2 } else { 1 });
    }
    fn art(&self) -> [&'static str; 5] {
        ["     ▲", "    ╱│╲", "     │", "     │", "     ╵"]
    }
}
