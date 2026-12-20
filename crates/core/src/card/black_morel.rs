use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;

pub struct BlackMorel;

impl CardSpec for BlackMorel {
    fn id(&self) -> CardId {
        CardId::BlackMorel
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Rare
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Black Morel",
            2,
            CardKind::Attack,
            CardTarget::Enemy,
            vec![],
        )
        .exhaust()
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.mush_attack(if up > 0 { 14 } else { 8 }, 2, 1)
            .remove_mush();
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "    ╱▓╲",
            "   ╱╳╳╳╲  ✦",
            "  │╳▓╳▓╳╲  ·",
            "   ╲╳╳╳╯  ·",
            "    ╵ ╰╴",
        ]
    }
}
