use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;
use crate::status::Status;

pub struct BurnBright;

impl CardSpec for BurnBright {
    fn id(&self) -> CardId {
        CardId::BurnBright
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Rare
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Burn Bright",
            0,
            CardKind::Skill,
            CardTarget::None,
            vec![Effect::ApplySelf {
                status: Status::Strength,
                amount: 1,
            }],
        )
        .x_cost(true)
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.plus_self(Status::Strength, 1);
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "  ✦  ✧  ✦   ",
            "     ╱╲     ",
            "    ╱▓▓╲    ",
            "   │▓██▓│   ",
            "    ╲▓▓╱    ",
        ]
    }
}
