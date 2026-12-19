use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct RootCellar;

impl CardSpec for RootCellar {
    fn id(&self) -> CardId {
        CardId::RootCellar
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Root Cellar",
            2,
            CardKind::Skill,
            CardTarget::None,
            vec![Effect::GrowMush(5)],
        )
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.cost = 1;
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "  ╔══╦═══╗",
            " ╔╝  ║    ╚╗",
            " ║ ╭─╮╭─╮  ║",
            " ║ ╰┬╯╰┬╯  ║",
            " ╚══╧══╧═══╝",
        ]
    }
}
