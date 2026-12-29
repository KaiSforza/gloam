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
