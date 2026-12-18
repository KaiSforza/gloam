use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;
use crate::status::Status;

pub struct Grudge;

impl CardSpec for Grudge {
    fn id(&self) -> CardId {
        CardId::Grudge
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Rare
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Grudge",
            1,
            CardKind::Power,
            CardTarget::None,
            vec![Effect::ApplySelf {
                status: Status::Spite,
                amount: 3,
            }],
        )
    }

    fn upgrade(&self, d: &mut CardDef) {
        d.plus_self(Status::Spite, 1);
    }
    fn art(&self) -> [&'static str; 5] {
        ["  ╲╲  ╱╱", "   ╲╲╱╱", "    ╳╳", "   ╱╱╲╲", "  ╱╱  ╲╲"]
    }
}
