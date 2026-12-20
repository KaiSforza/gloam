use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;

pub struct EmberRain;

impl CardSpec for EmberRain {
    fn id(&self) -> CardId {
        CardId::EmberRain
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Ember Rain",
            2,
            CardKind::Attack,
            CardTarget::AllEnemies,
            vec![],
        )
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.damage(if up > 0 { 4 } else { 3 }, 3)
            .block(if up > 0 { 5 } else { 4 });
    }
    fn art(&self) -> [&'static str; 5] {
        [
            " ✦   ▒   ✦  ",
            "   ░   ✦    ",
            " ▒   ✦   ░  ",
            "   ╵   ╵    ",
            " ╵   ╵   ╵  ",
        ]
    }
}
