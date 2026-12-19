use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct SeedBed;

impl CardSpec for SeedBed {
    fn id(&self) -> CardId {
        CardId::SeedBed
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Starter
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Seed Bed",
            1,
            CardKind::Skill,
            CardTarget::None,
            vec![Effect::GrowMush(2)],
        )
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.effects = vec![Effect::GrowMush(3)];
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "     ╭─╮",
            "    ╰─┬─╯",
            "      │",
            "  ▒▒▒▒┼▒▒▒▒",
            "    ╱─┴─╲",
        ]
    }
}
