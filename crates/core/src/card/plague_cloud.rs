use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;
use crate::status::Status;

pub struct PlagueCloud;

impl CardSpec for PlagueCloud {
    fn id(&self) -> CardId {
        CardId::PlagueCloud
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Plague Cloud",
            1,
            CardKind::Skill,
            CardTarget::AllEnemies,
            vec![Effect::Apply {
                status: Status::Poison,
                amount: 3,
            }],
        )
    }

    fn upgrade(&self, d: &mut CardDef) {
        d.plus_apply(Status::Poison, 1);
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "  ╭──╮ ╭─╮",
            " ╭╯◦ ╰─╯ ╰╮",
            " │ ◦  ◦  ◦│",
            " ╰╮ ◦  ◦ ╭╯",
            "  ╰──────╯",
        ]
    }
}
