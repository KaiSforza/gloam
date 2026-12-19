use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;
use crate::status::Status;

pub struct FesteringCut;

impl CardSpec for FesteringCut {
    fn id(&self) -> CardId {
        CardId::FesteringCut
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Septic Cut",
            1,
            CardKind::Attack,
            CardTarget::Enemy,
            vec![
                Effect::Damage { amount: 4, hits: 1 },
                Effect::Apply {
                    status: Status::Poison,
                    amount: 3,
                },
            ],
        )
    }

    fn upgrade(&self, d: &mut CardDef) {
        d.plus_damage(1);
        d.plus_apply(Status::Poison, 1);
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "        ╱╱  ",
            "    ◦  ╱╱   ",
            "   ◦  ╱╱  ◦ ",
            "    ━╋━  ◦  ",
            "     ╵  ◦   ",
        ]
    }
}
