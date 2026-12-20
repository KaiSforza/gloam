use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;
use crate::status::Status;

pub struct Nightcap;

impl CardSpec for Nightcap {
    fn id(&self) -> CardId {
        CardId::Nightcap
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Nightcap", 1, CardKind::Skill, CardTarget::Enemy, vec![])
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.apply(Status::Spore, if up > 0 { 4 } else { 3 })
            .block(if up > 0 { 6 } else { 5 });
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "    ☾    ·",
            "  ╭─────╮",
            " ╱▓ · ░  ╲",
            " ╰───┬───╯",
            "   · │ ◦",
        ]
    }
}
