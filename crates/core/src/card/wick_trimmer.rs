use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;
use crate::status::Status;

pub struct WickTrimmer;

impl CardSpec for WickTrimmer {
    fn id(&self) -> CardId {
        CardId::WickTrimmer
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Rare
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Wick Trimmer",
            2,
            CardKind::Power,
            CardTarget::None,
            vec![Effect::ApplySelf {
                status: Status::WickTrimmer,
                amount: 1,
            }],
        )
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.cost = 1;
    }
    fn art(&self) -> [&'static str; 5] {
        ["   ╻", "   ┃", "╲ ╱┃", "─╳─┴─", "╱ ╲"]
    }
}
