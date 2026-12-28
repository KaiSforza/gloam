use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;
use crate::status::Status;

pub struct EchoChamber;

impl CardSpec for EchoChamber {
    fn id(&self) -> CardId {
        CardId::EchoChamber
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Rare
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn def(&self) -> CardDef {
        CardDef::new("Echo Chamber", 3, CardKind::Power, CardTarget::None, vec![])
    }
    fn script(&self, _up: u32, s: &mut Script) {
        s.apply_self(Status::EchoChamber, 1);
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.cost = 2;
    }
    fn art(&self) -> [&'static str; 5] {
        ["  ╭╮╭╮", " ╭╯╰╯╰╮", "│ ╭██╮ │", " ╰╮╭╯╭╯", "  ╰╯╰╯"]
    }
}
