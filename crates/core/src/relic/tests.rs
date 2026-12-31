use super::*;
use crate::seed::{Seed, Stream};

fn rng() -> Rng {
    Seed::from_bits(3).stream(Stream::Rewards)
}

#[test]
fn offerable_is_neither_starter_nor_ancient() {
    for r in RelicId::ALL {
        let expected = !matches!(r.rarity(), Rarity::Starter | Rarity::Ancient);
        assert_eq!(RelicId::OFFERABLE.contains(&r), expected, "{r:?}");
    }
}

#[test]
fn every_id_resolves_to_its_own_distinct_relic() {
    let mut names = std::collections::HashSet::new();
    for id in RelicId::ALL {
        assert_eq!(id.def().id(), id);
        assert!(names.insert(id.name()), "{id:?}");
    }
}

#[test]
fn the_lists_agree_with_the_rarities() {
    let offerable: Vec<RelicId> = RelicId::ALL
        .into_iter()
        .filter(|r| !matches!(r.rarity(), Rarity::Starter | Rarity::Ancient))
        .collect();
    assert_eq!(offerable, RelicId::OFFERABLE);
}

#[test]
fn character_relics_are_bound_to_their_owner() {
    let keepers = [
        RelicId::KeepersLantern,
        RelicId::SootLens,
        RelicId::BottomlessFlask,
        RelicId::WickClippings,
        RelicId::AshCrown,
        RelicId::FurnaceDoor,
        RelicId::SmolderingWick,
    ];
    let witches = [
        RelicId::TinTerrarium,
        RelicId::DewVial,
        RelicId::CorkWaterer,
        RelicId::CapHook,
        RelicId::RootSpindle,
        RelicId::SporeSieve,
        RelicId::RainCatcher,
        RelicId::AmberGills,
        RelicId::HollowAcorn,
    ];
    for id in RelicId::ALL {
        let bound = id.rarity() == Rarity::Starter
            || keepers.contains(&id)
            || witches.contains(&id)
            || id == RelicId::CinderUrn
            || id == RelicId::AdderFang;
        assert_eq!(id.character().is_some(), bound, "{id:?}");
    }
    assert_eq!(RelicId::PaleWick.character(), Some(Character::Haunter));
    assert_eq!(RelicId::CinderUrn.character(), Some(Character::Haunter));
    assert_eq!(RelicId::AdderFang.character(), Some(Character::Haunter));
    for id in keepers {
        assert_eq!(id.character(), Some(Character::Keeper), "{id:?}");
    }
    for id in witches {
        assert_eq!(id.character(), Some(Character::Witch), "{id:?}");
    }
}

#[test]
fn each_character_is_only_offered_their_own_relics() {
    let mut rng = rng();
    for _ in 0..300 {
        let r = roll_elite_relic(Character::Haunter, &[], &mut rng).unwrap();
        assert_ne!(r.character(), Some(Character::Keeper), "{r:?}");
        let r = roll_elite_relic(Character::Keeper, &[], &mut rng).unwrap();
        assert_eq!(
            r.character().unwrap_or(Character::Keeper),
            Character::Keeper
        );
    }
    assert_eq!(RelicId::offerable_for(Character::Haunter).len(), 34);
    assert_eq!(RelicId::offerable_for(Character::Keeper).len(), 36);
}

#[test]
fn adder_fang_is_offered_to_the_haunter_only() {
    assert_eq!(RelicId::AdderFang.character(), Some(Character::Haunter));
    assert!(RelicId::offerable_for(Character::Haunter).contains(&RelicId::AdderFang));
    for who in [Character::Keeper, Character::Witch] {
        assert!(!RelicId::offerable_for(who).contains(&RelicId::AdderFang));
    }
}

#[test]
fn rarity_weights_hold_up() {
    let all = [Rarity::Common, Rarity::Uncommon, Rarity::Rare];
    let mut rng = rng();
    let mut counts = [0u32; 3];
    for _ in 0..10_000 {
        match pick_rarity(&all, &mut rng).unwrap() {
            Rarity::Common => counts[0] += 1,
            Rarity::Uncommon => counts[1] += 1,
            Rarity::Rare => counts[2] += 1,
            other => panic!("{other:?}"),
        }
    }
    // Expected 5000 / 3300 / 1700; allow generous slack.
    assert!((4700..5300).contains(&counts[0]), "{counts:?}");
    assert!((3000..3600).contains(&counts[1]), "{counts:?}");
    assert!((1450..1950).contains(&counts[2]), "{counts:?}");
}

#[test]
fn absent_rarities_are_never_picked() {
    let mut rng = rng();
    for _ in 0..500 {
        let r = pick_rarity(&[Rarity::Uncommon, Rarity::Rare], &mut rng).unwrap();
        assert_ne!(r, Rarity::Common);
    }
    assert_eq!(pick_rarity(&[], &mut rng), None);
    assert_eq!(
        pick_rarity(&[Rarity::Ancient, Rarity::Starter], &mut rng),
        None
    );
}

