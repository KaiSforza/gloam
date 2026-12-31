//! End-of-combat rewards.
//!
//! Every won fight offers gold and a choice of [`CARD_CHOICES`] cards (or
//! skip). Elites also drop a relic. Each reward is claimed independently and
//! the player may leave the rest behind.

use crate::card::{CardId, CardRarity, CardRef};
use crate::character::Character;
use crate::incense::IncenseId;
use crate::relic::{RelicId, roll_elite_relic};
use crate::seed::Rng;

pub const CARD_CHOICES: usize = 3;
/// Chance, in percent, that each offered card (reward or shop) is already
/// upgraded. Rolled per card.
pub const UPGRADED_PERCENT: u32 = 25;

/// How the relics you carry bend the cards on offer (in rewards, shops and events).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CardOdds {
    /// Chance, in percent, that an offered card is already upgraded.
    pub upgraded_percent: u32,
    /// How many times likelier a rare card is, compared with the plain weights.
    pub rare_boost: u32,
}

impl CardOdds {
    pub const PLAIN: CardOdds = CardOdds {
        upgraded_percent: UPGRADED_PERCENT,
        rare_boost: 1,
    };

    pub fn for_relics(relics: &[RelicId]) -> CardOdds {
        let bonus: u32 = relics
            .iter()
            .map(|r| r.def().upgraded_card_chance_bonus())
            .sum();
        let boost = relics
            .iter()
            .map(|r| r.def().rare_card_boost())
            .max()
            .unwrap_or(1)
            .max(1);
        CardOdds {
            upgraded_percent: (UPGRADED_PERCENT + bonus).min(100),
            rare_boost: boost,
        }
    }
}

/// Give each card its own chance of being offered upgraded.
pub fn maybe_upgraded(cards: Vec<CardId>, rng: &mut Rng) -> Vec<CardRef> {
    maybe_upgraded_at(cards, UPGRADED_PERCENT, rng)
}

/// [`maybe_upgraded`], with the chance (in percent) of an upgrade given.
pub fn maybe_upgraded_at(cards: Vec<CardId>, percent: u32, rng: &mut Rng) -> Vec<CardRef> {
    cards
        .into_iter()
        .map(|id| {
            if rng.below(100) < percent {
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
    roll_cards_boosted(kind, character, count, 1, rng)
}

/// [`roll_cards`], with rare cards `rare_boost` times likelier (a boss still offers only
/// rares).
pub fn roll_cards_boosted(
    kind: RoomKind,
    character: Character,
    count: usize,
    rare_boost: u32,
    rng: &mut Rng,
) -> Vec<CardId> {
    let weight = |rarity: CardRarity| {
        let w = card_weight(rarity, kind);
        if rarity == CardRarity::Rare && kind != RoomKind::Boss {
            w * rare_boost
        } else {
            w
        }
    };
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
            .filter(|(r, left)| !left.is_empty() && weight(*r) > 0)
            .collect();
        let total: u32 = options.iter().map(|(r, _)| weight(*r)).sum();
        if total == 0 {
            break;
        }
        let mut roll = rng.below(total);
        for (rarity, left) in &options {
            let w = weight(*rarity);
            if roll < w {
                chosen.push(*rng.pick(left).expect("non-empty"));
                break;
            }
            roll -= w;
        }
    }
    chosen
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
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
            RoomKind::Boss => (90, 110),
        }
    }
}

/// What is left to claim. A claimed reward becomes `None`.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Rewards {
    pub gold: Option<i32>,
    /// Pick one, or skip.
    pub cards: Option<Vec<CardRef>>,
    /// A second card choice that waits behind the first (Wide Loom): it takes the first
    /// one's place as soon as that is taken or skipped.
    #[serde(default)]
    pub extra_cards: Option<Vec<CardRef>>,
    /// A third card choice, behind the second (Wide Loom and Grave-robber's Hook on the same
    /// fight). It moves up as each one before it is dealt with.
    #[serde(default)]
    pub then_cards: Option<Vec<CardRef>>,
    pub relic: Option<RelicId>,
    /// An incense, if the fight dropped one. It needs a free slot to be taken.
    #[serde(default)]
    pub incense: Option<IncenseId>,
}

/// Chance, in percent, that a won fight of this kind drops an incense.
pub fn incense_chance(kind: RoomKind) -> u32 {
    match kind {
        RoomKind::Normal => 35,
        RoomKind::Elite => 50,
        RoomKind::Boss => 50,
    }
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

        let odds = CardOdds::for_relics(owned_relics);
        let pool = roll_cards_boosted(kind, character, CARD_CHOICES, odds.rare_boost, rng);
        let pool = maybe_upgraded_at(pool, odds.upgraded_percent, rng);

        let relic = match kind {
            RoomKind::Normal | RoomKind::Boss => None,
            RoomKind::Elite => roll_elite_relic(character, owned_relics, rng),
        };

        // Last, so what the earlier rolls give is the same as before incense existed.
        let incense =
            (rng.below(100) < incense_chance(kind)).then(|| IncenseId::roll(character, rng));

        Rewards {
            gold: Some(gold),
            // A character with nothing to offer yet gets no card choice.
            cards: Some(pool).filter(|p| !p.is_empty()),
            extra_cards: None,
            then_cards: None,
            relic,
            incense,
        }
    }

    /// The card choice has been dealt with (taken, skipped or swapped for gold): the second
    /// one, if there is one, comes forward.
    pub(crate) fn next_card_choice(&mut self) {
        self.cards = self.extra_cards.take();
        self.extra_cards = self.then_cards.take();
    }

    /// Queue another card choice behind the ones already waiting.
    pub(crate) fn push_card_choice(&mut self, choice: Vec<CardRef>) {
        let slot = if self.cards.is_none() {
            &mut self.cards
        } else if self.extra_cards.is_none() {
            &mut self.extra_cards
        } else {
            &mut self.then_cards
        };
        *slot = Some(choice);
    }

    pub fn is_empty(&self) -> bool {
        self.gold.is_none()
            && self.cards.is_none()
            && self.extra_cards.is_none()
            && self.then_cards.is_none()
            && self.relic.is_none()
            && self.incense.is_none()
    }
}

#[cfg(test)]
mod tests;
