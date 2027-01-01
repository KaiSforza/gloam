use super::*;

#[test]
fn every_status_resolves_to_its_own_spec() {
    for s in Status::ALL {
        assert_eq!(s.spec().status(), s);
        assert!(!s.explain().is_empty() && !s.name().is_empty(), "{s:?}");
    }
}

#[test]
fn thorns_text_reads_for_either_owner() {
    let text = Status::Thorns.spec().describe(3);
    assert!(text.contains("3 damage"), "{text}");
    assert!(!text.contains("you take"), "{text}");
}

#[test]
fn add_and_remove_at_zero() {
    let mut s = Statuses::default();
    assert_eq!(s.add(Status::Poison, 3), 3);
    assert_eq!(s.add(Status::Poison, -1), 2);
    assert_eq!(s.add(Status::Poison, -2), 0);
    assert_eq!(s.iter().count(), 0);
}

#[test]
fn powers_are_buffs_that_never_decay() {
    for s in [Status::Miasma, Status::Murk, Status::Fangs, Status::Spite] {
        assert!(s.is_power());
        assert!(!s.is_debuff() && !s.decays(), "{s:?}");
        assert!(s.power_text(2).contains('2'), "{s:?}");
    }
    for s in [
        Status::Strength,
        Status::Dexterity,
        Status::Weak,
        Status::Vulnerable,
        Status::Frail,
        Status::Poison,
    ] {
        assert!(!s.is_power(), "{s:?}");
    }
}

#[test]
fn negative_stacks_are_kept() {
    let mut s = Statuses::default();
    s.add(Status::Strength, -2);
    assert_eq!(s.get(Status::Strength), -2);
}

/// How many variants the enum has besides the test-only probes. Update with `ordinal`.
const VARIANT_COUNT: usize = 36;

/// Position of `id` among the real variants. The match is exhaustive, so the compiler
/// asks for an arm when a variant is added; add it to `ALL` too.
fn ordinal(id: Status) -> Option<usize> {
    match id {
        Status::Strength => Some(0),
        Status::Dexterity => Some(1),
        Status::Energized => Some(2),
        Status::Weak => Some(3),
        Status::Vulnerable => Some(4),
        Status::Frail => Some(5),
        Status::Poison => Some(6),
        Status::Miasma => Some(7),
        Status::Murk => Some(8),
        Status::Fangs => Some(9),
        Status::Spite => Some(10),
        Status::WickTrimmer => Some(11),
        Status::OpenTheFlue => Some(12),
        Status::Thorns => Some(13),
        Status::Ritual => Some(14),
        Status::Stunned => Some(15),
        Status::Ward => Some(16),
        Status::Minion => Some(17),
        Status::Power => Some(18),
        Status::Steadfast => Some(19),
        Status::Tally => Some(20),
        Status::Dawnward => Some(21),
        Status::Bracing => Some(22),
        Status::Soot => Some(23),
        Status::FirstLight => Some(24),
        Status::Ashen => Some(25),
        Status::Spore => Some(26),
        Status::FairyRing => Some(27),
        Status::HedgeOfGills => Some(28),
        Status::DeepRoots => Some(29),
        Status::RingOfRot => Some(30),
        Status::LastStand => Some(31),
        Status::EchoChamber => Some(32),
        Status::StillWater => Some(33),
        Status::Pin => Some(34),
        Status::Debt => Some(35),
        Status::ProbeHush => None,
    }
}

#[test]
fn every_variant_is_in_all_once() {
    assert_eq!(
        Status::ALL.len(),
        VARIANT_COUNT,
        "ALL and the variants differ in number"
    );
    let mut seen: Vec<usize> = Status::ALL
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
fn stacks_saturate_instead_of_overflowing() {
    let mut s = Statuses::default();
    s.add(Status::Strength, i32::MAX);
    assert_eq!(s.add(Status::Strength, 5), i32::MAX);
    assert_eq!(s.get(Status::Strength), i32::MAX);
    let mut s = Statuses::default();
    s.add(Status::Strength, i32::MIN);
    assert_eq!(s.add(Status::Strength, -5), i32::MIN);
}
