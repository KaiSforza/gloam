//! Pure, deterministic game logic. No I/O, no rendering.

/// The build the rules come from (the crate version). A label for people; a replayer decides
/// by [`RULES_REV`].
pub const RULES_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Which rules a log was recorded under. **Bump it whenever a change alters what any seed
/// rolls or what any recorded action does** . Records and logs carry the
/// number they were made under; 0 means "unknown", which is an old one, recorded before any
/// reseed, so it counts as 1. A run takes the stamp when it STARTS and keeps it in its save.
///
/// A bump of this goes with a bump of `gloam_middle::save::SAVE_VERSION` (a test there pins
/// the pair), so that a run saved under the old rules is not resumed under the new ones.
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

    #[test]
    fn a_run_keeps_the_stamp_of_the_build_that_started_it() {
        use crate::run::Run;
        use crate::seed::Seed;
        let mut run = Run::new(Seed::from_bits(7));
        assert_eq!(
            (run.rules_rev, run.rules.as_str()),
            (RULES_REV, RULES_VERSION)
        );
        // Saved under an older build, finished under this one: the record says the old one.
        run.rules_rev = RULES_REV - 1;
        run.rules = "0.0.1".to_string();
        let back: Run = serde_json::from_str(&serde_json::to_string(&run).unwrap()).unwrap();
        let rec = back.record(10);
        assert_eq!(
            (rec.rules_rev, rec.rules.as_str()),
            (RULES_REV - 1, "0.0.1")
        );
        assert!(!replayable_under_this_build(rec.rules_rev));
    }

    #[test]
    fn a_run_saved_without_a_stamp_reads_as_unknown() {
        use crate::run::Run;
        use crate::seed::Seed;
        let mut value = serde_json::to_value(Run::new(Seed::from_bits(7))).unwrap();
        let map = value.as_object_mut().unwrap();
        map.remove("rules_rev");
        map.remove("rules");
        let back: Run = serde_json::from_value(value).unwrap();
        assert_eq!((back.rules_rev, back.rules.as_str()), (0, ""));
    }
}
