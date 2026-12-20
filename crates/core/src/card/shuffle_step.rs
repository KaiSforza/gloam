use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;

pub struct ShuffleStep;

impl CardSpec for ShuffleStep {
    fn id(&self) -> CardId {
        CardId::ShuffleStep
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Shuffle Step", 0, CardKind::Skill, CardTarget::None, vec![])
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.draw(if up > 0 { 3 } else { 2 }).discard(1);
    }
    fn art(&self) -> [&'static str; 5] {
        ["┌──┐", "│  │ ┌──┐", "└┬─┘ │  │", " └──▶└──┘", ""]
    }
}
