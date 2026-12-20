use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;
use crate::status::Status;

pub struct RingOfRot;

impl CardSpec for RingOfRot {
    fn id(&self) -> CardId {
        CardId::RingOfRot
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Rare
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Ring of Rot", 2, CardKind::Power, CardTarget::None, vec![])
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.apply_self(Status::RingOfRot, if up > 0 { 3 } else { 2 });
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "     ◦",
            "  ╭─╮ ╭─╮",
            " ╭╯▒╰─╯▒╰╮",
            " ╰╮▒◦─◦▒╭╯",
            "  ╰─────╯",
        ]
    }
}
