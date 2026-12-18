use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct ShuffleStep;

impl CardSpec for ShuffleStep {
    fn id(&self) -> CardId {
        CardId::ShuffleStep
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Shuffle Step",
            0,
            CardKind::Skill,
            CardTarget::None,
            vec![Effect::Draw(2), Effect::Discard(1)],
        )
    }

    fn upgrade(&self, d: &mut CardDef) {
        d.plus_draw(1);
    }
    fn art(&self) -> [&'static str; 5] {
        ["┌──┐", "│  │ ┌──┐", "└┬─┘ │  │", " └──▶└──┘", ""]
    }
}
