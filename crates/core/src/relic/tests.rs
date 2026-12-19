use super::*;
use crate::seed::{Seed, Stream};

fn rng() -> Rng {
    Seed::from_bits(3).stream(Stream::Rewards)
}

#[test]
fn offerable_is_neither_starter_nor_boss() {
    for r in RelicId::ALL {
        let expected = !matches!(r.rarity(), Rarity::Starter | Rarity::Boss | Rarity::Ancient);
        assert_eq!(RelicId::OFFERABLE.contains(&r), expected, "{r:?}");
    }
}

#[test]
fn every_id_resolves_to_its_own_distinct_relic() {
    let mut names = std::collections::HashSet::new();
    let mut icons = std::collections::HashSet::new();
    for id in RelicId::ALL {
        assert_eq!(id.def().id(), id);
        assert!(names.insert(id.name()), "{id:?}");
        assert!(icons.insert(id.icon()), "{id:?}");
    }
}

#[test]
fn the_lists_agree_with_the_rarities() {
    let boss: Vec<RelicId> = RelicId::ALL
        .into_iter()
        .filter(|r| r.rarity() == Rarity::Boss)
        .collect();
    assert_eq!(boss, RelicId::BOSS);
    let offerable: Vec<RelicId> = RelicId::ALL
        .into_iter()
        .filter(|r| !matches!(r.rarity(), Rarity::Starter | Rarity::Boss | Rarity::Ancient))
        .collect();
    assert_eq!(offerable, RelicId::OFFERABLE);
}

#[test]
fn starters_and_the_keepers_relics_are_bound_to_a_character() {
    let keepers = [
        RelicId::KeepersLantern,
        RelicId::SootLens,
        RelicId::BottomlessFlask,
        RelicId::WickClippings,
        RelicId::BankedFlame,
        RelicId::AshCrown,
        RelicId::FurnaceDoor,
        RelicId::SmolderingWick,
    ];
    for id in RelicId::ALL {
        let bound = id.rarity() == Rarity::Starter || keepers.contains(&id);
        assert_eq!(id.character().is_some(), bound, "{id:?}");
    }
    assert_eq!(RelicId::PaleWick.character(), Some(Character::Haunter));
    for id in keepers {
        assert_eq!(id.character(), Some(Character::Keeper), "{id:?}");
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
    assert_eq!(RelicId::offerable_for(Character::Haunter).len(), 16);
    assert_eq!(RelicId::offerable_for(Character::Keeper).len(), 21);
    assert_eq!(RelicId::boss_for(Character::Haunter).len(), 5);
    assert_eq!(RelicId::boss_for(Character::Keeper).len(), 7);
    // Everything the Keeper's boss list holds can really come up.
    let mut seen = std::collections::HashSet::new();
    for _ in 0..200 {
        seen.extend(roll_boss_relics(Character::Keeper, &[], &mut rng));
    }
    assert_eq!(seen.len(), 7);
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
        pick_rarity(&[Rarity::Boss, Rarity::Starter], &mut rng),
        None
    );
}

#[test]
fn elite_relic_is_never_starter_boss_or_owned() {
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
            count(Rarity::Boss),
            count(Rarity::Ancient)
        ],
        [2, 9, 8, 4, 7, 18]
    );
    for r in RelicId::BOSS {
        assert_eq!(r.rarity(), Rarity::Boss);
    }
    assert_eq!(RelicId::BOSS.len(), count(Rarity::Boss));
}

#[test]
fn boss_relics_are_distinct_unowned_and_never_run_out_of_order() {
    let mut rng = rng();
    for _ in 0..100 {
        let v = roll_boss_relics(Character::Haunter, &[], &mut rng);
        assert_eq!(v.len(), BOSS_RELIC_CHOICES);
        for (i, r) in v.iter().enumerate() {
            assert!(RelicId::BOSS.contains(r));
            assert!(!v[i + 1..].contains(r));
        }
    }
    let owned = [
        RelicId::ObsidianCrown,
        RelicId::ChaliceOfRot,
        RelicId::TitheChest,
    ];
    let v = roll_boss_relics(Character::Haunter, &owned, &mut rng);
    assert_eq!(v.len(), 2, "only two left");
    assert!(v.iter().all(|r| !owned.contains(r)));
    assert!(roll_boss_relics(Character::Haunter, &RelicId::BOSS, &mut rng).is_empty());
}

#[test]
fn every_relic_has_text() {
    for r in RelicId::ALL {
        assert!(!r.name().is_empty() && !r.description().is_empty());
    }
}
