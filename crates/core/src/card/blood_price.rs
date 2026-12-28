use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;

pub struct BloodPrice;

impl CardSpec for BloodPrice {
    fn id(&self) -> CardId {
        CardId::BloodPrice
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Blood Price",
            1,
            CardKind::Attack,
            CardTarget::Enemy,
            vec![],
        )
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.damage(if up > 0 { 20 } else { 15 }, 1).lose_hp(4);
    }
    fn art(&self) -> [&'static str; 5] {
        ["    ╻", "   ╱█╲", "  ╱ ▓ ╲", "   ╲▒╱", "    ╵"]
    }
}
