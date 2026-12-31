use super::*;
use crate::seed::{Seed, Stream};

fn rng(n: u64) -> Rng {
    Seed::from_bits(n).stream(Stream::EnemyAi)
}

fn ctx() -> AiCtx {
    AiCtx {
        turns: 0,
        hp: 50,
        max_hp: 50,
        holding: false,
        free_slots: 1,
    }
}

#[test]
fn every_kind_resolves_to_its_own_enemy() {
    for k in EnemyKind::ALL {
        assert_eq!(k.spec().kind(), k);
    }
}

#[test]
fn every_move_is_listed_for_exactly_one_kind() {
    for mv in EnemyMove::all() {
        let owners = EnemyKind::ALL
            .iter()
            .filter(|k| k.moves().contains(&mv))
            .count();
        assert_eq!(owners, 1, "{mv:?}");
    }
    let listed: usize = EnemyKind::ALL.iter().map(|k| k.moves().len()).sum();
    assert_eq!(listed, EnemyMove::all().count());
}

#[test]
fn everything_has_a_name_text_and_sane_hp() {
    for k in EnemyKind::ALL {
        let (lo, hi) = k.hp_range();
        assert!(0 < lo && lo <= hi, "{k:?}");
        assert!(!k.name().is_empty() && !k.blurb().is_empty(), "{k:?}");
    }
    for mv in EnemyMove::all() {
        assert!(!mv.name().is_empty() && !mv.effects().is_empty(), "{mv:?}");
    }
}

#[test]
fn moves_belong_to_their_kind() {
    let mut rng = rng(1);
    for kind in EnemyKind::ALL {
        let mut mv = kind.first_move(&mut rng);
        let mut c = ctx();
        for _ in 0..300 {
            assert!(kind.moves().contains(&mv), "{kind:?} chose {mv:?}");
            c.turns += 1;
            c.holding = !c.holding;
            c.free_slots = (c.turns % 3) as usize;
            mv = kind.next_move(mv, &c, &mut rng);
        }
    }
}

#[test]
fn leech_never_latches_twice_in_a_row() {
    let mut rng = rng(9);
    let mut prev = EnemyKind::MireLeech.first_move(&mut rng);
    for _ in 0..500 {
        let next = EnemyKind::MireLeech.next_move(prev, &ctx(), &mut rng);
        assert!(
            !(prev == crate::enemy::mire_leech::LATCH && next == crate::enemy::mire_leech::LATCH)
        );
        prev = next;
    }
}

#[test]
fn the_toad_never_croaks_twice_in_a_row() {
    let mut rng = rng(4);
    let mut prev = crate::enemy::lantern_toad::CROAK;
    for _ in 0..300 {
        let next = EnemyKind::LanternToad.next_move(prev, &ctx(), &mut rng);
        assert!(
            !(prev == crate::enemy::lantern_toad::CROAK
                && next == crate::enemy::lantern_toad::CROAK)
        );
        prev = next;
    }
}

#[test]
fn the_moth_never_dusts_twice_in_a_row() {
    let mut rng = rng(5);
    let mut prev = crate::enemy::cinder_moth::DUST;
    for _ in 0..300 {
        let next = EnemyKind::CinderMoth.next_move(prev, &ctx(), &mut rng);
        assert!(
            !(prev == crate::enemy::cinder_moth::DUST && next == crate::enemy::cinder_moth::DUST)
        );
        prev = next;
    }
}

#[test]
fn the_pilgrim_chants_once_then_strikes() {
    let mut rng = rng(1);
    let first = EnemyKind::HollowPilgrim.first_move(&mut rng);
    assert_eq!(first, crate::enemy::hollow_pilgrim::CHANT);
    for _ in 0..20 {
        let next = EnemyKind::HollowPilgrim.next_move(first, &ctx(), &mut rng);
        assert_eq!(next, crate::enemy::hollow_pilgrim::STRIKE);
    }
}

#[test]
fn a_rat_that_already_holds_a_card_does_not_steal_again() {
    let mut rng = rng(2);
    let holding = AiCtx {
        holding: true,
        ..ctx()
    };
    for _ in 0..200 {
        let mv =
            EnemyKind::GutterRat.next_move(crate::enemy::gutter_rat::NIBBLE, &holding, &mut rng);
        assert_eq!(mv, crate::enemy::gutter_rat::NIBBLE);
    }
    // Empty-handed, it does steal sometimes.
    let steals = (0..200)
        .filter(|_| {
            EnemyKind::GutterRat.next_move(crate::enemy::gutter_rat::NIBBLE, &ctx(), &mut rng)
                == crate::enemy::gutter_rat::STEAL_MOVE
        })
        .count();
    assert!(steals > 30, "{steals}");
}

