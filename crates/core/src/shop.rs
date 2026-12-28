//! The shop: a few cards and relics for gold, plus card removal.

use crate::card::{CardRarity, CardRef, gray_choice};
use crate::character::Character;
use crate::incense::IncenseId;
use crate::relic::{Rarity, RelicId, roll_relic_where};
use crate::rewards::{CardOdds, RoomKind, maybe_upgraded_at, roll_cards_boosted};
use crate::seed::Rng;

pub const CARD_SLOTS: usize = 5;
pub const RELIC_SLOTS: usize = 2;
pub const INCENSE_SLOTS: usize = 2;
/// Gray cards a shop stocks unless something says otherwise.
pub const GRAY_SLOTS: usize = 2;
/// Cards and relics cost their usual price give or take this many percent.
pub const PRICE_SWING: i32 = 20;
/// The one discounted card costs this many percent less.
pub const DISCOUNT: i32 = 50;
const REMOVAL_BASE: i32 = 75;
const REMOVAL_STEP: i32 = 25;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ShopItem<T> {
    pub item: T,
    pub price: i32,
    /// What it cost before it was marked down, if it was.
    #[serde(default)]
    pub was: Option<i32>,
    pub sold: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Shop {
    pub cards: Vec<ShopItem<CardRef>>,
    pub relics: Vec<ShopItem<RelicId>>,
    /// A couple of incense, each a different one.
    #[serde(default)]
    pub incense: Vec<ShopItem<IncenseId>>,
    /// Gray cards: never marked down, never upgraded.
    #[serde(default)]
    pub gray: Vec<ShopItem<CardRef>>,
    pub removal_price: i32,
    pub removal_used: bool,
}

/// What a relic usually costs; a shop's price is this give or take [`PRICE_SWING`]%.
pub fn relic_price(relic: RelicId) -> i32 {
    match relic.rarity() {
        Rarity::Common => 150,
        Rarity::Uncommon => 250,
        Rarity::Rare => 300,
        Rarity::Starter | Rarity::Ancient => 999,
    }
}

/// A shop never sells a relic that gives back less gold than it costs.
pub fn sellable(relic: RelicId) -> bool {
    let back = relic.def().gold_return();
    back == 0 || back >= relic_price(relic)
}

/// What a card usually costs; a shop's price is this give or take [`PRICE_SWING`]%.
/// An upgraded card costs the same: it is just luck of the draw.
pub fn card_price(card: CardRef) -> i32 {
    match card.id.rarity() {
        CardRarity::Common => 50,
        CardRarity::Uncommon => 75,
        CardRarity::Rare => 150,
        CardRarity::Starter | CardRarity::Special | CardRarity::Status | CardRarity::Curse => 999,
    }
}

/// What a gray card usually costs: one and a half times a normal card of its rarity.
pub fn gray_price(rarity: CardRarity) -> i32 {
    match rarity {
        CardRarity::Common => 75,
        CardRarity::Uncommon => 110,
        _ => 225,
    }
}

/// The nearest multiple of 5 (and at least 5).
fn round5(n: i32) -> i32 {
    ((n + 2) / 5 * 5).max(5)
}

/// A usual price, drawn from [`PRICE_SWING`]% either side, in steps of 5.
fn rolled(usual: i32, rng: &mut Rng) -> i32 {
    round5(usual * rng.range(100 - PRICE_SWING, 100 + PRICE_SWING) / 100)
}

/// Card removal costs more each time it is bought during a run.
pub fn removal_price(removals_so_far: u32) -> i32 {
    REMOVAL_BASE + REMOVAL_STEP * removals_so_far as i32
}

impl Shop {
    /// Stock a shop. Draw order is fixed: the cards, their prices, which one is marked
    /// down, then each relic and its price.
    pub fn roll(
        character: Character,
        owned_relics: &[RelicId],
        removals_so_far: u32,
        gray_slots: usize,
        gray_discount_pct: i32,
        rng: &mut Rng,
    ) -> Shop {
        let odds = CardOdds::for_relics(owned_relics);
        let picked = roll_cards_boosted(
            RoomKind::Normal,
            character,
            CARD_SLOTS,
            odds.rare_boost,
            rng,
        );
        let mut cards: Vec<ShopItem<CardRef>> =
            maybe_upgraded_at(picked, odds.upgraded_percent, rng)
                .into_iter()
                .map(|item| ShopItem {
                    item,
                    price: rolled(card_price(item), rng),
                    was: None,
                    sold: false,
                })
                .collect();
        // One of them is marked down.
        if !cards.is_empty() {
            let at = rng.below(cards.len() as u32) as usize;
            let pick = &mut cards[at];
            pick.was = Some(pick.price);
            pick.price = round5(pick.price * (100 - DISCOUNT) / 100);
        }

        let mut taken: Vec<RelicId> = owned_relics.to_vec();
        let mut relics = Vec::new();
        for _ in 0..RELIC_SLOTS {
            if let Some(r) = roll_relic_where(character, &taken, rng, sellable) {
                taken.push(r);
                relics.push(ShopItem {
                    item: r,
                    price: rolled(relic_price(r), rng),
                    was: None,
                    sold: false,
                });
            }
        }

        // Last, so the cards and relics are what they were before the shop sold incense.
        let mut incense: Vec<ShopItem<IncenseId>> = Vec::new();
        for _ in 0..INCENSE_SLOTS * 8 {
            if incense.len() == INCENSE_SLOTS {
                break;
            }
            let id = IncenseId::roll(character, rng);
            if incense.iter().all(|x| x.item != id) {
                incense.push(ShopItem {
                    item: id,
                    price: rolled(id.price(), rng),
                    was: None,
                    sold: false,
                });
            }
        }

        // Even later, so the cards, relics and incense are what they were before gray cards.
        let gray = gray_choice(rng, gray_slots)
            .into_iter()
            .map(|id| {
                let price = rolled(gray_price(id.rarity()), rng);
                let price = if gray_discount_pct > 0 {
                    round5(price * (100 - gray_discount_pct) / 100)
                } else {
                    price
                };
                ShopItem {
                    item: CardRef::new(id),
                    price,
                    was: None,
                    sold: false,
                }
            })
            .collect();

        Shop {
            cards,
            relics,
            incense,
            gray,
            removal_price: removal_price(removals_so_far),
            removal_used: false,
        }
    }
}

#[cfg(test)]
mod tests;
