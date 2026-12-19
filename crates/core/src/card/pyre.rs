use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct Pyre;

impl CardSpec for Pyre {
    fn id(&self) -> CardId {
        CardId::Pyre
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Pyre",
            3,
            CardKind::Attack,
            CardTarget::Enemy,
            vec![
                Effect::Damage {
                    amount: 22,
                    hits: 1,
                },
                Effect::Block(6),
            ],
        )
        .exhaust()
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.plus_damage(6);
        d.plus_block(2);
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "  ╲▒▓▒╱",
            "  ╱▓██▓╲",
            " ╱▓████▓╲",
            "▕▓██████▓▏",
            "▔▔▔▔▔▔▔▔▔",
        ]
    }
}
