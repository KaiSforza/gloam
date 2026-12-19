use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct RootStitch;

impl CardSpec for RootStitch {
    fn id(&self) -> CardId {
        CardId::RootStitch
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Root Stitch",
            1,
            CardKind::Skill,
            CardTarget::None,
            vec![Effect::PlantMush, Effect::MushBlock(4)],
        )
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.effects = vec![Effect::PlantMush, Effect::MushBlock(7)];
    }
    fn art(&self) -> [&'static str; 5] {
        ["    ╭──╮", "    ╰┬─╯", "     │", "  ╲  │  ╱", "  ═╪═╧═╪══"]
    }
}
