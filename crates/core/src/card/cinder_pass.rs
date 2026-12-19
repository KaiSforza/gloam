use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct CinderPass;

impl CardSpec for CinderPass {
    fn id(&self) -> CardId {
        CardId::CinderPass
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Cinder Pass",
            0,
            CardKind::Skill,
            CardTarget::None,
            vec![Effect::Block(3), Effect::CutNextCard { amount: 2 }],
        )
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.effects = vec![Effect::Block(5), Effect::CutNextCard { amount: 3 }];
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "   ░   ░    ",
            "  ░▒░  ░    ",
            "   ▒▓▒ ──▶  ",
            "  ░▒░  ░    ",
            "    ░   ░   ",
        ]
    }
}
