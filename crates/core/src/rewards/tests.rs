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
        assert!((12..=20).contains(&gold), "{gold}");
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
        assert!((25..=38).contains(&r.gold.unwrap()));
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
