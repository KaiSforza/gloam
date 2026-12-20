use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect, Script};
use crate::character::Character;

pub struct DeepSleep;

impl CardSpec for DeepSleep {
    fn id(&self) -> CardId {
        CardId::DeepSleep
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Deep Sleep", 2, CardKind::Skill, CardTarget::None, vec![])
            .on_discard(vec![Effect::Draw(2)])
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.block(if up > 0 { 15 } else { 12 });
    }
    fn art(&self) -> [&'static str; 5] {
        ["  ╭────╮", "  ╰──╮ ╰╮", "     ╰──╯", "   z  Z", "    z   Z"]
    }
}
