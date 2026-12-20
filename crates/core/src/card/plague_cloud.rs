use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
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
            vec![],
        )
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.apply(Status::Poison, if up > 0 { 4 } else { 3 });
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
