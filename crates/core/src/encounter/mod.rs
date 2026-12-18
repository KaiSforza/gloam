//! Enemy groups. One encounter is one group, fought together.
//!
//! Every act belongs to an ancient, and each ancient has its own pools of encounters: some
//! normal fights, some elites, and a boss. Later acts are harder.

use crate::ancient::Ancient;
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;
use crate::seed::Rng;

pub mod ashen_tempest;
pub mod ashfall;
pub mod barrow_watch;
pub mod brute_and_midges;
pub mod cairn_garden;
pub mod cinder_colossus;
pub mod cinder_pack;
pub mod crawler_and_wraith;
pub mod drowned_warden;
pub mod funeral_procession;
pub mod graveside;
pub mod hailstorm;
pub mod hexed_stag;
pub mod hound_and_wisp;
pub mod leech_pair;
pub mod midge_cloud;
pub mod mother_mire;
pub mod ossuary_knight;
pub mod pallbearers;
pub mod pilgrims_procession;
pub mod sextons_wake;
pub mod spore_garden;
pub mod storm_front;
pub mod thunderhead;
pub mod toad_and_hound;
pub mod twin_bells;
pub mod widows_web;
pub mod wisp_swarm;
pub mod wraith_vigil;
pub mod wretched_drift;

/// Everything an encounter is: one group of enemies, fought together. Each encounter is a
/// unit struct in its own file under `encounter/`; [`EncounterId::spec`] finds it.
///
/// To add one: write its file, add an [`EncounterId`] variant, and list it in
/// [`EncounterId::ALL`], [`EncounterId::spec`] and the pool of its ancient (see
/// [`EncounterId::normals`], [`EncounterId::elites`] and [`EncounterId::boss`]). A test
/// checks the pools against the tiers.
pub trait EncounterSpec: Send + Sync {
    fn id(&self) -> EncounterId;
    fn name(&self) -> &'static str;
    /// Which kind of room it is fought in.
    fn tier(&self) -> RoomKind;
    fn enemies(&self) -> &'static [EnemyKind];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EncounterId {
    // The Lamplighter's: the mire and its lights.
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
    // The Gravewarden's: the barrow.
    Graveside,
    WidowsWeb,
    CairnGarden,
    FuneralProcession,
    BarrowWatch,
    OssuaryKnightEnc,
    Pallbearers,
    SextonsWake,
    // Ashweather's: the ashfall.
    Ashfall,
    Hailstorm,
    CinderPack,
    WretchedDrift,
    StormFront,
    ThunderheadEnc,
    CinderColossusEnc,
    AshenTempestEnc,
}

use EncounterId as E;

impl EncounterId {
    pub const ALL: [EncounterId; 30] = [
        E::LeechPair,
        E::WispSwarm,
        E::HoundAndWisp,
        E::ToadAndHound,
        E::SporeGarden,
        E::PilgrimsProcession,
        E::DrownedWarden,
        E::TwinBells,
        E::MotherMire,
        E::CrawlerAndWraith,
        E::MidgeCloud,
        E::BruteAndMidges,
        E::WraithVigil,
        E::HexedStag,
        E::Graveside,
        E::WidowsWeb,
        E::CairnGarden,
        E::FuneralProcession,
        E::BarrowWatch,
        E::OssuaryKnightEnc,
        E::Pallbearers,
        E::SextonsWake,
        E::Ashfall,
        E::Hailstorm,
        E::CinderPack,
        E::WretchedDrift,
        E::StormFront,
        E::ThunderheadEnc,
        E::CinderColossusEnc,
        E::AshenTempestEnc,
    ];