#[test]
fn the_warden_alternates_guard_and_smash() {
    let mut rng = rng(1);
    let mut mv = EnemyKind::DrownedWarden.first_move(&mut rng);
    assert_eq!(mv, crate::enemy::drowned_warden::GUARD);
    for i in 0..10 {
        mv = EnemyKind::DrownedWarden.next_move(mv, &ctx(), &mut rng);
        let expected = if i % 2 == 0 {
            crate::enemy::drowned_warden::SMASH
        } else {
            crate::enemy::drowned_warden::GUARD
        };
        assert_eq!(mv, expected);
    }
}

#[test]
fn mother_mire_crushes_on_every_fourth_turn() {
    let mut rng = rng(3);
    let mut mv = EnemyKind::MotherMire.first_move(&mut rng);
    let mut c = ctx();
    for turn in 1..=24u32 {
        // `turns` is how many moves she has made, including `mv`.
        c.turns = turn;
        let was = mv;
        mv = EnemyKind::MotherMire.next_move(was, &c, &mut rng);
        let move_number = turn + 1;
        assert_eq!(
            mv == crate::enemy::mother_mire::CRUSH,
            move_number % 4 == 0,
            "move {move_number} was {mv:?}"
        );
    }
}

#[test]
fn mother_mire_only_summons_when_there_is_room() {
    let mut rng = rng(3);
    for turn in [1u32, 2, 4, 5, 6, 9] {
        let full = AiCtx {
            turns: turn,
            free_slots: 0,
            ..ctx()
        };
        for _ in 0..50 {
            let mv =
                EnemyKind::MotherMire.next_move(crate::enemy::mother_mire::LASH, &full, &mut rng);
            assert_ne!(mv, crate::enemy::mother_mire::SUMMON);
        }
    }
    // With room and in phase 1 she does.
    let room = AiCtx {
        turns: 1,
        free_slots: 1,
        ..ctx()
    };
    assert_eq!(
        EnemyKind::MotherMire.next_move(crate::enemy::mother_mire::LASH, &room, &mut rng),
        crate::enemy::mother_mire::SUMMON
    );
}

#[test]
fn mother_mire_changes_her_pattern_as_she_is_worn_down() {
    let mut rng = rng(6);
    let mut hits = |hp: i32| -> Vec<EnemyMove> {
        let c = AiCtx {
            turns: 1,
            hp,
            max_hp: 120,
            free_slots: 0,
            ..ctx()
        };
        let mut mv = crate::enemy::mother_mire::LASH;
        let mut seen = Vec::new();
        for _ in 0..12 {
            mv = EnemyKind::MotherMire.next_move(mv, &c, &mut rng);
            seen.push(mv);
        }
        seen
    };
    assert!(
        !hits(110).contains(&crate::enemy::mother_mire::FRENZY),
        "phase 1"
    );
    assert!(
        hits(70).contains(&crate::enemy::mother_mire::FRENZY),
        "phase 2"
    );
    assert!(
        hits(20).contains(&crate::enemy::mother_mire::FRENZY),
        "phase 3"
    );
}

#[test]
fn phases_split_at_two_thirds_and_one_third() {
    assert_eq!(phase_for(120, 120), 1);
    assert_eq!(phase_for(81, 120), 1);
    assert_eq!(phase_for(80, 120), 2);
    assert_eq!(phase_for(41, 120), 2);
    assert_eq!(phase_for(40, 120), 3);
    assert_eq!(phase_for(1, 120), 3);
    assert_eq!(phase_for(0, 0), 1);
}

