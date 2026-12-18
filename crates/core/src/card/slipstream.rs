use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct Slipstream;

impl CardSpec for Slipstream {
    fn id(&self) -> CardId {
        CardId::Slipstream
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Slipstream",
            1,
            CardKind::Skill,
            CardTarget::None,
            vec![Effect::Block(4), Effect::Draw(1)],
        )
    }

    fn upgrade(&self, d: &mut CardDef) {
        d.plus_block(2);
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "  ──────╮",
            " ─────╮ │",
            "  ─────╯",
            " ───────╮",
            "  ──────╯",
        ]
    }
}
