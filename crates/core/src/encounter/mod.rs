//! Enemy groups. One encounter is one group, fought together.

use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;
use crate::seed::Rng;

pub mod brute_and_midges;
pub mod crawler_and_wraith;
pub mod drowned_warden;
pub mod hexed_stag;
pub mod hound_and_wisp;
pub mod leech_pair;
pub mod midge_cloud;
pub mod mother_mire;
pub mod pilgrims_procession;
pub mod spore_garden;
pub mod toad_and_hound;
pub mod twin_bells;
pub mod wisp_swarm;
pub mod wraith_vigil;

/// Everything an encounter is: one group of enemies, fought together. Each encounter is a
/// unit struct in its own file under `encounter/`; [`EncounterId::spec`] finds it.
///
/// To add one: write its file, add an [`EncounterId`] variant, and list it in
/// [`EncounterId::ALL`], [`EncounterId::spec`] and the `NORMAL` or `ELITE` list for its
/// tier. A test checks the lists against the tiers.
pub trait EncounterSpec: Send + Sync {
    fn id(&self) -> EncounterId;
    fn name(&self) -> &'static str;
    /// Which kind of room it is fought in.
    fn tier(&self) -> RoomKind;
    fn enemies(&self) -> &'static [EnemyKind];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EncounterId {
    LeechPair,
    WispSwarm,
    HoundAndWisp,
    ToadAndHound,
    SporeGarden,
    PilgrimsProcession,
    DrownedWarden,
    TwinBells,
    MotherMire,
    CrawlerAndWraith,
    MidgeCloud,
    BruteAndMidges,
    WraithVigil,
    HexedStag,
}

impl EncounterId {
    pub const ALL: [EncounterId; 14] = [
        EncounterId::LeechPair,
        EncounterId::WispSwarm,
        EncounterId::HoundAndWisp,
        EncounterId::ToadAndHound,
        EncounterId::SporeGarden,
        EncounterId::PilgrimsProcession,
        EncounterId::DrownedWarden,
        EncounterId::TwinBells,
        EncounterId::MotherMire,
        EncounterId::CrawlerAndWraith,
        EncounterId::MidgeCloud,
        EncounterId::BruteAndMidges,
        EncounterId::WraithVigil,
        EncounterId::HexedStag,
    ];
    pub const NORMAL: [EncounterId; 10] = [
        EncounterId::LeechPair,
        EncounterId::WispSwarm,
        EncounterId::HoundAndWisp,
        EncounterId::ToadAndHound,
        EncounterId::SporeGarden,
        EncounterId::PilgrimsProcession,
        EncounterId::CrawlerAndWraith,
        EncounterId::MidgeCloud,
        EncounterId::BruteAndMidges,
        EncounterId::WraithVigil,
    ];
    pub const ELITE: [EncounterId; 3] = [
        EncounterId::DrownedWarden,
        EncounterId::TwinBells,
        EncounterId::HexedStag,
    ];
    pub const BOSS: EncounterId = EncounterId::MotherMire;

