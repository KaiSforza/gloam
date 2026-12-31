//! Pure, deterministic game logic. No I/O, no rendering.

/// The build the rules come from (the crate version). A label for people; a replayer decides
/// by [`RULES_REV`].
pub const RULES_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Which rules a log was recorded under. **Bump it whenever a change alters what any seed
/// rolls or what any recorded action does** . Records and logs carry the
/// number they were made under; 0 means "unknown", which is an old one, recorded before any
/// reseed, so it counts as 1.
///
/// 2: R9, the gray card offer and random upgrade rolls no longer depend on the history or the
/// deck size (rev 1 logs do not replay).
pub const RULES_REV: u32 = 2;

/// A log stamped `rev` plays back the way it was recorded in this build. A stamp of 0 (made
/// before stamps existed) counts as 1.
pub fn replayable_under_this_build(rev: u32) -> bool {
    rev.max(1) == RULES_REV
}

pub mod ancient;
pub mod card;
pub mod character;
pub mod combat;
pub mod effect;
pub mod encounter;
pub mod enemy;
pub mod event;
pub mod event_room;
pub mod history;
pub mod incense;
pub mod keyword;
pub mod map;
pub mod quick;
pub mod quick_shop;
pub mod relic;
pub mod rewards;
pub mod run;
pub mod score;
pub mod seed;
pub mod shop;
pub mod status;

#[cfg(test)]
mod rules_tests {
    use super::*;

    #[test]
    fn only_the_rev_of_this_build_replays_and_zero_counts_as_one() {
        assert!(replayable_under_this_build(RULES_REV));
        // Rev 0 (unknown) counts as rev 1, which is no longer this build's.
        assert!(!replayable_under_this_build(0));
        assert!(!replayable_under_this_build(1));
        assert!(!replayable_under_this_build(RULES_REV + 1));
        assert!(!RULES_VERSION.is_empty());
    }
}
