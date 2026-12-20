use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;

pub struct Stoke;

impl CardSpec for Stoke {
    fn id(&self) -> CardId {
        CardId::Stoke
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Stoke", 0, CardKind::Skill, CardTarget::None, vec![])
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.cut_cost_random(1).draw(if up > 0 { 2 } else { 1 });
    }
    fn art(&self) -> [&'static str; 5] {
        ["   ╱╲", "  ╱▒▒╲", " ╱▒▓▓▒╲", "─┤▓██▓├─", "  ╲▒▒╱"]
    }
}
