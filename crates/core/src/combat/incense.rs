//! What burning, throwing and discarding incense does in a fight.

use super::{ActionError, Combat, Phase};
use crate::card::{CardId, CardRarity};
use crate::event::{Combatant, Event};
use crate::incense::Reach;

impl Combat {
    /// Burn the incense in `slot`, or throw it at `target`. Only on your turn.
    pub(super) fn use_incense(
        &mut self,
        slot: usize,
        target: Option<usize>,
    ) -> Result<(), ActionError> {
        if self.phase != Phase::PlayerTurn {
            return Err(ActionError::WrongPhase);
        }
        let id = self
            .incense
            .get(slot)
            .copied()
            .flatten()
            .ok_or(ActionError::NoIncense)?;
        let thrown_at = match id.reach() {
            Reach::Enemy => {
                let enemy = target.ok_or(ActionError::NeedsTarget)?;
                if !self.enemies.get(enemy).is_some_and(|e| e.is_alive()) {
                    return Err(ActionError::BadTarget);
                }
                Some(enemy)
            }
            Reach::Ally => {
                if self.mush().is_none() {
                    return Err(ActionError::NoMush);
                }
                None
            }
            _ => None,
        };
        self.incense[slot] = None;
        self.events.push(Event::IncenseUsed {
            id,
            slot,
            target: thrown_at,
        });
        id.def().take_effect(self, thrown_at);
        self.check_end();
        Ok(())
    }

    /// Throw the incense in `slot` away unused. Allowed whenever it is your side's turn,
    /// including while you are choosing cards to discard.
    pub(super) fn discard_incense(&mut self, slot: usize) -> Result<(), ActionError> {
        if !matches!(self.phase, Phase::PlayerTurn | Phase::Discarding { .. }) {
            return Err(ActionError::WrongPhase);
        }
        let id = self
            .incense
            .get(slot)
            .copied()
            .flatten()
            .ok_or(ActionError::NoIncense)?;
        self.incense[slot] = None;
        self.events.push(Event::IncenseDiscarded { id, slot });
        Ok(())
    }

    /// Heal you, never past your max HP.
    pub(crate) fn heal_player(&mut self, amount: i32) {
        let healed = amount.min(self.player.max_hp - self.player.hp).max(0);
        if healed > 0 {
            self.player.hp += healed;
            self.events.push(Event::Healed { amount: healed });
        }
    }

    /// Damage that is not an attack: Strength and Weak don't change it, Block does.
    pub(crate) fn hurt_every_enemy(&mut self, amount: i32) {
        for enemy in self.living_enemies() {
            if self.enemies[enemy].is_alive() {
                self.hit(Combatant::Enemy(enemy), amount, false);
            }
        }
    }

    /// A random card of `rarity` from the character's pool.
    pub(crate) fn random_card_of(&mut self, rarity: CardRarity) -> Option<CardId> {
        let pool = CardId::of_rarity(rarity, self.character?);
        if pool.is_empty() {
            return None;
        }
        let at = self.rng_shuffle.below(pool.len() as u32) as usize;
        Some(pool[at])
    }
}
