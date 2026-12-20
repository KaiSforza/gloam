use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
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
            vec![],
        )
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.apply(Status::Weak, if up > 0 { 2 } else { 1 })
            .apply(Status::Vulnerable, if up > 0 { 2 } else { 1 });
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
