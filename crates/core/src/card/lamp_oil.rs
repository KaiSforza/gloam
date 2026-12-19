use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct LampOil;

impl CardSpec for LampOil {
    fn id(&self) -> CardId {
        CardId::LampOil
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Lamp Oil",
            1,
            CardKind::Skill,
            CardTarget::None,
            vec![Effect::Block(5), Effect::EnergyNext(3)],
        )
        .exhaust()
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.effects = vec![Effect::Block(5), Effect::EnergyNext(4)];
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "    ▄▄      ",
            "   ╭██╮     ",
            "   │▒▒│  ◦  ",
            "   │▒▒│     ",
            "   ╰──╯     ",
        ]
    }
}
