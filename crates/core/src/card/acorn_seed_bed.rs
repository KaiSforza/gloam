use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct AcornSeedBed;

impl CardSpec for AcornSeedBed {
    fn id(&self) -> CardId {
        CardId::AcornSeedBed
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Special
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Acorn Seed",
            1,
            CardKind::Skill,
            CardTarget::None,
            vec![Effect::GrowMush(2)],
        )
        .exhaust()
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
