use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;
use crate::status::Status;

pub struct HedgeOfGills;

impl CardSpec for HedgeOfGills {
    fn id(&self) -> CardId {
        CardId::HedgeOfGills
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Hedge of Gills",
            1,
            CardKind::Power,
            CardTarget::None,
            vec![],
        )
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.apply_self(Status::HedgeOfGills, if up > 0 { 3 } else { 2 });
    }
    fn art(&self) -> [&'static str; 5] {
        [
            " ▲   ▲   ▲",
            " ╭╮ ╭╮ ╭╮",
            "╱▓▓╲▓▓╲▓▓╲",
            "╰┬┬┴┬┬┴┬┬╯",
            " ││ ││ ││",
        ]
    }
}
