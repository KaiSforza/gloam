use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct LastSpore;

impl CardSpec for LastSpore {
    fn id(&self) -> CardId {
        CardId::LastSpore
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Rare
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Last Spore",
            1,
            CardKind::Skill,
            CardTarget::None,
            vec![
                Effect::PlantMush,
                Effect::HealMushFully,
                Effect::MushBlock(8),
            ],
        )
        .retain()
        .exhaust()
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.effects = vec![
            Effect::PlantMush,
            Effect::HealMushFully,
            Effect::MushBlock(12),
        ];
    }
    fn art(&self) -> [&'static str; 5] {
        ["     ✦", "     ◦", "    ╭─╮", "   ╰─┬─╯", "   ▒▒┴▒▒"]
    }
}
