use super::*;
use crate::card::CardId;
use crate::seed::{Seed, Stream};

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
            assert_eq!(c.price, card_price(c.item));
        }
        assert_eq!(s.relics.len(), RELIC_SLOTS);
        for (i, r) in s.relics.iter().enumerate() {
            assert!(!owned.contains(&r.item));
            assert!(RelicId::OFFERABLE.contains(&r.item));
            assert!(s.relics[i + 1..].iter().all(|o| o.item != r.item));
            assert_eq!(r.price, relic_price(r.item));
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
fn upgraded_cards_cost_half_again() {
    let id = CardId::of_rarity(CardRarity::Common, crate::character::Character::Haunter)[0];
    assert_eq!(card_price(CardRef::upgraded(id)), 75);
}

#[test]
fn some_shop_cards_are_upgraded_and_priced_for_it() {
    let mut ups = 0;
    for n in 0..100 {
        for c in Shop::roll(crate::character::Character::Haunter, &[], 0, &mut rng(n)).cards {
            assert_eq!(c.price, card_price(c.item));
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
