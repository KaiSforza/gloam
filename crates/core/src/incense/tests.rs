use super::*;
use crate::seed::Seed;

#[test]
fn every_incense_has_a_name_and_a_text() {
    for id in IncenseId::ALL {
        assert!(
            !id.name().is_empty() && !id.description().is_empty(),
            "{id:?}"
        );
    }
}

#[test]
fn the_texts_carry_the_numbers_the_fights_use() {
    let numbers: [(IncenseId, &[i32]); 14] = [
        (IncenseId::Stone, &[STONE_BLOCK]),
        (IncenseId::Fervor, &[FERVOR_STRENGTH]),
        (IncenseId::Life, &[LIFE_HEAL_PERCENT]),
        (IncenseId::Bloody, &[BLOODY_DAMAGE]),
        (IncenseId::Talon, &[3]),
        (IncenseId::Mantle, &[3]),
        (IncenseId::Sigil, &[3]),
        (IncenseId::Grace, &[GRACE_DEXTERITY]),
        (IncenseId::Kindred, &[KINDRED_HEAL]),
        (
            IncenseId::Wildfire,
            &[WILDFIRE_ENEMY_DAMAGE, WILDFIRE_OWN_DAMAGE],
        ),
        (IncenseId::Needle, &[NEEDLE_DAMAGE]),
        (IncenseId::Venom, &[VENOM_POISON]),
        (IncenseId::Hex, &[HEX_STACKS]),
        (IncenseId::Seedling, &[SEEDLING_GROWTH]),
    ];
    for (id, wanted) in numbers {
        let found: Vec<i32> = id
            .description()
            .split(|c: char| !c.is_ascii_digit())
            .filter_map(|w| w.parse().ok())
            .collect();
        for n in wanted {
            assert!(found.contains(n), "{id:?} says {found:?}, not {n}");
        }
    }
}

#[test]
fn what_is_aimed_at_one_thing_is_thrown_and_the_rest_burned() {
    for id in IncenseId::ALL {
        let thrown = matches!(id.reach(), Reach::Enemy | Reach::Ally);
        assert_eq!(id.reach().is_thrown(), thrown, "{id:?}");
        assert_eq!(id.verb(), if thrown { "Throw" } else { "Burn" });
        assert!(id.description().starts_with(id.verb()), "{id:?}");
    }
}

#[test]
fn every_kind_of_reach_is_in_use() {
    for reach in [
        Reach::Yourself,
        Reach::AllEnemies,
        Reach::AllAllies,
        Reach::AllUnits,
        Reach::Enemy,
        Reach::Ally,
    ] {
        assert!(
            IncenseId::ALL.iter().any(|i| i.reach() == reach),
            "{reach:?}"
        );
    }
}

#[test]
fn the_seedling_is_only_the_witchs() {
    assert!(IncenseId::offerable_for(Character::Witch).contains(&IncenseId::Seedling));
    assert!(!IncenseId::offerable_for(Character::Haunter).contains(&IncenseId::Seedling));
    assert!(!IncenseId::offerable_for(Character::Keeper).contains(&IncenseId::Seedling));
    assert_eq!(IncenseId::offerable_for(Character::Haunter).len(), 11);
}

#[test]
fn rolling_follows_the_seed_and_never_gives_another_characters_incense() {
    let mut a = Seed::from_bits(4).stream(crate::seed::Stream::Rewards);
    let mut b = Seed::from_bits(4).stream(crate::seed::Stream::Rewards);
    for _ in 0..50 {
        let x = IncenseId::roll(Character::Keeper, &mut a);
        assert_eq!(x, IncenseId::roll(Character::Keeper, &mut b));
        assert_ne!(x, IncenseId::Seedling);
    }
}

#[test]
fn the_likelier_incense_come_up_more_often() {
    let mut rng = Seed::from_bits(9).stream(crate::seed::Stream::Rewards);
    let (mut stone, mut crate_) = (0, 0);
    for _ in 0..4000 {
        match IncenseId::roll(Character::Haunter, &mut rng) {
            IncenseId::Stone => stone += 1,
            IncenseId::Talon => crate_ += 1,
            _ => {}
        }
    }
    assert!(stone > crate_ * 2, "{stone} vs {crate_}");
}

#[test]
fn venom_kindred_and_wildfire_each_belong_to_one_character() {
    for (id, owner) in [
        (IncenseId::Venom, Character::Haunter),
        (IncenseId::Kindred, Character::Witch),
        (IncenseId::Wildfire, Character::Keeper),
    ] {
        for who in Character::ALL {
            assert_eq!(
                IncenseId::offerable_for(who).contains(&id),
                who == owner,
                "{id:?} {who:?}"
            );
        }
    }
}

/// How many variants the enum has besides the test-only probes. Update with `ordinal`.
const VARIANT_COUNT: usize = 14;

/// Position of `id` among the real variants. The match is exhaustive, so the compiler
/// asks for an arm when a variant is added; add it to `ALL` too.
fn ordinal(id: IncenseId) -> Option<usize> {
    match id {
        IncenseId::Stone => Some(0),
        IncenseId::Fervor => Some(1),
        IncenseId::Life => Some(2),
        IncenseId::Bloody => Some(3),
        IncenseId::Talon => Some(4),
        IncenseId::Mantle => Some(5),
        IncenseId::Sigil => Some(6),
        IncenseId::Grace => Some(7),
        IncenseId::Kindred => Some(8),
        IncenseId::Wildfire => Some(9),
        IncenseId::Needle => Some(10),
        IncenseId::Venom => Some(11),
        IncenseId::Hex => Some(12),
        IncenseId::Seedling => Some(13),
    }
}

#[test]
fn every_variant_is_in_all_once() {
    assert_eq!(
        IncenseId::ALL.len(),
        VARIANT_COUNT,
        "ALL and the variants differ in number"
    );
    let mut seen: Vec<usize> = IncenseId::ALL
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
