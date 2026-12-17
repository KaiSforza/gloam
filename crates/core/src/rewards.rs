//! End-of-combat rewards.
//!
//! Every won fight offers gold and a choice of [`CARD_CHOICES`] cards (or
//! skip). Elites also drop a relic. Each reward is claimed independently and
//! the player may leave the rest behind.

use crate::card::CardId;
use crate::relic::{roll_elite_relic, RelicId};
use crate::seed::Rng;

pub const CARD_CHOICES: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoomKind {
    Normal,
    Elite,
}

impl RoomKind {
    /// Inclusive gold range.
    pub fn gold_range(self) -> (i32, i32) {
        match self {
            RoomKind::Normal => (15, 25),
            RoomKind::Elite => (30, 45),
        }
    }
}

/// What is left to claim. A claimed reward becomes `None`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rewards {
    pub gold: Option<i32>,
    /// Pick one, or skip.
    pub cards: Option<Vec<CardId>>,
    pub relic: Option<RelicId>,
}

impl Rewards {
    /// Roll rewards. Draw order is fixed (gold, cards, relic) so the same seed
    /// always gives the same rewards.
    pub fn roll(kind: RoomKind, owned_relics: &[RelicId], rng: &mut Rng) -> Rewards {
        let (lo, hi) = kind.gold_range();
        let gold = rng.range(lo, hi);

        let mut pool = CardId::REWARD_POOL.to_vec();
        rng.shuffle(&mut pool);
        pool.truncate(CARD_CHOICES);

        let relic = match kind {
            RoomKind::Normal => None,
            RoomKind::Elite => roll_elite_relic(owned_relics, rng),
        };

        Rewards {
            gold: Some(gold),
            cards: Some(pool),
            relic,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.gold.is_none() && self.cards.is_none() && self.relic.is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seed::{Seed, Stream};

    fn rng(n: u64) -> Rng {
        Seed::from_bits(n).stream(Stream::Rewards)
    }

    #[test]
    fn normal_rewards_are_gold_and_three_distinct_cards() {
        for n in 0..50 {
            let r = Rewards::roll(RoomKind::Normal, &[], &mut rng(n));
            let gold = r.gold.unwrap();
            assert!((15..=25).contains(&gold), "{gold}");
            let cards = r.cards.unwrap();
            assert_eq!(cards.len(), 3);
            for (i, c) in cards.iter().enumerate() {
                assert!(CardId::REWARD_POOL.contains(c));
                assert!(!cards[i + 1..].contains(c), "duplicate card");
            }
            assert_eq!(r.relic, None);
        }
    }

    #[test]
    fn elite_rewards_add_a_relic_and_more_gold() {
        for n in 0..50 {
            let r = Rewards::roll(RoomKind::Elite, &[RelicId::PaleWick], &mut rng(n));
            assert!((30..=45).contains(&r.gold.unwrap()));
            assert_eq!(r.cards.as_ref().unwrap().len(), 3);
            let relic = r.relic.expect("elites drop a relic");
            assert!(RelicId::OFFERABLE.contains(&relic));
        }
    }

    #[test]
    fn elite_drops_nothing_if_every_relic_is_owned() {
        let r = Rewards::roll(RoomKind::Elite, &RelicId::ALL, &mut rng(1));
        assert_eq!(r.relic, None);
        assert!(r.gold.is_some() && r.cards.is_some());
    }

    #[test]
    fn same_seed_same_rewards() {
        let a = Rewards::roll(RoomKind::Elite, &[], &mut rng(7));
        let b = Rewards::roll(RoomKind::Elite, &[], &mut rng(7));
        assert_eq!(a, b);
    }

    #[test]
    fn empty_when_all_claimed() {
        let mut r = Rewards::roll(RoomKind::Normal, &[], &mut rng(2));
        assert!(!r.is_empty());
        r.gold = None;
        r.cards = None;
        assert!(r.is_empty());
    }
}
