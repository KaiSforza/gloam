use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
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
            vec![Effect::Damage { amount: 3, hits: 3 }, Effect::Block(4)],
        )
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.plus_damage(1);
        d.plus_block(1);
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
