use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct LostLullaby;

impl CardSpec for LostLullaby {
    fn id(&self) -> CardId {
        CardId::LostLullaby
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Lost Lullaby",
            1,
            CardKind::Skill,
            CardTarget::None,
            vec![Effect::Block(6)],
        )
        .on_discard(vec![Effect::Energy(1)])
    }

    fn upgrade(&self, d: &mut CardDef) {
        d.plus_block(3);
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "    ╭───╮   ",
            "   ╱ ♪   ╲  ",
            "  │    ♪  │ ",
            "   ╲ ░   ╱  ",
            "    ╰───╯   ",
        ]
    }
}
