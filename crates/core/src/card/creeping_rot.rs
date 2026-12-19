use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;
use crate::status::Status;

pub struct CreepingRot;

impl CardSpec for CreepingRot {
    fn id(&self) -> CardId {
        CardId::CreepingRot
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Creeping Rot",
            1,
            CardKind::Skill,
            CardTarget::Enemy,
            vec![
                Effect::Apply {
                    status: Status::Poison,
                    amount: 4,
                },
                Effect::Apply {
                    status: Status::Weak,
                    amount: 1,
                },
            ],
        )
    }

    fn upgrade(&self, d: &mut CardDef) {
        d.plus_apply(Status::Poison, 2);
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "    ╭──╮    ",
            "  ╭─╯  ╰╮   ",
            " ╭╯ ◦ ◦ ╰─╮ ",
            " │ ▒ ╭──╮ ╰╴",
            " ╰───╯  ╰╌· ",
        ]
    }
}
