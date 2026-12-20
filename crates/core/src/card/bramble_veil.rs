use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;
use crate::status::Status;

pub struct BrambleVeil;

impl CardSpec for BrambleVeil {
    fn id(&self) -> CardId {
        CardId::BrambleVeil
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Bramble Veil", 1, CardKind::Skill, CardTarget::None, vec![])
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.block(if up > 0 { 7 } else { 5 })
            .apply_self(Status::Thorns, 2);
    }
    fn art(&self) -> [&'static str; 5] {
        [
            " ╲│╱ ╲│╱ ╲ ",
            "╱─┼──┼──┼─╲",
            "│ ╳  ╳  ╳ │",
            "│╱ ╲╱ ╲╱ ╲│",
            "╰─────────╯",
        ]
    }
}
