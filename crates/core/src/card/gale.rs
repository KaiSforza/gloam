use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct Gale;

impl CardSpec for Gale {
    fn id(&self) -> CardId {
        CardId::Gale
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Gale",
            1,
            CardKind::Attack,
            CardTarget::AllEnemies,
            vec![Effect::Damage { amount: 4, hits: 1 }],
        )
    }

    fn upgrade(&self, d: &mut CardDef) {
        d.plus_damage(2);
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "  ───────╮",
            " ─────────╯",
            "  ───────╮",
            " ─────────╯",
            "  ─────╮",
        ]
    }
}
