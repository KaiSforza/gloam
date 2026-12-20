use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;
use crate::status::Status;

pub struct NettleCap;

impl NettleCap {
    fn effects(thorns: i32) -> Vec<Effect> {
        vec![
            Effect::ApplySelf {
                status: Status::Thorns,
                amount: thorns,
            },
            Effect::GrowMush(1),
        ]
    }
}

impl CardSpec for NettleCap {
    fn id(&self) -> CardId {
        CardId::NettleCap
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Rare
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Nettle Cap",
            1,
            CardKind::Power,
            CardTarget::None,
            Self::effects(2),
        )
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.effects = Self::effects(3);
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "  ╭▔▔▔▔╮  ",
            " ╱▓▓▓▓▓▓╲ ",
            "╰┬┬┬┬┬┬┬┬╯",
            "    ││    ",
            "   ╱╲╱╲   ",
        ]
    }
}
