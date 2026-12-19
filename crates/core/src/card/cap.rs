use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct Cap;

impl CardSpec for Cap {
    fn id(&self) -> CardId {
        CardId::Cap
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Starter
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Cap",
            1,
            CardKind::Skill,
            CardTarget::None,
            vec![Effect::Block(5)],
        )
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.effects = vec![Effect::Block(8)];
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "    ╭───╮",
            "  ╭─╯ · ╰─╮",
            " ╱▒▒▒▒▒▒▒▒▒╲",
            " ╰────┬────╯",
            "     ╱┴╲",
        ]
    }
}
