use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct BankTheCoals;

impl CardSpec for BankTheCoals {
    fn id(&self) -> CardId {
        CardId::BankTheCoals
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Bank Coals",
            1,
            CardKind::Skill,
            CardTarget::None,
            vec![Effect::Block(4), Effect::EnergyNext(2)],
        )
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.effects = vec![Effect::Block(4), Effect::EnergyNext(3)];
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "  ▄▄▄▄▄▄",
            "  █░▒▓▒░█",
            "  █▒▓█▓▒█",
            "  ▀▀▀▀▀▀▀",
            "   ░░░░ ",
        ]
    }
}
