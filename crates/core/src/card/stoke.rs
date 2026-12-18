use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct Stoke;

impl CardSpec for Stoke {
    fn id(&self) -> CardId {
        CardId::Stoke
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Stoke",
            0,
            CardKind::Skill,
            CardTarget::None,
            vec![Effect::CutCostRandom { amount: 1 }, Effect::Draw(1)],
        )
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.plus_draw(1);
    }
    fn art(&self) -> [&'static str; 5] {
        ["   ╱╲", "  ╱▒▒╲", " ╱▒▓▓▒╲", "─┤▓██▓├─", "  ╲▒▒╱"]
    }
}
