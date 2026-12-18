use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;
use crate::status::Status;

pub struct HauntingGaze;

impl CardSpec for HauntingGaze {
    fn id(&self) -> CardId {
        CardId::HauntingGaze
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Dread Gaze",
            1,
            CardKind::Skill,
            CardTarget::AllEnemies,
            vec![
                Effect::Apply {
                    status: Status::Weak,
                    amount: 1,
                },
                Effect::Apply {
                    status: Status::Vulnerable,
                    amount: 1,
                },
            ],
        )
    }

    fn upgrade(&self, d: &mut CardDef) {
        d.plus_apply(Status::Weak, 1);
        d.plus_apply(Status::Vulnerable, 1);
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "  ╭──────╮",
            " ╱  ╭──╮  ╲",
            "│   │◉◉│   │",
            " ╲  ╰──╯  ╱",
            "  ╰──────╯",
        ]
    }
}
