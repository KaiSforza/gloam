use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct GiantParasol;

impl CardSpec for GiantParasol {
    fn id(&self) -> CardId {
        CardId::GiantParasol
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Rare
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Giant Parasol",
            2,
            CardKind::Skill,
            CardTarget::None,
            vec![Effect::Parasol],
        )
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.cost = 1;
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "  ╭──────╮",
            "╭─╯·  ◦ ·╰─╮",
            "╰─┬──────┬─╯",
            "  │ ╭─╮  │",
            "  ╵ ╰┬╯  ╵",
        ]
    }
}
