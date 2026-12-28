use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;
use crate::status::Status;

pub struct LastStand;

impl CardSpec for LastStand {
    fn id(&self) -> CardId {
        CardId::LastStand
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Rare
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn def(&self) -> CardDef {
        CardDef::new("Last Stand", 2, CardKind::Power, CardTarget::None, vec![])
    }
    fn script(&self, _up: u32, s: &mut Script) {
        s.apply_self(Status::LastStand, 1);
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.cost = 1;
    }
    fn art(&self) -> [&'static str; 5] {
        ["  ╭──╮", " ╱ ╱╲ ╲", "│ ▕██▏ │", " ╲ ╲╱ ╱", "  ╰──╯"]
    }
}
