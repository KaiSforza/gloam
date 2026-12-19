use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::combat::{Combat, CostUntil};

pub struct FurnaceDoor;

impl Relic for FurnaceDoor {
    fn id(&self) -> RelicId {
        RelicId::FurnaceDoor
    }
    fn name(&self) -> &'static str {
        "Furnace Door"
    }
    fn description(&self) -> &'static str {
        "Start of combat: every card in your deck costs 1 less. Draw 1 fewer card each turn."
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
    fn bonus_draw(&self, _: &mut Combat) -> i32 {
        -1
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn icon(&self) -> char {
        '\u{f090}' // sign-in
    }

    fn on_combat_start(&self, c: &mut Combat) {
        let uids: Vec<u32> = c.draw.iter().map(|x| x.uid).collect();
        for uid in uids {
            c.cut_cost(uid, 1, CostUntil::EndOfCombat);
        }
        c.relic_triggered(self.id());
    }
}
