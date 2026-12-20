use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;
use crate::status::Status;

pub struct CrookedStem;

impl CardSpec for CrookedStem {
    fn id(&self) -> CardId {
        CardId::CrookedStem
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Crooked Stem",
            1,
            CardKind::Attack,
            CardTarget::Enemy,
            vec![],
        )
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.damage(if up > 0 { 6 } else { 5 }, 1)
            .apply(Status::Weak, if up > 0 { 2 } else { 1 });
    }
    fn art(&self) -> [&'static str; 5] {
        ["    ╭╮", "    ╰╮╲", "  ╭──╯│", " ╭╯ ╭─╯", " ╰╴ ╰╴"]
    }
}
