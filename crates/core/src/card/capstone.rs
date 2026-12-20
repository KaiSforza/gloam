use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct Capstone;

impl CardSpec for Capstone {
    fn id(&self) -> CardId {
        CardId::Capstone
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Capstone",
            1,
            CardKind::Skill,
            CardTarget::None,
            vec![Effect::BlockFromMush(0)],
        )
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.cost = 0;
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "  ╔══════╗",
            " ╔╝ ╭──╮ ╚╗",
            " ║  ╰┬─╯  ║",
            " ║   │    ║",
            " ╚═══╧════╝",
        ]
    }
}
