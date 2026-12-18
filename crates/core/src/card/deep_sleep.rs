use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct DeepSleep;

impl CardSpec for DeepSleep {
    fn id(&self) -> CardId {
        CardId::DeepSleep
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Deep Sleep",
            2,
            CardKind::Skill,
            CardTarget::None,
            vec![Effect::Block(12)],
        )
        .on_discard(vec![Effect::Draw(2)])
    }

    fn upgrade(&self, d: &mut CardDef) {
        d.plus_block(3);
    }
    fn art(&self) -> [&'static str; 5] {
        ["  ╭────╮", "  ╰──╮ ╰╮", "     ╰──╯", "   z  Z", "    z   Z"]
    }
}
