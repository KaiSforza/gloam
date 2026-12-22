use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;
use crate::status::Status;

pub struct SporeShot;

impl CardSpec for SporeShot {
    fn id(&self) -> CardId {
        CardId::SporeShot
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Starter
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Spore Shot", 1, CardKind::Attack, CardTarget::Enemy, vec![])
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.damage(if up > 0 { 5 } else { 4 }, 1)
            .apply(Status::Spore, if up > 0 { 3 } else { 2 })
            .block(if up > 0 { 9 } else { 7 });
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "    ╭─╮",
            "   ╭┴─┴╮",
            "   │◦◦ ├╴··",
            "   │▒░ │  ◦",
            "   ╰───╯",
        ]
    }
}
