use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;
use crate::status::Status;

pub struct VenomKiss;

impl CardSpec for VenomKiss {
    fn id(&self) -> CardId {
        CardId::VenomKiss
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Venom Kiss",
            1,
            CardKind::Skill,
            CardTarget::Enemy,
            vec![Effect::Apply {
                status: Status::Poison,
                amount: 5,
            }],
        )
    }

    fn upgrade(&self, d: &mut CardDef) {
        d.plus_apply(Status::Poison, 2);
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "    ╭╮ ╭╮   ",
            "   ╭╯╰╮││   ",
            "   │ ◦│╰╯   ",
            "   ╰╮╭╯     ",
            "    ╰╯      ",
        ]
    }
}
