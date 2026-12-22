use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;
use crate::status::Status;

pub struct DeepRoots;

impl CardSpec for DeepRoots {
    fn id(&self) -> CardId {
        CardId::DeepRoots
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Rare
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Deep Roots", 2, CardKind::Power, CardTarget::None, vec![])
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.apply_self(Status::DeepRoots, if up > 0 { 2 } else { 1 });
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "   ╭───╮",
            "   │ ◉ │",
            "  ╱╰─┬─╯╲",
            " ╱ ╱ │ ╲ ╲",
            " ╵ ╵ ╵ ╵ ╵",
        ]
    }
}
