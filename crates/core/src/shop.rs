//! The shop: a few cards and relics for gold, plus card removal.

use crate::card::{CardRarity, CardRef};
use crate::character::Character;
use crate::relic::{Rarity, RelicId, roll_relic_where};
use crate::rewards::{RoomKind, maybe_upgraded, roll_cards};
use crate::seed::Rng;

pub const CARD_SLOTS: usize = 5;
pub const RELIC_SLOTS: usize = 2;
const REMOVAL_BASE: i32 = 75;
const REMOVAL_STEP: i32 = 25;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ShopItem<T> {
    pub item: T,
    pub price: i32,
    pub sold: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Shop {
    pub cards: Vec<ShopItem<CardRef>>,
    pub relics: Vec<ShopItem<RelicId>>,
    pub removal_price: i32,
    pub removal_used: bool,
}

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

pub fn card_price(card: CardRef) -> i32 {
    let base = match card.id.rarity() {
        CardRarity::Common => 50,
        CardRarity::Uncommon => 75,
        CardRarity::Rare => 150,
        CardRarity::Starter | CardRarity::Special | CardRarity::Status | CardRarity::Curse => 999,
    };
    // An upgraded card costs half again as much.
    if card.upgraded { base * 3 / 2 } else { base }
}

/// Card removal costs more each time it is bought during a run.
pub fn removal_price(removals_so_far: u32) -> i32 {
    REMOVAL_BASE + REMOVAL_STEP * removals_so_far as i32
}

impl Shop {
    /// Stock a shop. Draw order is fixed (cards, then relics).
    pub fn roll(
        character: Character,
        owned_relics: &[RelicId],
        removals_so_far: u32,
        rng: &mut Rng,
    ) -> Shop {
        let picked = roll_cards(RoomKind::Normal, character, CARD_SLOTS, rng);
        let cards = maybe_upgraded(picked, rng)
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
            if let Some(r) = roll_relic_where(character, &taken, rng, sellable) {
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
mod tests;
