use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;
use crate::status::Status;

pub struct FanTheFlame;

impl CardSpec for FanTheFlame {
    fn id(&self) -> CardId {
        CardId::FanTheFlame
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Rare
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Fan Flame", 2, CardKind::Power, CardTarget::None, vec![])
    }
    fn script(&self, _up: u32, s: &mut Script) {
        s.apply_self(Status::Strength, 2);
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.cost = 1;
    }
    fn art(&self) -> [&'static str; 5] {
        ["  ╱╲╱╲", "╭─╱▓▓╲─╮", "│ ▓██▓ │", "╰─╲▓▓╱─╯", "   ││"]
    }
}
