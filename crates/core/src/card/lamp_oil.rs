use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;

pub struct LampOil;

impl CardSpec for LampOil {
    fn id(&self) -> CardId {
        CardId::LampOil
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Lamp Oil", 1, CardKind::Skill, CardTarget::None, vec![]).exhaust()
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.block(5).energy_next(if up > 0 { 4 } else { 3 });
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "    ▄▄      ",
            "   ╭██╮     ",
            "   │▒▒│  ◦  ",
            "   │▒▒│     ",
            "   ╰──╯     ",
        ]
    }
}
