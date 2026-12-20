use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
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
            vec![],
        )
        .exhaust()
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.heal_mush(if up > 0 { 5 } else { 3 }).draw(1);
    }
    fn art(&self) -> [&'static str; 5] {
        ["     ╭╮", "    ╭┴┴╮", "    │░░│", "    │╭╮│", "    ╰┴┴╯"]
    }
}
