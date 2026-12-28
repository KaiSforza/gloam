use super::{Rarity, Relic, RelicId};
use crate::character::Character;

pub struct HagglersLamp;

/// Gray cards in each shop with the lamp (two without it).
pub const GRAY_SLOTS: usize = 4;
/// How much cheaper gray cards are with the lamp, in percent.
pub const GRAY_DISCOUNT_PCT: i32 = 40;

impl Relic for HagglersLamp {
    fn id(&self) -> RelicId {
        RelicId::HagglersLamp
    }
    fn name(&self) -> &'static str {
        "Haggler's Lamp"
    }
    fn description(&self) -> &'static str {
        "Shops have 4 gray cards, and gray cards cost 40% less."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Ancient
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f06b5}' // nf-md-lamp
    }
}
