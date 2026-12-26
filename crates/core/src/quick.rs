//! Quick Play: a short run of three acts, each a fixed route of seven stops and a boss.
//!
//! The route is a [`Map::quick`](crate::map::Map::quick) line, [`PLAN`] its stops. Each
//! act draws its enemies from its own pools, like a normal run.

use crate::card::{CardId, CardRarity};
use crate::character::Character;
use crate::map::NodeKind;
use crate::seed::Rng;

/// Cards in the opening pool.
pub const POOL_SIZE: usize = 20;
/// Cards you may take from the pool.
pub const POOL_PICKS: usize = 3;
/// Offers in the free shop.
pub const SHOP_OFFERS: usize = 6;
/// Offers you may take from the free shop.
pub const SHOP_PICKS: usize = 3;

/// The chance, in percent, that a pool slot rolls each rarity.
pub const POOL_ODDS: [(CardRarity, u32); 3] = [
    (CardRarity::Common, 50),
    (CardRarity::Uncommon, 40),
    (CardRarity::Rare, 10),
];

/// Pick a rarity by [`POOL_ODDS`] among those with cards left, then take a random card of
/// it out of its list. `None` once every list is empty.
fn pick_card(pools: &mut [(CardRarity, Vec<CardId>); 3], rng: &mut Rng) -> Option<CardId> {
    let total: u32 = pools
        .iter()
        .zip(POOL_ODDS)
        .filter(|((_, cards), _)| !cards.is_empty())
        .map(|(_, (_, weight))| weight)
        .sum();
    if total == 0 {
        return None;
    }
    let mut roll = rng.below(total);
    for ((_, cards), (_, weight)) in pools.iter_mut().zip(POOL_ODDS) {
        if cards.is_empty() {
            continue;
        }
        if roll < weight {
            let i = rng.below(cards.len() as u32) as usize;
            return Some(cards.remove(i));
        }
        roll -= weight;
    }
    None
}

/// The [`POOL_SIZE`] distinct cards of the opening pool: each slot rolls a rarity by
/// [`POOL_ODDS`] (falling back to one that still has cards), then a card of it.
pub fn roll_pool(character: Character, rng: &mut Rng) -> Vec<CardId> {
    let mut pools = POOL_ODDS.map(|(rarity, _)| (rarity, CardId::of_rarity(rarity, character)));
    (0..POOL_SIZE)
        .map_while(|_| pick_card(&mut pools, rng))
        .collect()
}

/// The seven stops before the act's boss, in order. Every act has the same route.
pub const PLAN: [NodeKind; 7] = [
    NodeKind::Fight,
    NodeKind::Fight,
    NodeKind::Shop,
    NodeKind::Fight,
    NodeKind::Elite,
    NodeKind::Treasure,
    NodeKind::Rest,
];

#[cfg(test)]
mod tests;
