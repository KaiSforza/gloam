use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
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
            vec![],
        )
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.apply(Status::Poison, if up > 0 { 6 } else { 4 })
            .apply(Status::Weak, 1);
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
