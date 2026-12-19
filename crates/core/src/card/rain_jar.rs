use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct RainJar;

impl CardSpec for RainJar {
    fn id(&self) -> CardId {
        CardId::RainJar
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Rain Jar",
            1,
            CardKind::Skill,
            CardTarget::None,
            vec![Effect::GrowMush(3), Effect::Draw(1)],
        )
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.effects = vec![Effect::GrowMush(3), Effect::Draw(2)];
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "  ╭──────╮",
            "  │╵ ╵ ╵ │",
            "  │  ╭─╮ │",
            "  │≈≈╰┬╯≈│",
            "  ╰───┴──╯",
        ]
    }
}