    /// The encounter itself.
    pub fn spec(self) -> &'static dyn EncounterSpec {
        match self {
            EncounterId::LeechPair => &leech_pair::LeechPair,
            EncounterId::WispSwarm => &wisp_swarm::WispSwarm,
            EncounterId::HoundAndWisp => &hound_and_wisp::HoundAndWisp,
            EncounterId::ToadAndHound => &toad_and_hound::ToadAndHound,
            EncounterId::SporeGarden => &spore_garden::SporeGarden,
            EncounterId::PilgrimsProcession => &pilgrims_procession::PilgrimsProcession,
            EncounterId::DrownedWarden => &drowned_warden::DrownedWarden,
            EncounterId::TwinBells => &twin_bells::TwinBells,
            EncounterId::MotherMire => &mother_mire::MotherMire,
            EncounterId::CrawlerAndWraith => &crawler_and_wraith::CrawlerAndWraith,
            EncounterId::MidgeCloud => &midge_cloud::MidgeCloud,
            EncounterId::BruteAndMidges => &brute_and_midges::BruteAndMidges,
            EncounterId::WraithVigil => &wraith_vigil::WraithVigil,
            EncounterId::HexedStag => &hexed_stag::HexedStag,
        }
    }

    pub fn name(self) -> &'static str {
        self.spec().name()
    }

    pub fn tier(self) -> RoomKind {
        self.spec().tier()
    }

    pub fn enemies(self) -> &'static [EnemyKind] {
        self.spec().enemies()
    }

    pub fn roll_normal(rng: &mut Rng) -> EncounterId {
        *rng.pick(&Self::NORMAL).expect("NORMAL is non-empty")
    }

    pub fn roll_elite(rng: &mut Rng) -> EncounterId {
        *rng.pick(&Self::ELITE).expect("ELITE is non-empty")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seed::{Seed, Stream};

    #[test]
    fn the_lists_agree_with_the_tiers() {
        for e in EncounterId::ALL {
            assert_eq!(e.spec().id(), e);
            assert_eq!(
                EncounterId::NORMAL.contains(&e),
                e.tier() == RoomKind::Normal,
                "{e:?}"
            );
            assert_eq!(
                EncounterId::ELITE.contains(&e),
                e.tier() == RoomKind::Elite,
                "{e:?}"
            );
            assert_eq!(e == EncounterId::BOSS, e.tier() == RoomKind::Boss, "{e:?}");
        }
    }

    #[test]
    fn encounters_are_grouped() {
        for e in EncounterId::NORMAL {
            assert!(e.enemies().len() >= 2, "{e:?}");
        }
        for e in EncounterId::ELITE {
            assert!(!e.enemies().is_empty(), "{e:?}");
        }
        assert_eq!(EncounterId::TwinBells.enemies().len(), 2);
        assert!(EncounterId::BOSS.enemies().len() >= 3);
    }

    #[test]
    fn every_enemy_but_the_spawned_ones_appears_in_a_group() {
        for k in EnemyKind::ALL {
            let found = EncounterId::ALL.iter().any(|e| e.enemies().contains(&k));
            assert_eq!(found, k != EnemyKind::Sporeling, "{k:?}");
        }
    }

    #[test]
    fn the_lists_cover_every_group_once() {
        let mut all: Vec<EncounterId> = EncounterId::NORMAL.to_vec();
        all.extend(EncounterId::ELITE);
        all.push(EncounterId::BOSS);
        let mut a = all.clone();
        let mut b = EncounterId::ALL.to_vec();
        a.sort_by_key(|e| e.name());
        b.sort_by_key(|e| e.name());
        assert_eq!(a, b);
    }

    #[test]
    fn the_boss_is_in_the_middle_and_nothing_is_wider_than_the_stage() {
        let boss = EncounterId::BOSS.enemies();
        assert_eq!(boss[1], EnemyKind::MotherMire);
        for e in EncounterId::ALL {
            assert!(e.enemies().len() <= crate::combat::MAX_ENEMIES, "{e:?}");
        }
    }

    #[test]
    fn elite_roll_is_deterministic_and_elite() {
        let seed = Seed::from_bits(5);
        let roll = || {
            let mut r = seed.stream(Stream::Encounters);
            (0..10)
                .map(|_| EncounterId::roll_elite(&mut r))
                .collect::<Vec<_>>()
        };
        assert_eq!(roll(), roll());
        assert!(roll().iter().all(|e| EncounterId::ELITE.contains(e)));
    }

    #[test]
    fn roll_is_deterministic() {
        let seed = Seed::from_bits(5);
        let a: Vec<_> = {
            let mut r = seed.stream(Stream::Encounters);
            (0..10).map(|_| EncounterId::roll_normal(&mut r)).collect()
        };
        let b: Vec<_> = {
            let mut r = seed.stream(Stream::Encounters);
            (0..10).map(|_| EncounterId::roll_normal(&mut r)).collect()
        };
        assert_eq!(a, b);
    }
}
