use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;
use crate::status::Status;

pub struct StillWater;

impl CardSpec for StillWater {
    fn id(&self) -> CardId {
        CardId::StillWater
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Rare
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn def(&self) -> CardDef {
        CardDef::new("Still Water", 2, CardKind::Power, CardTarget::None, vec![])
    }
    /// The stacks are how many fewer cards you draw each turn.
    fn script(&self, up: u32, s: &mut Script) {
        s.apply_self(Status::StillWater, if up > 0 { 1 } else { 2 });
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "  ╭────╮",
            " ╭╯≈≈≈≈╰╮",
            " │≈≈≈≈≈≈│",
            " │≈≈≈≈≈≈│",
            " ╰──────╯",
        ]
    }
}
