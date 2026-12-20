use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;
use crate::status::Status;

pub struct VenomKiss;

impl CardSpec for VenomKiss {
    fn id(&self) -> CardId {
        CardId::VenomKiss
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Venom Kiss", 1, CardKind::Skill, CardTarget::Enemy, vec![])
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.apply(Status::Poison, if up > 0 { 7 } else { 5 });
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "    ╭╮ ╭╮   ",
            "   ╭╯╰╮││   ",
            "   │ ◦│╰╯   ",
            "   ╰╮╭╯     ",
            "    ╰╯      ",
        ]
    }
}
