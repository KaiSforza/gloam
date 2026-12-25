//! Quick Play: a short run with a fixed route of seven stops and one boss.
//!
//! The route is a [`Map::quick`](crate::map::Map::quick) line; [`PLAN`] says which act's
//! enemies each stop draws from.

use crate::map::NodeKind;

/// Cards in the opening pool.
pub const POOL_SIZE: usize = 20;
/// Cards you may take from the pool.
pub const POOL_PICKS: usize = 3;
/// Offers in the free shop.
pub const SHOP_OFFERS: usize = 6;
/// Offers you may take from the free shop.
pub const SHOP_PICKS: usize = 3;
/// The act whose boss ends the run.
pub const BOSS_ACT: u32 = 3;

/// One stop of the route.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stop {
    pub kind: NodeKind,
    /// The act whose enemies it draws from (0 for stops without a fight).
    pub act: u32,
    /// A fight drawn from the easy groups.
    pub easy: bool,
}

const fn stop(kind: NodeKind, act: u32, easy: bool) -> Stop {
    Stop { kind, act, easy }
}

/// The seven stops before the boss, in order.
pub const PLAN: [Stop; 7] = [
    stop(NodeKind::Fight, 1, true),
    stop(NodeKind::Fight, 1, true),
    stop(NodeKind::Shop, 0, false),
    stop(NodeKind::Fight, 2, false),
    stop(NodeKind::Elite, 2, false),
    stop(NodeKind::Treasure, 0, false),
    stop(NodeKind::Rest, 0, false),
];

#[cfg(test)]
mod tests;
