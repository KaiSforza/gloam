use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;

pub struct BarkTea;

impl CardSpec for BarkTea {
    fn id(&self) -> CardId {
        CardId::BarkTea
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Bark Tea", 1, CardKind::Skill, CardTarget::None, vec![])
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.grow_mush(2).block(if up > 0 { 6 } else { 4 });
    }
    fn art(&self) -> [&'static str; 5] {
        ["   ˙  ·", " ╭─╯ ╭─╮", " │   ╰┬╯", " ╰╮▒▒▒│╭╯", "  ╰────╯"]
    }
}
