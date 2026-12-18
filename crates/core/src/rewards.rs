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
            RoomKind::Normal => (15, 25),
            RoomKind::Elite => (30, 45),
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
mod tests {
    use super::*;
    use crate::seed::{Seed, Stream};

    fn rng(n: u64) -> Rng {
        Seed::from_bits(n).stream(Stream::Rewards)
    }

    fn rarity_counts(kind: RoomKind, rolls: u64) -> [u32; 3] {
        let mut counts = [0u32; 3];
        let mut rng = rng(11);
        for _ in 0..rolls {
            for c in roll_cards(
                kind,
                crate::character::Character::Haunter,
                CARD_CHOICES,
                &mut rng,
            ) {
                match c.rarity() {
                    CardRarity::Common => counts[0] += 1,
                    CardRarity::Uncommon => counts[1] += 1,
                    CardRarity::Rare => counts[2] += 1,
                    other => panic!("{c:?} is {other:?}"),
                }
            }
        }
        counts
    }

    #[test]
    fn card_rewards_favor_common_and_rarely_show_rares() {
        let [common, uncommon, rare] = rarity_counts(RoomKind::Normal, 3000);
        let total = (common + uncommon + rare) as f64;
        assert_eq!(total as u32, 9000);
        // Weights are 55/40/5, but picking without replacement among a small
        // rare pool shifts things a little; allow slack.
        assert!(common as f64 / total > 0.4, "{common} {uncommon} {rare}");
        assert!(uncommon > rare * 4, "{common} {uncommon} {rare}");
        assert!(rare > 0, "rares do show up");
        assert!((rare as f64 / total) < 0.10, "{common} {uncommon} {rare}");
    }

    #[test]
    fn elites_show_more_rares_than_normal_fights() {
        let normal = rarity_counts(RoomKind::Normal, 3000)[2];
        let elite = rarity_counts(RoomKind::Elite, 3000)[2];
        assert!(elite > normal * 2, "normal {normal}, elite {elite}");
    }

    #[test]
    fn card_choices_are_distinct_from_the_reward_pool() {
        let mut rng = rng(3);
        for _ in 0..500 {
            let cards = roll_cards(
                RoomKind::Elite,
                crate::character::Character::Haunter,
                CARD_CHOICES,
                &mut rng,
            );
            assert_eq!(cards.len(), CARD_CHOICES);
            for (i, c) in cards.iter().enumerate() {
                assert!(CardId::REWARD_POOL.contains(c));
                assert!(!cards[i + 1..].contains(c), "duplicate {c:?}");
            }
        }
    }

    #[test]
    fn asking_for_more_cards_than_exist_gives_what_exists() {
        let all = roll_cards(
            RoomKind::Normal,
            crate::character::Character::Haunter,
            100,
            &mut rng(1),
        );
        let pool = CardId::reward_pool_for(crate::character::Character::Haunter);
        assert_eq!(all.len(), pool.len());
        let mut sorted: Vec<String> = all.iter().map(|c| format!("{c:?}")).collect();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), pool.len());
    }

    #[test]
    fn starters_and_tokens_have_no_weight() {
        for r in [CardRarity::Starter, CardRarity::Special] {
            assert_eq!(card_weight(r, RoomKind::Normal), 0);
            assert_eq!(card_weight(r, RoomKind::Elite), 0);
        }
    }

    #[test]
    fn normal_rewards_are_gold_and_three_distinct_cards() {
        for n in 0..50 {
            let r = Rewards::roll(
                RoomKind::Normal,
                crate::character::Character::Haunter,
                &[],
                &mut rng(n),
            );
            let gold = r.gold.unwrap();
            assert!((15..=25).contains(&gold), "{gold}");
            let cards = r.cards.unwrap();
            assert_eq!(cards.len(), 3);
            for (i, c) in cards.iter().enumerate() {
                assert!(CardId::REWARD_POOL.contains(&c.id));
                assert!(
                    cards[i + 1..].iter().all(|o| o.id != c.id),
                    "duplicate card"
                );
            }
            assert_eq!(r.relic, None);
        }
    }

    #[test]
    fn each_offered_card_has_its_own_chance_of_being_upgraded() {
        let (mut up, mut total, mut mixed) = (0, 0, 0);
        for n in 0..400 {
            let r = Rewards::roll(
                RoomKind::Normal,
                crate::character::Character::Haunter,
                &[],
                &mut rng(n),
            );
            let cards = r.cards.unwrap();
            let ups = cards.iter().filter(|c| c.upgraded).count();
            up += ups;
            total += cards.len();
            if ups > 0 && ups < cards.len() {
                mixed += 1;
            }
        }
        let pct = up * 100 / total;
        assert!((15..=35).contains(&pct), "{pct}% upgraded");
        assert!(mixed > 50, "upgrades are rolled per card, not per offer");
    }

    #[test]
    fn elite_rewards_add_a_relic_and_more_gold() {
        for n in 0..50 {
            let r = Rewards::roll(
                RoomKind::Elite,
                crate::character::Character::Haunter,
                &[RelicId::PaleWick],
                &mut rng(n),
            );
            assert!((30..=45).contains(&r.gold.unwrap()));
            assert_eq!(r.cards.as_ref().unwrap().len(), 3);
            let relic = r.relic.expect("elites drop a relic");
            assert!(RelicId::OFFERABLE.contains(&relic));
        }
    }

    #[test]
    fn elite_drops_nothing_if_every_relic_is_owned() {
        let r = Rewards::roll(
            RoomKind::Elite,
            crate::character::Character::Haunter,
            &RelicId::ALL,
            &mut rng(1),
        );
        assert_eq!(r.relic, None);
        assert!(r.gold.is_some() && r.cards.is_some());
    }

    #[test]
    fn same_seed_same_rewards() {
        let a = Rewards::roll(
            RoomKind::Elite,
            crate::character::Character::Haunter,
            &[],
            &mut rng(7),
        );
        let b = Rewards::roll(
            RoomKind::Elite,
            crate::character::Character::Haunter,
            &[],
            &mut rng(7),
        );
        assert_eq!(a, b);
    }

    #[test]
    fn empty_when_all_claimed() {
        let mut r = Rewards::roll(
            RoomKind::Normal,
            crate::character::Character::Haunter,
            &[],
            &mut rng(2),
        );
        assert!(!r.is_empty());
        r.gold = None;
        r.cards = None;
        assert!(r.is_empty());
    }
}
