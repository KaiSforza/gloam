use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;

pub struct LanternSwing;

impl CardSpec for LanternSwing {
    fn id(&self) -> CardId {
        CardId::LanternSwing
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Lamp Swing", 3, CardKind::Attack, CardTarget::Enemy, vec![])
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.damage(if up > 0 { 23 } else { 18 }, 1)
            .block(if up > 0 { 10 } else { 8 });
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "    ╲       ",
            "     ╰╮     ",
            "    ╭─┴─╮   ",
            " ·  │ ✦ │   ",
            "  ╌ ╰───╯   ",
        ]
    }
}