/// Recorded from the old `enemy_home` and `enemy_tier` in the library view, one row per
/// enemy: (enemy, the ancient whose act it is met in, its room tier).
#[test]
fn home_and_tier_of_every_enemy() {
    use crate::ancient::Ancient;
    use crate::rewards::RoomKind;
    let table = [
        (EnemyKind::MireLeech, Ancient::Lamplighter, RoomKind::Normal),
        (EnemyKind::BogWisp, Ancient::Lamplighter, RoomKind::Normal),
        (EnemyKind::RotHound, Ancient::Lamplighter, RoomKind::Normal),
        (
            EnemyKind::LanternToad,
            Ancient::Lamplighter,
            RoomKind::Normal,
        ),
        (
            EnemyKind::CinderMoth,
            Ancient::Lamplighter,
            RoomKind::Normal,
        ),
        (
            EnemyKind::HollowPilgrim,
            Ancient::Lamplighter,
            RoomKind::Normal,
        ),
        (
            EnemyKind::SporeCluster,
            Ancient::Lamplighter,
            RoomKind::Normal,
        ),
        (EnemyKind::Sporeling, Ancient::Lamplighter, RoomKind::Normal),
        (EnemyKind::GutterRat, Ancient::Lamplighter, RoomKind::Normal),
        (
            EnemyKind::DrownedWarden,
            Ancient::Lamplighter,
            RoomKind::Elite,
        ),
        (EnemyKind::TwinBell, Ancient::Lamplighter, RoomKind::Elite),
        (EnemyKind::MotherMire, Ancient::Lamplighter, RoomKind::Boss),
        (
            EnemyKind::MarshCrawler,
            Ancient::Lamplighter,
            RoomKind::Normal,
        ),
        (
            EnemyKind::CandleWraith,
            Ancient::Lamplighter,
            RoomKind::Normal,
        ),
        (
            EnemyKind::TallowBrute,
            Ancient::Lamplighter,
            RoomKind::Normal,
        ),
        (EnemyKind::MireMidge, Ancient::Lamplighter, RoomKind::Normal),
        (EnemyKind::HexedStag, Ancient::Lamplighter, RoomKind::Elite),
        (
            EnemyKind::GraveDigger,
            Ancient::Gravewarden,
            RoomKind::Normal,
        ),
        (
            EnemyKind::ShroudWidow,
            Ancient::Gravewarden,
            RoomKind::Normal,
        ),
        (
            EnemyKind::CairnCrawler,
            Ancient::Gravewarden,
            RoomKind::Normal,
        ),
        (
            EnemyKind::WakeMourner,
            Ancient::Gravewarden,
            RoomKind::Normal,
        ),
        (
            EnemyKind::OssuaryKnight,
            Ancient::Gravewarden,
            RoomKind::Elite,
        ),
        (EnemyKind::Mortsafe, Ancient::Gravewarden, RoomKind::Elite),
        (EnemyKind::ReedShade, Ancient::Lamplighter, RoomKind::Normal),
        (EnemyKind::GlassGolem, Ancient::Ashweather, RoomKind::Normal),
        (EnemyKind::Pallbearer, Ancient::Gravewarden, RoomKind::Elite),
        (EnemyKind::Sexton, Ancient::Gravewarden, RoomKind::Boss),
        (EnemyKind::SootSprite, Ancient::Ashweather, RoomKind::Normal),
        (EnemyKind::HailWisp, Ancient::Ashweather, RoomKind::Normal),
        (
            EnemyKind::CinderHound,
            Ancient::Ashweather,
            RoomKind::Normal,
        ),
        (EnemyKind::AshWretch, Ancient::Ashweather, RoomKind::Normal),
        (EnemyKind::Thunderhead, Ancient::Ashweather, RoomKind::Elite),
        (
            EnemyKind::CinderColossus,
            Ancient::Ashweather,
            RoomKind::Elite,
        ),
        (EnemyKind::AshenTempest, Ancient::Ashweather, RoomKind::Boss),
        (EnemyKind::Lampwright, Ancient::Lamplighter, RoomKind::Boss),
        (
            EnemyKind::BarrowCrow,
            Ancient::Gravewarden,
            RoomKind::Normal,
        ),
        (
            EnemyKind::GravelGhoul,
            Ancient::Gravewarden,
            RoomKind::Normal,
        ),
        (EnemyKind::TombWight, Ancient::Gravewarden, RoomKind::Normal),
        (
            EnemyKind::CoffinMimic,
            Ancient::Gravewarden,
            RoomKind::Normal,
        ),
        (EnemyKind::BonePiper, Ancient::Gravewarden, RoomKind::Normal),
        (
            EnemyKind::WindingSheet,
            Ancient::Gravewarden,
            RoomKind::Normal,
        ),
        (
            EnemyKind::HollowPenitent,
            Ancient::Gravewarden,
            RoomKind::Normal,
        ),
        (EnemyKind::Reliquary, Ancient::Gravewarden, RoomKind::Elite),
        (EnemyKind::CairnKing, Ancient::Gravewarden, RoomKind::Boss),
        (EnemyKind::EmberImp, Ancient::Ashweather, RoomKind::Normal),
        (EnemyKind::SlagBeetle, Ancient::Ashweather, RoomKind::Normal),
        (
            EnemyKind::GaleHarrier,
            Ancient::Ashweather,
            RoomKind::Normal,
        ),
        (EnemyKind::SootHag, Ancient::Ashweather, RoomKind::Normal),
        (
            EnemyKind::CharredZealot,
            Ancient::Ashweather,
            RoomKind::Normal,
        ),
        (EnemyKind::StaticWisp, Ancient::Ashweather, RoomKind::Normal),
        (EnemyKind::SmokeDrake, Ancient::Ashweather, RoomKind::Normal),
        (
            EnemyKind::ObsidianSentinel,
            Ancient::Ashweather,
            RoomKind::Elite,
        ),
        (EnemyKind::SlagTitan, Ancient::Ashweather, RoomKind::Boss),
    ];
    assert_eq!(table.len(), EnemyKind::ALL.len());
    for (kind, home, tier) in table {
        assert_eq!(kind.home(), home, "{kind:?} home");
        assert_eq!(kind.tier(), tier, "{kind:?} tier");
    }
    let listed: Vec<EnemyKind> = table.iter().map(|row| row.0).collect();
    assert_eq!(listed, EnemyKind::ALL.to_vec());
}

