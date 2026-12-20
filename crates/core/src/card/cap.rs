use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;

pub struct Cap;

impl CardSpec for Cap {
    fn id(&self) -> CardId {
        CardId::Cap
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Starter
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Cap", 1, CardKind::Skill, CardTarget::None, vec![])
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.block(if up > 0 { 8 } else { 5 });
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "    ╭───╮",
            "  ╭─╯ · ╰─╮",
            " ╱▒▒▒▒▒▒▒▒▒╲",
            " ╰────┬────╯",
            "     ╱┴╲",
        ]
    }
}
