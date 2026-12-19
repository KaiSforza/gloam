use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct MushroomMilk;

impl CardSpec for MushroomMilk {
    fn id(&self) -> CardId {
        CardId::MushroomMilk
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Mushroom Milk",
            0,
            CardKind::Skill,
            CardTarget::None,
            vec![Effect::HealMush(3), Effect::Draw(1)],
        )
        .exhaust()
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.effects = vec![Effect::HealMush(5), Effect::Draw(1)];
    }
    fn art(&self) -> [&'static str; 5] {
        ["     ╭╮", "    ╭┴┴╮", "    │░░│", "    │╭╮│", "    ╰┴┴╯"]
    }
}
