use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;

pub struct Rekindle;

impl CardSpec for Rekindle {
    fn id(&self) -> CardId {
        CardId::Rekindle
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Rekindle", 1, CardKind::Skill, CardTarget::None, vec![])
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.block(5).cut_cost_random(if up > 0 { 2 } else { 1 });
    }
    fn art(&self) -> [&'static str; 5] {
        ["  ╻ ╻ ╻", "  ┃ ┃ ┃", "╭─┴─┴─┴─╮", "│ ▓ ▓ ▓ │", "╰───────╯"]
    }
}