#[test]
fn elite_relic_is_never_starter_ancient_or_owned() {
    let mut rng = rng();
    let owned = [RelicId::PaleWick, RelicId::Heartwood];
    for _ in 0..300 {
        let r = roll_elite_relic(Character::Haunter, &owned, &mut rng).unwrap();
        assert!(!owned.contains(&r));
        assert!(RelicId::OFFERABLE.contains(&r));
    }
}

#[test]
fn elite_relic_falls_back_when_a_rarity_is_exhausted() {
    // Own every common relic: only uncommon ones can drop.
    let owned: Vec<RelicId> = RelicId::ALL
        .into_iter()
        .filter(|r| r.rarity() == Rarity::Common)
        .collect();
    let mut rng = rng();
    for _ in 0..100 {
        let r = roll_elite_relic(Character::Haunter, &owned, &mut rng).unwrap();
        assert_ne!(r.rarity(), Rarity::Common);
    }
    // Own the uncommons too: only rares are left.
    let owned: Vec<RelicId> = RelicId::ALL
        .into_iter()
        .filter(|r| matches!(r.rarity(), Rarity::Common | Rarity::Uncommon))
        .collect();
    for _ in 0..100 {
        let r = roll_elite_relic(Character::Haunter, &owned, &mut rng).unwrap();
        assert_eq!(r.rarity(), Rarity::Rare);
    }
}

#[test]
fn elite_relic_none_when_everything_owned() {
    assert_eq!(
        roll_elite_relic(Character::Haunter, &RelicId::ALL, &mut rng()),
        None
    );
}

#[test]
fn the_relic_set_matches_the_design() {
    let count = |r: Rarity| RelicId::ALL.iter().filter(|x| x.rarity() == r).count();
    assert_eq!(
        [
            count(Rarity::Starter),
            count(Rarity::Common),
            count(Rarity::Uncommon),
            count(Rarity::Rare),
            count(Rarity::Ancient)
        ],
        [6, 17, 16, 13, 32]
    );
}

#[test]
fn every_relic_has_text() {
    for r in RelicId::ALL {
        assert!(!r.name().is_empty() && !r.description().is_empty());
    }
}

#[test]
fn a_price_is_the_end_of_the_description_and_only_priced_relics_have_one() {
    for id in RelicId::ALL {
        let def = id.def();
        assert_eq!(
            def.drawback().is_some(),
            def.drawback_text().is_some(),
            "{id:?}"
        );
        let (what, price) = id.split_description();
        match price {
            Some(p) => {
                assert!(id.description().ends_with(p), "{id:?}");
                assert!(!what.is_empty() && !what.ends_with(' '), "{id:?}: {what:?}");
                assert_eq!(format!("{what} {p}"), id.description(), "{id:?}");
            }
            None => assert_eq!(what, id.description()),
        }
    }
}

/// The text and the script are written apart, so check that every number a script uses is
/// in the relic's text: the text can't say 3 while the script does 4.
#[test]
fn a_relics_text_has_every_number_its_script_uses() {
    use super::Trigger::*;
    use crate::effect::Script;
    let moments = [
        CombatStart,
        TurnStart(1),
        TurnStart(2),
        TurnEnd,
        Exhaust,
        Shuffle,
        EnemyDeath,
        MushPlanted,
        MushKilled,
    ];
    let mut scripted = 0;
    for id in RelicId::ALL {
        let relic = id.def();
        let text = relic.description();
        let words: Vec<&str> = text
            .split(|c: char| !c.is_ascii_digit())
            .filter(|w| !w.is_empty())
            .collect();
        for when in moments {
            let mut script = Script::default();
            relic.script(when, &mut script);
            if script.is_empty() {
                continue;
            }
            scripted += 1;
            let effects = format!("{:?}", script.into_effects());
            for number in effects
                .split(|c: char| !c.is_ascii_digit())
                .filter(|w| !w.is_empty())
            {
                // "a" and "an" are a 1 in words.
                assert!(
                    number == "1" || words.contains(&number),
                    "{id:?} does {number} on {when:?} but its text is: {text}"
                );
            }
        }
    }
    assert!(scripted > 20, "{scripted}");
}

/// How many variants the enum has besides the test-only probes. Update with `ordinal`.
const VARIANT_COUNT: usize = 84;

