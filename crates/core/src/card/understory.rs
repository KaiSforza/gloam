use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct Understory;

impl CardSpec for Understory {
    fn id(&self) -> CardId {
        CardId::Understory
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Understory",
            1,
            CardKind::Skill,
            CardTarget::None,
            vec![Effect::BlockFromMush(3)],
        )
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.effects = vec![Effect::BlockFromMush(6)];
    }
    fn art(&self) -> [&'static str; 5] {
        [
            " ╭────────╮",
            "╱░░░░░░░░░░╲",
            "╰────┬─────╯",
            "   ◦ │ ╭─╮",
            "  ╱╲ │ ╰┬╯",
        ]
    }
}
