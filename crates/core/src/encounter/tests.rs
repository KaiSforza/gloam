use super::*;
use crate::seed::{Seed, Stream};

#[test]
fn the_pools_agree_with_the_tiers() {
    for a in Ancient::ALL {
        for e in EncounterId::normals(a).iter().chain(EncounterId::easy(a)) {
            assert_eq!(e.tier(), RoomKind::Normal, "{e:?}");
        }
        for e in EncounterId::elites(a) {
            assert_eq!(e.tier(), RoomKind::Elite, "{e:?}");
        }
        for b in EncounterId::bosses(a) {
            assert_eq!(b.tier(), RoomKind::Boss);
        }
    }
    for e in EncounterId::ALL {
        assert_eq!(e.spec().id(), e);
    }
}

#[test]
fn each_act_has_enough_to_choose_from() {
    for a in Ancient::ALL {
        assert!(EncounterId::normals(a).len() >= 5, "{a:?}");
        assert!(EncounterId::easy(a).len() >= 3, "{a:?}");
        // The Barrow has a fourth elite, the Mortsafe.
        let elites = if a == Ancient::Gravewarden { 4 } else { 3 };
        assert_eq!(EncounterId::elites(a).len(), elites, "{a:?}");
        assert_eq!(EncounterId::bosses(a).len(), 2, "{a:?}");
    }
}

#[test]
fn encounters_are_grouped() {
    for a in Ancient::ALL {
        for e in EncounterId::normals(a).iter().chain(EncounterId::easy(a)) {
            assert!(e.enemies().len() >= 2, "{e:?}");
        }
        for e in EncounterId::elites(a) {
            assert!(!e.enemies().is_empty(), "{e:?}");
        }
        for b in EncounterId::bosses(a) {
            assert!(b.enemies().len() >= 3);
        }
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
        all.extend(EncounterId::easy(a));
        all.extend(EncounterId::elites(a));
        all.extend(EncounterId::bosses(a));
    }
    all.sort_by_key(|e| e.name());
    let mut every = EncounterId::ALL.to_vec();
    every.sort_by_key(|e| e.name());
    assert_eq!(all, every);
}

#[test]
fn the_easy_groups_are_easier_than_the_rest_of_their_act() {
    let weight = |ids: &[EncounterId]| -> f32 {
        let total: i32 = ids
            .iter()
            .map(|e| e.enemies().iter().map(|k| k.hp_range().0).sum::<i32>())
            .sum();
        total as f32 / ids.len() as f32
    };
    for a in Ancient::ALL {
        assert!(
            weight(EncounterId::easy(a)) < weight(EncounterId::normals(a)),
            "{a:?}"
        );
    }
}

#[test]
fn the_lantern_toad_and_the_rot_hound_never_share_a_group() {
    for e in EncounterId::ALL {
        let k = e.enemies();
        assert!(
            !(k.contains(&EnemyKind::LanternToad) && k.contains(&EnemyKind::RotHound)),
            "{e:?}"
        );
    }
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
            weight(EncounterId::bosses(a)) < weight(EncounterId::bosses(b)),
            "bosses {a:?} -> {b:?}"
        );
    }
}