/// Position of `id` among the real variants. The match is exhaustive, so the compiler
/// asks for an arm when a variant is added; add it to `ALL` too.
fn ordinal(id: RelicId) -> Option<usize> {
    match id {
        RelicId::PaleWick => Some(0),
        RelicId::KeepersLantern => Some(1),
        RelicId::RustedSpur => Some(2),
        RelicId::MourningVeil => Some(3),
        RelicId::AdderFang => Some(4),
        RelicId::MarrowBead => Some(5),
        RelicId::Heartwood => Some(6),
        RelicId::QuietBell => Some(7),
        RelicId::WhetstoneChip => Some(8),
        RelicId::CutpursesGlove => Some(9),
        RelicId::WidowsComb => Some(10),
        RelicId::StillwaterPearl => Some(11),
        RelicId::ObsidianCrown => Some(12),
        RelicId::BloodiedBanner => Some(13),
        RelicId::OverfullSatchel => Some(14),
        RelicId::ChaliceOfRot => Some(15),
        RelicId::SootLens => Some(16),
        RelicId::BottomlessFlask => Some(17),
        RelicId::WickClippings => Some(18),
        RelicId::BankedFlame => Some(19),
        RelicId::AshCrown => Some(20),
        RelicId::FurnaceDoor => Some(21),
        RelicId::TinCandle => Some(22),
        RelicId::GildedTooth => Some(23),
        RelicId::EmberLocket => Some(24),
        RelicId::GraveSalt => Some(25),
        RelicId::OpeningSpark => Some(26),
        RelicId::WayfarersWhistle => Some(27),
        RelicId::SmolderingWick => Some(28),
        RelicId::TitheChest => Some(29),
        RelicId::OrrinsTaper => Some(30),
        RelicId::OilPurse => Some(31),
        RelicId::BrazierCoal => Some(32),
        RelicId::BurningWick => Some(33),
        RelicId::WardensKeyring => Some(34),
        RelicId::BarrowDust => Some(35),
        RelicId::SextonsSpade => Some(36),
        RelicId::BloodLedger => Some(37),
        RelicId::MendersAsh => Some(38),
        RelicId::Weatherglass => Some(39),
        RelicId::RainCharm => Some(40),
        RelicId::AshfallHourglass => Some(41),
        RelicId::BeaconLens => Some(42),
        RelicId::MerchantsLamp => Some(43),
        RelicId::GraveWax => Some(44),
        RelicId::ReapersTally => Some(45),
        RelicId::Hailstone => Some(46),
        RelicId::Fogbank => Some(47),
        RelicId::TinTerrarium => Some(48),
        RelicId::DewVial => Some(49),
        RelicId::CorkWaterer => Some(50),
        RelicId::CapHook => Some(51),
        RelicId::RootSpindle => Some(52),
        RelicId::SporeSieve => Some(53),
        RelicId::RainCatcher => Some(54),
        RelicId::AmberGills => Some(55),
        RelicId::HollowAcorn => Some(56),
        RelicId::PedlarsCoin => Some(57),
        RelicId::HagglersLamp => Some(58),
        RelicId::GraveRobbersHook => Some(59),
        RelicId::BoneChime => Some(60),
        RelicId::PressedPosy => Some(61),
        RelicId::HeirloomLocket => Some(62),
        RelicId::PewterRod => Some(63),
        RelicId::SaggingPlate => Some(64),
        RelicId::CinderUrn => Some(65),
        RelicId::AshLedger => Some(66),
        RelicId::MortuaryBell => Some(67),
        RelicId::BankedEmber => Some(68),
        RelicId::TallyStick => Some(69),
        RelicId::LuckyFolio => Some(70),
        RelicId::ChimeOfChance => Some(71),
        RelicId::DustMote => Some(72),
        RelicId::AnvilTooth => Some(73),
        RelicId::ProspectorsLens => Some(74),
        RelicId::MasonsChisel => Some(75),
        RelicId::SmithsAnvil => Some(76),
        RelicId::HearthTongs => Some(77),
        RelicId::ThriftyScribe => Some(78),
        RelicId::WideLoom => Some(79),
        RelicId::Crucible => Some(80),
        RelicId::WaxenWick => Some(81),
        RelicId::BeaconLantern => Some(82),
        RelicId::DarkCave => Some(83),
        RelicId::ProbeLantern | RelicId::ProbeCandle | RelicId::ProbeAsh => None,
    }
}

#[test]
fn every_variant_is_in_all_once() {
    assert_eq!(
        RelicId::ALL.len(),
        VARIANT_COUNT,
        "ALL and the variants differ in number"
    );
    let mut seen: Vec<usize> = RelicId::ALL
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

#[test]
fn offerable_is_in_all_once() {
    for (i, id) in RelicId::OFFERABLE.iter().enumerate() {
        assert!(RelicId::ALL.contains(id), "{id:?} is not in ALL");
        assert!(
            !RelicId::OFFERABLE[..i].contains(id),
            "{id:?} is listed twice"
        );
    }
}
