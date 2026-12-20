use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;
use crate::status::Status;

pub struct NettleCap;

impl CardSpec for NettleCap {
    fn id(&self) -> CardId {
        CardId::NettleCap
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Rare
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Nettle Cap", 1, CardKind::Power, CardTarget::None, vec![])
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.apply_self(Status::Thorns, if up > 0 { 3 } else { 2 })
            .grow_mush(1);
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "  ╭▔▔▔▔╮  ",
            " ╱▓▓▓▓▓▓╲ ",
            "╰┬┬┬┬┬┬┬┬╯",
            "    ││    ",
            "   ╱╲╱╲   ",
        ]
    }
}
