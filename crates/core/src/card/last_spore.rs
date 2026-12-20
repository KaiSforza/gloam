use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;

pub struct LastSpore;

impl CardSpec for LastSpore {
    fn id(&self) -> CardId {
        CardId::LastSpore
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Rare
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Last Spore", 1, CardKind::Skill, CardTarget::None, vec![])
            .retain()
            .exhaust()
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.grow_mush(5)
            .heal_mush_fully()
            .block(if up > 0 { 12 } else { 8 });
    }
    fn art(&self) -> [&'static str; 5] {
        ["     ✦", "     ◦", "    ╭─╮", "   ╰─┬─╯", "   ▒▒┴▒▒"]
    }
}
