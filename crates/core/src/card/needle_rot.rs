use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;
use crate::status::Status;

pub struct NeedleRot;

impl CardSpec for NeedleRot {
    fn id(&self) -> CardId {
        CardId::NeedleRot
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Needle Rot", 1, CardKind::Attack, CardTarget::Enemy, vec![])
    }
    fn script(&self, up: u32, s: &mut Script) {
        let n = if up > 0 { 5 } else { 4 };
        s.damage(n, 2).apply(Status::Spore, n);
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "  ╷  ╷  ╷",
            "  │  │  │",
            "  ╽  ╽  ╽",
            " ▒░▒░▒░▒░",
            "  ░ ▒ ░ ·",
        ]
    }
}
