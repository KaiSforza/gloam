use super::*;
use crate::card::CardId;
use crate::seed::{Seed, Stream};

/// A price is its usual one give or take the swing, in steps of 5.
fn within(price: i32, usual: i32) -> bool {
    let (lo, hi) = (
        usual * (100 - PRICE_SWING) / 100,
        usual * (100 + PRICE_SWING) / 100,
    );
    (lo - 2..=hi + 2).contains(&price) && price % 5 == 0
}

fn rng(n: u64) -> Rng {
    Seed::from_bits(n).stream(Stream::Shop)
}

#[test]
fn stock_is_distinct_and_unowned() {
    let owned = [RelicId::PaleWick, RelicId::Heartwood];
    for n in 0..60 {
        let s = Shop::roll(crate::character::Character::Haunter, &owned, 0, &mut rng(n));
        assert_eq!(s.cards.len(), CARD_SLOTS);
        for (i, c) in s.cards.iter().enumerate() {
            assert!(CardId::REWARD_POOL.contains(&c.item.id));
            assert!(s.cards[i + 1..].iter().all(|o| o.item.id != c.item.id));
            assert!(
                within(c.was.unwrap_or(c.price), card_price(c.item)),
                "{c:?}"
            );
        }
        assert_eq!(s.relics.len(), RELIC_SLOTS);
        for (i, r) in s.relics.iter().enumerate() {
            assert!(!owned.contains(&r.item));
            assert!(RelicId::OFFERABLE.contains(&r.item));
            assert!(s.relics[i + 1..].iter().all(|o| o.item != r.item));
            assert!(within(r.price, relic_price(r.item)), "{r:?}");
            assert_eq!(r.was, None, "only cards are marked down");
        }
    }
}

#[test]
fn deterministic() {
    assert_eq!(
        Shop::roll(crate::character::Character::Haunter, &[], 0, &mut rng(3)),
        Shop::roll(crate::character::Character::Haunter, &[], 0, &mut rng(3))
    );
}

#[test]
fn removal_gets_pricier() {
    assert_eq!(removal_price(0), 75);
    assert_eq!(removal_price(1), 100);
    assert_eq!(
        Shop::roll(crate::character::Character::Haunter, &[], 2, &mut rng(1)).removal_price,
        125
    );
}

#[test]
fn fewer_relics_when_few_are_left() {
    let mut owned: Vec<RelicId> = RelicId::ALL.to_vec();
    owned.retain(|r| *r != RelicId::Heartwood);
    let s = Shop::roll(crate::character::Character::Haunter, &owned, 0, &mut rng(1));
    assert_eq!(s.relics.len(), 1);
    assert_eq!(s.relics[0].item, RelicId::Heartwood);
}

#[test]
fn rarer_cards_cost_more() {
    let price = |r| {
        card_price(CardRef::new(
            CardId::of_rarity(r, crate::character::Character::Haunter)[0],
        ))
    };
    assert!(price(CardRarity::Common) < price(CardRarity::Uncommon));
    assert!(price(CardRarity::Uncommon) < price(CardRarity::Rare));
    assert_eq!(price(CardRarity::Common), 50);
}

#[test]
fn every_offered_card_has_a_real_price() {
    for c in CardId::REWARD_POOL {
        assert!(card_price(CardRef::new(c)) < 999, "{c:?}");
    }
}

#[test]
fn some_shop_cards_are_upgraded_and_cost_the_same() {
    let mut ups = 0;
    for n in 0..100 {
        for c in Shop::roll(crate::character::Character::Haunter, &[], 0, &mut rng(n)).cards {
            assert!(
                within(c.was.unwrap_or(c.price), card_price(c.item)),
                "{c:?}"
            );
            ups += c.item.upgraded as u32;
        }
    }
    assert!((80..=170).contains(&ups), "{ups} of 500");
}

#[test]
fn rarer_relics_cost_more() {
    assert!(relic_price(RelicId::MarrowBead) < relic_price(RelicId::AdderFang));
}

#[test]
fn a_shop_never_sells_a_relic_for_more_than_it_gives_back() {
    // Gilded Tooth hands back 80 gold; nothing sells for that little.
    assert!(!sellable(RelicId::GildedTooth));
    assert!(sellable(RelicId::PaleWick));
    for id in RelicId::OFFERABLE {
        let back = id.def().gold_return();
        assert!(
            back == 0 || back >= relic_price(id) || !sellable(id),
            "{id:?}"
        );
    }
    for who in [
        crate::character::Character::Haunter,
        crate::character::Character::Keeper,
    ] {
        let mut seen = std::collections::HashSet::new();
        for n in 0..400 {
            for r in Shop::roll(who, &[], 0, &mut rng(n)).relics {
                assert!(sellable(r.item), "{:?}", r.item);
                seen.insert(r.item);
            }
        }
        assert!(
            seen.len() > 10,
            "the shop still stocks a variety: {}",
            seen.len()
        );
    }
}

#[test]
fn prices_vary_from_shop_to_shop() {
    let mut card_prices = std::collections::HashSet::new();
    let mut relic_prices = std::collections::HashSet::new();
    for n in 0..200 {
        let s = Shop::roll(crate::character::Character::Haunter, &[], 0, &mut rng(n));
        card_prices.extend(s.cards.iter().map(|c| c.was.unwrap_or(c.price)));
        relic_prices.extend(s.relics.iter().map(|r| r.price));
    }
    assert!(card_prices.len() > 8, "{card_prices:?}");
    assert!(relic_prices.len() > 8, "{relic_prices:?}");
}

#[test]
fn exactly_one_card_is_marked_down_by_half() {
    let mut which = std::collections::HashSet::new();
    for n in 0..200 {
        let s = Shop::roll(crate::character::Character::Keeper, &[], 0, &mut rng(n));
        let sale: Vec<usize> = (0..s.cards.len())
            .filter(|&i| s.cards[i].was.is_some())
            .collect();
        assert_eq!(sale.len(), 1, "{n}");
        let c = &s.cards[sale[0]];
        let was = c.was.unwrap();
        assert!(
            c.price < was && (c.price * 2 - was).abs() <= 5,
            "{was} -> {}",
            c.price
        );
        assert_eq!(c.price % 5, 0);
        which.insert(sale[0]);
    }
    assert_eq!(which.len(), CARD_SLOTS, "any of the five can be it");
}
