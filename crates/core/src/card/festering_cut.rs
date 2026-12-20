use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;
use crate::status::Status;

pub struct FesteringCut;

impl CardSpec for FesteringCut {
    fn id(&self) -> CardId {
        CardId::FesteringCut
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Septic Cut", 1, CardKind::Attack, CardTarget::Enemy, vec![])
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.damage(if up > 0 { 5 } else { 4 }, 1)
            .apply(Status::Poison, if up > 0 { 4 } else { 3 });
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "        ╱╱  ",
            "    ◦  ╱╱   ",
            "   ◦  ╱╱  ◦ ",
            "    ━╋━  ◦  ",
            "     ╵  ◦   ",
        ]
    }
}
