//! The shop: a few cards and relics for gold, plus card removal.

use crate::card::{CardId, CardRarity};
use crate::relic::{roll_elite_relic, Rarity, RelicId};
use crate::rewards::{roll_cards, RoomKind};
use crate::seed::Rng;

pub const CARD_SLOTS: usize = 5;
pub const RELIC_SLOTS: usize = 2;
const REMOVAL_BASE: i32 = 75;
const REMOVAL_STEP: i32 = 25;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShopItem<T> {
    pub item: T,
    pub price: i32,
    pub sold: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shop {
    pub cards: Vec<ShopItem<CardId>>,
    pub relics: Vec<ShopItem<RelicId>>,
    pub removal_price: i32,
    pub removal_used: bool,
}

pub fn relic_price(relic: RelicId) -> i32 {
    match relic.rarity() {
        Rarity::Common => 150,
        Rarity::Uncommon => 250,
        Rarity::Rare => 300,
        Rarity::Starter | Rarity::Boss => 999,
    }
}

pub fn card_price(card: CardId) -> i32 {
    match card.rarity() {
        CardRarity::Common => 50,
        CardRarity::Uncommon => 75,
        CardRarity::Rare => 150,
        CardRarity::Starter | CardRarity::Special => 999,
    }
}

/// Card removal costs more each time it is bought during a run.
pub fn removal_price(removals_so_far: u32) -> i32 {
    REMOVAL_BASE + REMOVAL_STEP * removals_so_far as i32
}

impl Shop {
    /// Stock a shop. Draw order is fixed (cards, then relics).
    pub fn roll(owned_relics: &[RelicId], removals_so_far: u32, rng: &mut Rng) -> Shop {
        let cards = roll_cards(RoomKind::Normal, CARD_SLOTS, rng)
            .into_iter()
            .map(|item| ShopItem {
                item,
                price: card_price(item),
                sold: false,
            })
            .collect();

        let mut taken: Vec<RelicId> = owned_relics.to_vec();
        let mut relics = Vec::new();
        for _ in 0..RELIC_SLOTS {
            if let Some(r) = roll_elite_relic(&taken, rng) {
                taken.push(r);
                relics.push(ShopItem {
                    item: r,
                    price: relic_price(r),
                    sold: false,
                });
            }
        }

        Shop {
            cards,
            relics,
            removal_price: removal_price(removals_so_far),
            removal_used: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seed::{Seed, Stream};

    fn rng(n: u64) -> Rng {
        Seed::from_bits(n).stream(Stream::Shop)
    }

    #[test]
    fn stock_is_distinct_and_unowned() {
        let owned = [RelicId::PaleWick, RelicId::Heartwood];
        for n in 0..60 {
            let s = Shop::roll(&owned, 0, &mut rng(n));
            assert_eq!(s.cards.len(), CARD_SLOTS);
            for (i, c) in s.cards.iter().enumerate() {
                assert!(CardId::REWARD_POOL.contains(&c.item));
                assert!(s.cards[i + 1..].iter().all(|o| o.item != c.item));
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
            Shop::roll(&[], 0, &mut rng(3)),
            Shop::roll(&[], 0, &mut rng(3))
        );
    }

    #[test]
    fn removal_gets_pricier() {
        assert_eq!(removal_price(0), 75);
        assert_eq!(removal_price(1), 100);
        assert_eq!(Shop::roll(&[], 2, &mut rng(1)).removal_price, 125);
    }

    #[test]
    fn fewer_relics_when_few_are_left() {
        let mut owned: Vec<RelicId> = RelicId::ALL.to_vec();
        owned.retain(|r| *r != RelicId::Heartwood);
        let s = Shop::roll(&owned, 0, &mut rng(1));
        assert_eq!(s.relics.len(), 1);
        assert_eq!(s.relics[0].item, RelicId::Heartwood);
    }

    #[test]
    fn rarer_cards_cost_more() {
        let price = |r| card_price(CardId::of_rarity(r)[0]);
        assert!(price(CardRarity::Common) < price(CardRarity::Uncommon));
        assert!(price(CardRarity::Uncommon) < price(CardRarity::Rare));
        assert_eq!(price(CardRarity::Common), 50);
    }

    #[test]
    fn every_offered_card_has_a_real_price() {
        for c in CardId::REWARD_POOL {
            assert!(card_price(c) < 999, "{c:?}");
        }
    }

    #[test]
    fn rarer_relics_cost_more() {
        assert!(relic_price(RelicId::MarrowBead) < relic_price(RelicId::AdderFang));
    }
}
