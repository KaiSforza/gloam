use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct LanternSwing;

impl CardSpec for LanternSwing {
    fn id(&self) -> CardId {
        CardId::LanternSwing
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Lamp Swing",
            3,
            CardKind::Attack,
            CardTarget::Enemy,
            vec![
                Effect::Damage {
                    amount: 18,
                    hits: 1,
                },
                Effect::Block(8),
            ],
        )
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.plus_damage(5);
        d.plus_block(2);
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "    ╲       ",
            "     ╰╮     ",
            "    ╭─┴─╮   ",
            " ·  │ ✦ │   ",
            "  ╌ ╰───╯   ",
        ]
    }
}
