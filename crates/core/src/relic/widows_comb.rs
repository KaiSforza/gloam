use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::combat::Combat;
use crate::event::Combatant;
use crate::status::Status;

pub struct WidowsComb;

impl Relic for WidowsComb {
    fn id(&self) -> RelicId {
        RelicId::WidowsComb
    }
    fn name(&self) -> &'static str {
        "Widow's Comb"
    }
    fn description(&self) -> &'static str {
        "When a poisoned enemy dies, its Poison spreads to all other enemies."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Rare
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f0e8}' // sitemap
    }

    fn on_enemy_death(&self, c: &mut Combat, dead: usize) {
        let poison = c.enemies[dead].statuses.get(Status::Poison);
        if poison <= 0 {
            return;
        }
        let others: Vec<usize> = c
            .living_enemies()
            .into_iter()
            .filter(|&i| i != dead)
            .collect();
        if others.is_empty() {
            return;
        }
        c.relic_triggered(self.id());
        for i in others {
            c.apply_status(Combatant::Enemy(i), Status::Poison, poison);
        }
    }
}
