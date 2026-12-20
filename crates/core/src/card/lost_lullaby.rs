use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect, Script};
use crate::character::Character;

pub struct LostLullaby;

impl CardSpec for LostLullaby {
    fn id(&self) -> CardId {
        CardId::LostLullaby
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Lost Lullaby", 1, CardKind::Skill, CardTarget::None, vec![])
            .on_discard(vec![Effect::Energy(1)])
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.block(if up > 0 { 9 } else { 6 });
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "    ╭───╮   ",
            "   ╱ ♪   ╲  ",
            "  │    ♪  │ ",
            "   ╲ ░   ╱  ",
            "    ╰───╯   ",
        ]
    }
}
