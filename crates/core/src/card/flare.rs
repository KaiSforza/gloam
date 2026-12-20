use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;

pub struct Flare;

impl CardSpec for Flare {
    fn id(&self) -> CardId {
        CardId::Flare
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Starter
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Flare", 0, CardKind::Attack, CardTarget::Enemy, vec![])
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.damage(if up > 0 { 6 } else { 4 }, 1).energy(1);
    }
    fn art(&self) -> [&'static str; 5] {
        [" ╲ │ ╱", "  ╲│╱", "── ◉ ──", "  ╱│╲", " ╱ │ ╲"]
    }
}
