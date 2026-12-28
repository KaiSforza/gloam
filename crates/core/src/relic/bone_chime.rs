use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::combat::Combat;

pub struct BoneChime;

impl Relic for BoneChime {
    fn id(&self) -> RelicId {
        RelicId::BoneChime
    }
    fn name(&self) -> &'static str {
        "Bone Chime"
    }
    fn description(&self) -> &'static str {
        "Each fight starts with a random gray card in your hand, for that fight. Draw 1 \
         fewer card each turn."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Ancient
    }
    /// The part of the description that is the price, shown in red.
    fn drawback_text(&self) -> Option<&'static str> {
        Some("Draw 1 fewer card each turn.")
    }
    fn drawback(&self) -> Option<super::Drawback> {
        Some(super::Drawback::Ongoing)
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f0a2}' // bell-o
    }

    fn bonus_draw(&self, _: &mut Combat) -> i32 {
        -1
    }
    fn on_combat_start(&self, c: &mut Combat) {
        if c.add_random_gray_card_to_hand() {
            c.relic_triggered(self.id());
        }
    }
}