    /// The normal fights of an ancient's act.
    pub fn normals(ancient: Ancient) -> &'static [EncounterId] {
        match ancient {
            Ancient::Lamplighter => &[
                E::LeechPair,
                E::WispSwarm,
                E::HoundAndWisp,
                E::ToadAndHound,
                E::SporeGarden,
                E::PilgrimsProcession,
                E::CrawlerAndWraith,
                E::MidgeCloud,
                E::BruteAndMidges,
                E::WraithVigil,
            ],
            Ancient::Gravewarden => &[
                E::Graveside,
                E::WidowsWeb,
                E::CairnGarden,
                E::FuneralProcession,
                E::BarrowWatch,
            ],
            Ancient::Ashweather => &[
                E::Ashfall,
                E::Hailstorm,
                E::CinderPack,
                E::WretchedDrift,
                E::StormFront,
            ],
        }
    }

    /// The elite fights of an ancient's act.
    pub fn elites(ancient: Ancient) -> &'static [EncounterId] {
        match ancient {
            Ancient::Lamplighter => &[E::DrownedWarden, E::TwinBells, E::HexedStag],
            Ancient::Gravewarden => &[E::OssuaryKnightEnc, E::Pallbearers],
            Ancient::Ashweather => &[E::ThunderheadEnc, E::CinderColossusEnc],
        }
    }

    /// The boss at the end of an ancient's act.
    pub fn boss(ancient: Ancient) -> EncounterId {
        match ancient {
            Ancient::Lamplighter => E::MotherMire,
            Ancient::Gravewarden => E::SextonsWake,
            Ancient::Ashweather => E::AshenTempestEnc,
        }
    }

    /// The encounter itself.
    pub fn spec(self) -> &'static dyn EncounterSpec {
        match self {
            E::LeechPair => &leech_pair::LeechPair,
            E::WispSwarm => &wisp_swarm::WispSwarm,
            E::HoundAndWisp => &hound_and_wisp::HoundAndWisp,
            E::ToadAndHound => &toad_and_hound::ToadAndHound,
            E::SporeGarden => &spore_garden::SporeGarden,
            E::PilgrimsProcession => &pilgrims_procession::PilgrimsProcession,
            E::DrownedWarden => &drowned_warden::DrownedWarden,
            E::TwinBells => &twin_bells::TwinBells,
            E::MotherMire => &mother_mire::MotherMire,
            E::CrawlerAndWraith => &crawler_and_wraith::CrawlerAndWraith,
            E::MidgeCloud => &midge_cloud::MidgeCloud,
            E::BruteAndMidges => &brute_and_midges::BruteAndMidges,
            E::WraithVigil => &wraith_vigil::WraithVigil,
            E::HexedStag => &hexed_stag::HexedStag,
            E::Graveside => &graveside::Graveside,
            E::WidowsWeb => &widows_web::WidowsWeb,
            E::CairnGarden => &cairn_garden::CairnGarden,
            E::FuneralProcession => &funeral_procession::FuneralProcession,
            E::BarrowWatch => &barrow_watch::BarrowWatch,
            E::OssuaryKnightEnc => &ossuary_knight::OssuaryKnightEnc,
            E::Pallbearers => &pallbearers::Pallbearers,
            E::SextonsWake => &sextons_wake::SextonsWake,
            E::Ashfall => &ashfall::Ashfall,
            E::Hailstorm => &hailstorm::Hailstorm,
            E::CinderPack => &cinder_pack::CinderPack,
            E::WretchedDrift => &wretched_drift::WretchedDrift,
            E::StormFront => &storm_front::StormFront,
            E::ThunderheadEnc => &thunderhead::ThunderheadEnc,
            E::CinderColossusEnc => &cinder_colossus::CinderColossusEnc,
            E::AshenTempestEnc => &ashen_tempest::AshenTempestEnc,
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

    /// The ancient whose act this is fought in.
    pub fn ancient(self) -> Ancient {
        Ancient::ALL
            .into_iter()
            .find(|&a| {
                Self::normals(a).contains(&self)
                    || Self::elites(a).contains(&self)
                    || Self::boss(a) == self
            })
            .expect("every encounter belongs to an ancient")
    }

    pub fn roll_normal(ancient: Ancient, rng: &mut Rng) -> EncounterId {
        *rng.pick(Self::normals(ancient)).expect("pool is non-empty")
    }

    pub fn roll_elite(ancient: Ancient, rng: &mut Rng) -> EncounterId {
        *rng.pick(Self::elites(ancient)).expect("pool is non-empty")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seed::{Seed, Stream};

    #[test]
    fn the_pools_agree_with_the_tiers() {
        for a in Ancient::ALL {
            for e in EncounterId::normals(a) {
                assert_eq!(e.tier(), RoomKind::Normal, "{e:?}");
            }
            for e in EncounterId::elites(a) {
                assert_eq!(e.tier(), RoomKind::Elite, "{e:?}");
            }
            assert_eq!(EncounterId::boss(a).tier(), RoomKind::Boss);
        }
        for e in EncounterId::ALL {
            assert_eq!(e.spec().id(), e);
        }
    }

    #[test]
    fn each_act_has_enough_to_choose_from() {
        for a in Ancient::ALL {
            assert!(EncounterId::normals(a).len() >= 5, "{a:?}");
            assert!(EncounterId::elites(a).len() >= 2, "{a:?}");
        }
    }

    #[test]
    fn encounters_are_grouped() {
        for a in Ancient::ALL {
            for e in EncounterId::normals(a) {
                assert!(e.enemies().len() >= 2, "{e:?}");
            }
            for e in EncounterId::elites(a) {
                assert!(!e.enemies().is_empty(), "{e:?}");
            }
            assert!(EncounterId::boss(a).enemies().len() >= 3);
        }
        assert_eq!(EncounterId::TwinBells.enemies().len(), 2);
        assert_eq!(EncounterId::Pallbearers.enemies().len(), 2);
    }

    #[test]
    fn every_enemy_but_the_spawned_ones_appears_in_a_group() {
        for k in EnemyKind::ALL {
            let found = EncounterId::ALL.iter().any(|e| e.enemies().contains(&k));
            assert_eq!(found, k != EnemyKind::Sporeling, "{k:?}");
        }
    }

    #[test]
    fn the_pools_cover_every_group_exactly_once() {
        let mut all: Vec<EncounterId> = Vec::new();
        for a in Ancient::ALL {
            all.extend(EncounterId::normals(a));
            all.extend(EncounterId::elites(a));
            all.push(EncounterId::boss(a));
        }
        all.sort_by_key(|e| e.name());
        let mut every = EncounterId::ALL.to_vec();
        every.sort_by_key(|e| e.name());
        assert_eq!(all, every);
    }

    #[test]
    fn every_act_has_its_own_enemies() {
        // Nothing is shared between acts, except what a boss summons.
        for a in Ancient::ALL {
            for b in Ancient::ALL {
                if a == b {
                    continue;
                }
                for e in EncounterId::ALL.iter().filter(|e| e.ancient() == a) {
                    for k in e.enemies() {
                        let elsewhere = EncounterId::ALL
                            .iter()
                            .filter(|o| o.ancient() == b)
                            .any(|o| o.enemies().contains(k));
                        assert!(!elsewhere, "{k:?} is in two acts");
                    }
                }
            }
        }
    }

    #[test]
    fn each_act_is_harder_than_the_one_before() {
        // The mean of the least health a fight can start with.
        let weight = |ids: &[EncounterId]| -> f32 {
            let total: i32 = ids
                .iter()
                .map(|e| e.enemies().iter().map(|k| k.hp_range().0).sum::<i32>())
                .sum();
            total as f32 / ids.len() as f32
        };
        let order = Ancient::ALL;
        for pair in order.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            assert!(
                weight(EncounterId::normals(a)) < weight(EncounterId::normals(b)),
                "normals {a:?} -> {b:?}"
            );
            assert!(
                weight(EncounterId::elites(a)) < weight(EncounterId::elites(b)),
                "elites {a:?} -> {b:?}"
            );
            assert!(
                weight(&[EncounterId::boss(a)]) < weight(&[EncounterId::boss(b)]),
                "bosses {a:?} -> {b:?}"
            );
        }
    }

    #[test]
    fn bosses_stand_in_the_middle_and_nothing_is_wider_than_the_stage() {
        for a in Ancient::ALL {
            let boss = EncounterId::boss(a).enemies();
            assert_eq!(boss.len() % 2, 1);
            let mid = boss[boss.len() / 2];
            assert!(mid.art().len() > 7, "{mid:?}");
        }
        for e in EncounterId::ALL {
            assert!(e.enemies().len() <= crate::combat::MAX_ENEMIES, "{e:?}");
        }
    }

    #[test]
    fn rolls_are_deterministic_and_from_the_pool() {
        let seed = Seed::from_bits(5);
        for a in Ancient::ALL {
            let roll = || {
                let mut r = seed.stream(Stream::Encounters);
                (0..10)
                    .map(|_| {
                        (
                            EncounterId::roll_normal(a, &mut r),
                            EncounterId::roll_elite(a, &mut r),
                        )
                    })
                    .collect::<Vec<_>>()
            };
            assert_eq!(roll(), roll());
            for (n, e) in roll() {
                assert!(EncounterId::normals(a).contains(&n));
                assert!(EncounterId::elites(a).contains(&e));
            }
        }
    }
}
