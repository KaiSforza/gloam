use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;
use crate::status::Status;

pub struct Puffball;

impl CardSpec for Puffball {
    fn id(&self) -> CardId {
        CardId::Puffball
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Puffball",
            1,
            CardKind::Attack,
            CardTarget::AllEnemies,
            vec![],
        )
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.damage(if up > 0 { 4 } else { 3 }, 1)
            .apply(Status::Spore, if up > 0 { 2 } else { 1 });
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "    ╭─╮",
            "   ╱░░░╲",
            "  │░◦░◦░│╌◦",
            "   ╲░░░╱ ·",
            "    ╰─╯  ˙",
        ]
    }
}
