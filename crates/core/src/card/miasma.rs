use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;
use crate::status::Status;

pub struct Miasma;

impl CardSpec for Miasma {
    fn id(&self) -> CardId {
        CardId::Miasma
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Rare
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Miasma", 1, CardKind::Power, CardTarget::None, vec![])
    }
    fn script(&self, _up: u32, s: &mut Script) {
        s.apply_self(Status::Miasma, 1);
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.cost = 0;
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "    ░▒▓▒░   ",
            " ╭╌▒▓▓▓▒╌╮  ",
            "╭╯ ░▒▓▒░ ╰╮ ",
            "╰╌·  ░  ·╌╯ ",
            "  ˙       ˙ ",
        ]
    }
}
