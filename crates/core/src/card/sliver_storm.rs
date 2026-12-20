use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;

pub struct SliverStorm;

impl CardSpec for SliverStorm {
    fn id(&self) -> CardId {
        CardId::SliverStorm
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Sliver Storm", 1, CardKind::Skill, CardTarget::None, vec![]).exhaust()
    }

    fn script(&self, _up: u32, s: &mut Script) {
        s.add_to_hand(CardId::Sliver, 3);
    }

    fn upgrade(&self, d: &mut CardDef) {
        d.exhaust = false;
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "  ╱   ╱   ╱ ",
            " ◢   ◢   ◢  ",
            "    ╱    ╱  ",
            "   ◢    ◢   ",
            "  ·   ·   · ",
        ]
    }
}
