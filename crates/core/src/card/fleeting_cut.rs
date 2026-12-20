use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;

pub struct FleetingCut;

impl CardSpec for FleetingCut {
    fn id(&self) -> CardId {
        CardId::FleetingCut
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Fleeting Cut",
            0,
            CardKind::Attack,
            CardTarget::Enemy,
            vec![],
        )
        .ethereal()
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.damage(if up > 0 { 10 } else { 7 }, 1);
    }
    fn art(&self) -> [&'static str; 5] {
        ["     ╱╱", "    ╱╱ ░", "  ━╋╱ ░░", "   ╵ ░░░", "    ░░░░"]
    }
}
