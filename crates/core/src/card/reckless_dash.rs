use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;

pub struct RecklessDash;

impl CardSpec for RecklessDash {
    fn id(&self) -> CardId {
        CardId::RecklessDash
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Wild Dash", 1, CardKind::Skill, CardTarget::None, vec![]).exhaust()
    }
    fn script(&self, _up: u32, s: &mut Script) {
        s.draw(3).discard_random(2);
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.cost = 0;
    }
    fn art(&self) -> [&'static str; 5] {
        [
            " ▱    · ╭─╮ ",
            "    ▱  ╭╯◉│ ",
            " ───╴ ╭╯▒╭╯ ",
            "   ▱ ╭╯▒╭╯  ",
            "  ·  ╰╌╌╯   ",
        ]
    }
}