/// How many variants the enum has besides the test-only probes. Update with `ordinal`.
const VARIANT_COUNT: usize = 53;

/// Position of `id` among the real variants. The match is exhaustive, so the compiler
/// asks for an arm when a variant is added; add it to `ALL` too.
fn ordinal(id: EnemyKind) -> Option<usize> {
    match id {
        EnemyKind::MireLeech => Some(0),
        EnemyKind::BogWisp => Some(1),
        EnemyKind::RotHound => Some(2),
        EnemyKind::LanternToad => Some(3),
        EnemyKind::CinderMoth => Some(4),
        EnemyKind::HollowPilgrim => Some(5),
        EnemyKind::SporeCluster => Some(6),
        EnemyKind::Sporeling => Some(7),
        EnemyKind::GutterRat => Some(8),
        EnemyKind::DrownedWarden => Some(9),
        EnemyKind::TwinBell => Some(10),
        EnemyKind::MotherMire => Some(11),
        EnemyKind::MarshCrawler => Some(12),
        EnemyKind::CandleWraith => Some(13),
        EnemyKind::TallowBrute => Some(14),
        EnemyKind::MireMidge => Some(15),
        EnemyKind::HexedStag => Some(16),
        EnemyKind::GraveDigger => Some(17),
        EnemyKind::ShroudWidow => Some(18),
        EnemyKind::CairnCrawler => Some(19),
        EnemyKind::WakeMourner => Some(20),
        EnemyKind::OssuaryKnight => Some(21),
        EnemyKind::Mortsafe => Some(22),
        EnemyKind::ReedShade => Some(23),
        EnemyKind::GlassGolem => Some(24),
        EnemyKind::Pallbearer => Some(25),
        EnemyKind::Sexton => Some(26),
        EnemyKind::SootSprite => Some(27),
        EnemyKind::HailWisp => Some(28),
        EnemyKind::CinderHound => Some(29),
        EnemyKind::AshWretch => Some(30),
        EnemyKind::Thunderhead => Some(31),
        EnemyKind::CinderColossus => Some(32),
        EnemyKind::AshenTempest => Some(33),
        EnemyKind::Lampwright => Some(34),
        EnemyKind::BarrowCrow => Some(35),
        EnemyKind::GravelGhoul => Some(36),
        EnemyKind::TombWight => Some(37),
        EnemyKind::CoffinMimic => Some(38),
        EnemyKind::BonePiper => Some(39),
        EnemyKind::WindingSheet => Some(40),
        EnemyKind::HollowPenitent => Some(41),
        EnemyKind::Reliquary => Some(42),
        EnemyKind::CairnKing => Some(43),
        EnemyKind::EmberImp => Some(44),
        EnemyKind::SlagBeetle => Some(45),
        EnemyKind::GaleHarrier => Some(46),
        EnemyKind::SootHag => Some(47),
        EnemyKind::CharredZealot => Some(48),
        EnemyKind::StaticWisp => Some(49),
        EnemyKind::SmokeDrake => Some(50),
        EnemyKind::ObsidianSentinel => Some(51),
        EnemyKind::SlagTitan => Some(52),
    }
}

#[test]
fn every_variant_is_in_all_once() {
    assert_eq!(
        EnemyKind::ALL.len(),
        VARIANT_COUNT,
        "ALL and the variants differ in number"
    );
    let mut seen: Vec<usize> = EnemyKind::ALL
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
