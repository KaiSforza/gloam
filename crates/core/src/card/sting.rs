use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;
use crate::status::Status;

pub struct Sting;

impl CardSpec for Sting {
    fn id(&self) -> CardId {
        CardId::Sting
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Starter
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Sting",
            0,
            CardKind::Attack,
            CardTarget::Enemy,
            vec![
                Effect::Damage { amount: 3, hits: 1 },
                Effect::Apply {
                    status: Status::Weak,
                    amount: 1,
                },
            ],
        )
    }

    fn upgrade(&self, d: &mut CardDef) {
        // Weak lasts 2 turns instead of 1, and a little more damage.
        d.plus_damage(1);
        d.plus_apply(Status::Weak, 1);
    }
    fn art(&self) -> [&'static str; 5] {
        ["     ▲", "    ╱│╲", "     │", "     │", "     ╵"]
    }
}
