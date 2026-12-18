//! Enemy groups. One encounter is one group, fought together.

use crate::enemy::EnemyKind;
use crate::seed::Rng;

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

    pub fn name(self) -> &'static str {
        match self {
            EncounterId::LeechPair => "Leech Pair",
            EncounterId::WispSwarm => "Wisp Swarm",
            EncounterId::HoundAndWisp => "Hound and Wisp",
            EncounterId::ToadAndHound => "Toad and Hound",
            EncounterId::SporeGarden => "Spore Garden",
            EncounterId::PilgrimsProcession => "Pilgrims' Procession",
            EncounterId::DrownedWarden => "The Drowned Warden",
            EncounterId::TwinBells => "Twin Bells",
            EncounterId::MotherMire => "Mother Mire",
            EncounterId::CrawlerAndWraith => "Crawler and Wraith",
            EncounterId::MidgeCloud => "Midge Cloud",
            EncounterId::BruteAndMidges => "Brute and Midges",
            EncounterId::WraithVigil => "Wraith Vigil",
            EncounterId::HexedStag => "The Hexed Stag",
        }
    }

    pub fn enemies(self) -> &'static [EnemyKind] {
        match self {
            EncounterId::LeechPair => &[EnemyKind::MireLeech, EnemyKind::MireLeech],
            EncounterId::WispSwarm => &[EnemyKind::BogWisp, EnemyKind::BogWisp, EnemyKind::BogWisp],
            EncounterId::HoundAndWisp => &[EnemyKind::RotHound, EnemyKind::BogWisp],
            EncounterId::ToadAndHound => &[EnemyKind::LanternToad, EnemyKind::RotHound],
            EncounterId::SporeGarden => &[
                EnemyKind::SporeCluster,
                EnemyKind::CinderMoth,
                EnemyKind::SporeCluster,
            ],
            EncounterId::PilgrimsProcession => &[
                EnemyKind::GutterRat,
                EnemyKind::HollowPilgrim,
                EnemyKind::GutterRat,
            ],
            EncounterId::DrownedWarden => &[EnemyKind::DrownedWarden],
            EncounterId::TwinBells => &[EnemyKind::TwinBell, EnemyKind::TwinBell],
            EncounterId::CrawlerAndWraith => &[EnemyKind::MarshCrawler, EnemyKind::CandleWraith],
            EncounterId::MidgeCloud => &[
                EnemyKind::MireMidge,
                EnemyKind::MireMidge,
                EnemyKind::MireMidge,
                EnemyKind::MireMidge,
            ],
            EncounterId::BruteAndMidges => &[
                EnemyKind::MireMidge,
                EnemyKind::TallowBrute,
                EnemyKind::MireMidge,
            ],
            EncounterId::WraithVigil => &[
                EnemyKind::CandleWraith,
                EnemyKind::MarshCrawler,
                EnemyKind::CandleWraith,
            ],
            EncounterId::HexedStag => &[EnemyKind::HexedStag],
            // The two Leeches are what she raises again when they fall.
            EncounterId::MotherMire => &[
                EnemyKind::MireLeech,
                EnemyKind::MotherMire,
                EnemyKind::MireLeech,
            ],
        }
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
