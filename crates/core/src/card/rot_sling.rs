use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;
use crate::status::Status;

pub struct RotSling;

impl CardSpec for RotSling {
    fn id(&self) -> CardId {
        CardId::RotSling
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Rot Sling",
            2,
            CardKind::Attack,
            CardTarget::AllEnemies,
            vec![],
        )
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.damage(if up > 0 { 12 } else { 9 }, 1)
            .apply(Status::Spore, if up > 0 { 3 } else { 2 });
    }
    fn art(&self) -> [&'static str; 5] {
        [
            " ╲   ╱",
            "  ╲ ╱  ╭─╮",
            "   ╳───╰┬╯",
            "   │  ·  ◦",
            "   ╵ · ◦",
        ]
    }
}
