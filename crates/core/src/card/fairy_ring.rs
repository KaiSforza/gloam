use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;
use crate::status::Status;

pub struct FairyRing;

impl CardSpec for FairyRing {
    fn id(&self) -> CardId {
        CardId::FairyRing
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Fairy Ring", 1, CardKind::Power, CardTarget::None, vec![])
    }
    fn script(&self, _up: bool, s: &mut Script) {
        s.apply_self(Status::FairyRing, 1);
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.cost = 0;
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "    ╭─╮",
            " ╭╮ ╰┬╯ ╭╮",
            " ╰┬╯   ╰┬╯",
            "  ╰╌·◦·╌╯",
            "    ╵ ╵",
        ]
    }
}
