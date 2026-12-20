use super::*;

#[test]
fn every_status_resolves_to_its_own_spec_and_glyph() {
    let mut glyphs = std::collections::HashSet::new();
    for s in Status::ALL {
        assert_eq!(s.spec().status(), s);
        // Weak is Strength's gavel and Frail is Dexterity's shield, crossed out.
        assert!(glyphs.insert((s.glyph(), s.broken())), "{s:?}");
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
