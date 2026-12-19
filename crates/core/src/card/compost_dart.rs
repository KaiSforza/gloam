use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct CompostDart;

impl CardSpec for CompostDart {
    fn id(&self) -> CardId {
        CardId::CompostDart
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Compost Dart",
            0,
            CardKind::Attack,
            CardTarget::Enemy,
            vec![
                Effect::Damage { amount: 3, hits: 1 },
                Effect::GrowMushIfSpore(1),
            ],
        )
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.effects = vec![
            Effect::Damage { amount: 3, hits: 1 },
            Effect::GrowMushIfSpore(2),
        ];
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "  ╭─╮ ·",
            " ╱▒░╰╮   ◦",
            " ╰┬──╯━━━╸",
            "  ╵ ▒░  ·",
            "  ░▒░ ░",
        ]
    }
}
