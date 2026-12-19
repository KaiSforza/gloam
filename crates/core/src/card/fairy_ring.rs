use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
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
        CardDef::new(
            "Fairy Ring",
            1,
            CardKind::Power,
            CardTarget::None,
            vec![Effect::ApplySelf {
                status: Status::FairyRing,
                amount: 1,
            }],
        )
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