#[test]
fn bosses_stand_in_the_middle_and_nothing_is_wider_than_the_stage() {
    for a in Ancient::ALL {
        for b in EncounterId::bosses(a) {
            let boss = b.enemies();
            assert_eq!(boss.len() % 2, 1);
        }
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

#[test]
fn the_pallbearers_rest_and_the_mortsafe_is_drawn_often() {
    let seed = Seed::from_bits(9);
    let mut r = seed.stream(Stream::Encounters);
    let rolls: Vec<EncounterId> = (0..300)
        .map(|_| EncounterId::roll_elite(Ancient::Gravewarden, &mut r))
        .collect();
    assert!(!rolls.contains(&EncounterId::Pallbearers));
    let mortsafe = rolls
        .iter()
        .filter(|&&e| e == EncounterId::MortsafeEnc)
        .count();
    assert!((70..=130).contains(&mortsafe), "{mortsafe} of 300");
}

/// How many variants the enum has besides the test-only probes. Update with `ordinal`.
const VARIANT_COUNT: usize = 53;

/// Position of `id` among the real variants. The match is exhaustive, so the compiler
/// asks for an arm when a variant is added; add it to `ALL` too.
fn ordinal(id: EncounterId) -> Option<usize> {
    match id {
        EncounterId::LeechPair => Some(0),
        EncounterId::WispSwarm => Some(1),
        EncounterId::HoundAndWisp => Some(2),
        EncounterId::ToadAndWisp => Some(3),
        EncounterId::HoundAndLeeches => Some(4),
        EncounterId::SporeGarden => Some(5),
        EncounterId::PilgrimsProcession => Some(6),
        EncounterId::DrownedWarden => Some(7),
        EncounterId::TwinBells => Some(8),
        EncounterId::MotherMire => Some(9),
        EncounterId::CrawlerAndWraith => Some(10),
        EncounterId::MidgeCloud => Some(11),
        EncounterId::BruteAndMidges => Some(12),
        EncounterId::WraithVigil => Some(13),
        EncounterId::HexedStag => Some(14),
        EncounterId::Graveside => Some(15),
        EncounterId::WidowsWeb => Some(16),
        EncounterId::CairnGarden => Some(17),
        EncounterId::FuneralProcession => Some(18),
        EncounterId::BarrowWatch => Some(19),
        EncounterId::OssuaryKnightEnc => Some(20),
        EncounterId::MortsafeEnc => Some(21),
        EncounterId::ShadeAndWisp => Some(22),
        EncounterId::GolemAndImp => Some(23),
        EncounterId::Pallbearers => Some(24),
        EncounterId::SextonsWake => Some(25),
        EncounterId::Ashfall => Some(26),
        EncounterId::Hailstorm => Some(27),
        EncounterId::CinderPack => Some(28),
        EncounterId::WretchedDrift => Some(29),
        EncounterId::StormFront => Some(30),
        EncounterId::ThunderheadEnc => Some(31),
        EncounterId::CinderColossusEnc => Some(32),
        EncounterId::AshenTempestEnc => Some(33),
        EncounterId::LampwrightEnc => Some(34),
        EncounterId::CrowFlock => Some(35),
        EncounterId::MimicDen => Some(36),
        EncounterId::GhoulFeast => Some(37),
        EncounterId::WightHollow => Some(38),
        EncounterId::BurialRites => Some(39),
        EncounterId::ReliquaryEnc => Some(40),
        EncounterId::CairnKingEnc => Some(41),
        EncounterId::ImpPack => Some(42),
        EncounterId::BeetleWall => Some(43),
        EncounterId::GaleFlight => Some(44),
        EncounterId::HagsCircle => Some(45),
        EncounterId::Smokestack => Some(46),
        EncounterId::SentinelEnc => Some(47),
        EncounterId::SlagTitanEnc => Some(48),
        EncounterId::SheetAndPenitent => Some(49),
        EncounterId::SpritePair => Some(50),
        EncounterId::ImpAndWisp => Some(51),
        EncounterId::SpritesAndImp => Some(52),
    }
}

#[test]
fn every_variant_is_in_all_once() {
    assert_eq!(
        EncounterId::ALL.len(),
        VARIANT_COUNT,
        "ALL and the variants differ in number"
    );
    let mut seen: Vec<usize> = EncounterId::ALL
        .iter()
        .map(|id| ordinal(*id).unwrap_or_else(|| panic!("{id:?} is a test-only variant in ALL")))
        .collect();
    seen.sort_unstable();
    assert_eq!(
        seen,
        (0..VARIANT_COUNT).collect::<Vec<_>>(),
        "a variant is missing or doubled in ALL"
    );
}
