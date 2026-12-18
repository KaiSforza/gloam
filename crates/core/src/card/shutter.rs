use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct Shutter;

impl CardSpec for Shutter {
    fn id(&self) -> CardId {
        CardId::Shutter
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Starter
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Shutter",
            1,
            CardKind::Skill,
            CardTarget::None,
            vec![Effect::Block(5)],
        )
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.plus_block(2);
    }
    fn art(&self) -> [&'static str; 5] {
        ["  ╭────╮", "  │╱╱╱╱│", "  │╱╱╱╱│", "  │╱╱╱╱│", "  ╰────╯"]
    }
}
