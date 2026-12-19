use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct TheLongNight;

impl CardSpec for TheLongNight {
    fn id(&self) -> CardId {
        CardId::TheLongNight
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Rare
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Long Night",
            4,
            CardKind::Attack,
            CardTarget::Enemy,
            vec![
                Effect::Damage {
                    amount: 42,
                    hits: 1,
                },
                Effect::Block(10),
            ],
        )
        .exhaust()
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.plus_damage(8);
        d.plus_block(3);
    }
    fn art(&self) -> [&'static str; 5] {
        ["  ▄▄▄▄▄", "▄█▀ ░ ▀█▄", "█▌ ░░░ ▐█", "▀█▄ ░ ▄█▀", "  ▀▀▀▀▀"]
    }
}
