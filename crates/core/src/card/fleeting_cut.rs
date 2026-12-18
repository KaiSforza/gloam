use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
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
            vec![Effect::Damage { amount: 7, hits: 1 }],
        )
        .ethereal()
    }

    fn upgrade(&self, d: &mut CardDef) {
        d.plus_damage(3);
    }
    fn art(&self) -> [&'static str; 5] {
        ["     ╱╱", "    ╱╱ ░", "  ━╋╱ ░░", "   ╵ ░░░", "    ░░░░"]
    }
}
