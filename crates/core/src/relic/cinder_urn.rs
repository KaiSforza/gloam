use super::{Rarity, Relic, RelicId};
use crate::card::Card;
use crate::character::Character;
use crate::combat::Combat;
use crate::event::Combatant;

const DAMAGE: i32 = 3;

pub struct CinderUrn;

impl Relic for CinderUrn {
    fn id(&self) -> RelicId {
        RelicId::CinderUrn
    }
    fn name(&self) -> &'static str {
        "Cinder Urn"
    }
    fn description(&self) -> &'static str {
        "When you exhaust a card, deal 3 damage to a random enemy."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn icon(&self) -> char {
        '\u{f065a}' // nf-md-pot_steam
    }

    fn on_exhaust(&self, c: &mut Combat, _card: &Card) {
        if let Some(enemy) = c.random_living_enemy() {
            c.relic_triggered(self.id());
            c.hit(Combatant::Enemy(enemy), DAMAGE, false);
        }
    }
}
