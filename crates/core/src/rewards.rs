//! End-of-combat rewards.
//!
//! Every won fight offers gold and a choice of [`CARD_CHOICES`] cards (or
//! skip). Elites also drop a relic. Each reward is claimed independently and
//! the player may leave the rest behind.

use crate::card::{CardId, CardRarity, CardRef};
use crate::character::Character;
use crate::relic::{RelicId, roll_boss_relics, roll_elite_relic};
use crate::seed::Rng;

pub const CARD_CHOICES: usize = 3;
/// Chance, in percent, that each offered card (reward or shop) is already
/// upgraded. Rolled per card.
pub const UPGRADED_PERCENT: u32 = 25;

/// Give each card its own chance of being offered upgraded.
pub fn maybe_upgraded(cards: Vec<CardId>, rng: &mut Rng) -> Vec<CardRef> {
    cards
        .into_iter()
        .map(|id| {
            if rng.below(100) < UPGRADED_PERCENT {
                CardRef::upgraded(id)
            } else {
                CardRef::new(id)
            }
        })
        .collect()
}

/// Relative chance of a card rarity. Elites are kinder about rares.
pub fn card_weight(rarity: CardRarity, kind: RoomKind) -> u32 {
    match (kind, rarity) {
        (RoomKind::Normal, CardRarity::Common) => 55,
        (RoomKind::Normal, CardRarity::Uncommon) => 40,
        (RoomKind::Normal, CardRarity::Rare) => 5,
        (RoomKind::Elite, CardRarity::Common) => 40,
        (RoomKind::Elite, CardRarity::Uncommon) => 50,
        (RoomKind::Elite, CardRarity::Rare) => 10,
        // Bosses offer only rares.
        (RoomKind::Boss, CardRarity::Rare) => 100,
        _ => 0,
    }
}

/// `count` distinct cards, all of one rarity (fewer if there aren't enough).
pub fn roll_cards_of(
    rarity: CardRarity,
    character: Character,
    count: usize,
    rng: &mut Rng,
) -> Vec<CardId> {
    let mut pool = CardId::of_rarity(rarity, character);
    rng.shuffle(&mut pool);
    pool.truncate(count);
    pool
}

/// `count` distinct cards. Each slot picks a rarity by weight (among the
/// rarities that still have cards left), then a card of that rarity.
pub fn roll_cards(
    kind: RoomKind,
    character: Character,
    count: usize,
    rng: &mut Rng,
) -> Vec<CardId> {
    let mut chosen: Vec<CardId> = Vec::new();
    for _ in 0..count {
        let options: Vec<(CardRarity, Vec<CardId>)> = CardRarity::OFFERED
            .iter()
            .map(|&r| {
                let left: Vec<CardId> = CardId::of_rarity(r, character)
                    .into_iter()
                    .filter(|c| !chosen.contains(c))
                    .collect();
                (r, left)
            })
            .filter(|(r, left)| !left.is_empty() && card_weight(*r, kind) > 0)
            .collect();
        let total: u32 = options.iter().map(|(r, _)| card_weight(*r, kind)).sum();
        if total == 0 {
            break;
        }
        let mut roll = rng.below(total);
        for (rarity, left) in &options {
            let w = card_weight(*rarity, kind);
            if roll < w {
                chosen.push(*rng.pick(left).expect("non-empty"));
                break;
            }
            roll -= w;
        }
    }
    chosen
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoomKind {
    Normal,
    Elite,
    Boss,
}

impl RoomKind {
    /// Inclusive gold range.
    pub fn gold_range(self) -> (i32, i32) {
        match self {
            RoomKind::Normal => (12, 20),
            RoomKind::Elite => (25, 38),
            RoomKind::Boss => (75, 100),
        }
    }
}

/// What is left to claim. A claimed reward becomes `None`.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Rewards {
    pub gold: Option<i32>,
    /// Pick one, or skip.
    pub cards: Option<Vec<CardRef>>,
    pub relic: Option<RelicId>,
    /// Pick one boss relic; the rest are lost.
    pub boss_relics: Option<Vec<RelicId>>,
}

impl Rewards {
    /// Roll rewards. Draw order is fixed (gold, cards, relic) so the same seed
    /// always gives the same rewards.
    pub fn roll(
        kind: RoomKind,
        character: Character,
        owned_relics: &[RelicId],
        rng: &mut Rng,
    ) -> Rewards {
        let (lo, hi) = kind.gold_range();
        let gold = rng.range(lo, hi);

        let pool = roll_cards(kind, character, CARD_CHOICES, rng);
        let pool = maybe_upgraded(pool, rng);

        let relic = match kind {
            RoomKind::Normal | RoomKind::Boss => None,
            RoomKind::Elite => roll_elite_relic(character, owned_relics, rng),
        };
        let boss_relics =
            (kind == RoomKind::Boss).then(|| roll_boss_relics(character, owned_relics, rng));
        let boss_relics = boss_relics.filter(|v| !v.is_empty());

        Rewards {
            gold: Some(gold),
            // A character with nothing to offer yet gets no card choice.
            cards: Some(pool).filter(|p| !p.is_empty()),
            relic,
            boss_relics,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.gold.is_none()
            && self.cards.is_none()
            && self.relic.is_none()
            && self.boss_relics.is_none()
    }
}

#[cfg(test)]
mod tests;
