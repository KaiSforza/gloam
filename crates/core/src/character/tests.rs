use super::*;
use crate::relic::Rarity;

#[test]
fn characters_have_their_own_energy() {
    assert_eq!(Character::Haunter.base_energy(), 3);
    assert_eq!(Character::Keeper.base_energy(), 2);
}

#[test]
fn every_character_starts_with_its_own_twelve_cards_and_relic() {
    for ch in Character::ALL {
        assert_eq!(ch.spec().id(), ch);
        let deck = ch.starter_deck();
        assert_eq!(deck.len(), 12, "{ch:?}");
        assert!(deck.iter().all(|c| c.character() == Some(ch)), "{ch:?}");
        let relic = ch.starter_relic();
        assert_eq!(relic.rarity(), Rarity::Starter, "{ch:?}");
        assert_eq!(relic.character(), Some(ch), "{ch:?}");
        assert!(ch.art().iter().any(|l| !l.trim().is_empty()), "{ch:?}");
        assert!(!ch.name().is_empty() && !ch.tagline().is_empty());
    }
}

#[test]
fn the_art_is_labelled_cell_for_cell_tall_and_not_too_wide() {
    for ch in Character::ALL {
        let (art, parts) = (ch.art(), ch.art_parts());
        assert_eq!(art.len(), parts.len(), "{ch:?}");
        assert!(art.len() == 18, "{ch:?} is {} tall", art.len());
        let mut eyes = 0;
        for (y, (a, p)) in art.iter().zip(parts).enumerate() {
            assert_eq!(a.chars().count(), p.chars().count(), "{ch:?} row {y}");
            assert!(a.chars().count() <= 22, "{ch:?} row {y} is too wide");
            for (x, (c, l)) in a.chars().zip(p.chars()).enumerate() {
                assert_eq!(c == ' ', l == ' ', "{ch:?} ({x},{y}): {c:?} vs {l:?}");
                assert_eq!(c == '◉', l == 'E', "{ch:?} ({x},{y}): {c:?} vs {l:?}");
                eyes += (c == '◉') as usize;
            }
        }
        assert!(eyes >= 1, "{ch:?} has no eyes");
    }
}

#[test]
fn every_pose_is_labelled_cell_for_cell_and_has_eyes() {
    for ch in Character::ALL {
        for pose in Pose::ALL {
            let f = ch.frame(pose);
            let who = format!("{ch:?} {pose:?}");
            assert_eq!(f.art.len(), POSE_ROWS, "{who}");
            assert_eq!(f.parts.len(), POSE_ROWS, "{who}");
            assert!(f.art.iter().any(|l| !l.trim().is_empty()), "{who} is blank");
            let mut eyes = 0;
            for (y, (a, p)) in f.art.iter().zip(&f.parts).enumerate() {
                assert_eq!(a.chars().count(), p.chars().count(), "{who} row {y}");
                // The combat panel is 30 wide and a pose may reach 8 past it.
                assert!(a.chars().count() <= 32, "{who} row {y} is too wide");
                for (x, (c, l)) in a.chars().zip(p.chars()).enumerate() {
                    assert_eq!(c == ' ', l == ' ', "{who} ({x},{y}): {c:?} vs {l:?}");
                    if c == '◉' {
                        assert_eq!(l, 'E', "{who} ({x},{y})");
                    }
                    if l == 'E' {
                        assert!(matches!(c, '◉' | '×' | '─'), "{who} ({x},{y}): {c:?}");
                        eyes += 1;
                    }
                }
            }
            assert!(eyes >= 1, "{who} has no eyes");
        }
    }
}

#[test]
fn the_normal_pose_is_the_portrait() {
    for ch in Character::ALL {
        assert_eq!(ch.art(), &ch.frame(Pose::Normal).art[..], "{ch:?}");
        assert_eq!(ch.art_parts(), &ch.frame(Pose::Normal).parts[..], "{ch:?}");
        assert!(ch.poses().width() >= ch.art().iter().map(|r| r.chars().count()).max().unwrap());
    }
}

#[test]
fn the_haunter_has_two_horns_and_a_short_muzzle() {
    let art = Character::Haunter.art();
    let parts = Character::Haunter.art_parts();
    // Two horns side by side in the top rows.
    let horns: Vec<usize> = parts[0].match_indices('N').map(|(i, _)| i).collect();
    assert_eq!(horns.len(), 4, "two horns, each two cells wide: {horns:?}");
    assert!(horns[2] - horns[1] > 1, "a gap between the horns");
    let eye = art
        .iter()
        .find_map(|r| r.chars().position(|c| c == '◉'))
        .unwrap();
    let reach = parts
        .iter()
        .filter_map(|p| p.rfind('F'))
        .max()
        .expect("the head has a face");
    assert!(
        ((eye + 3)..=(eye + 5)).contains(&reach),
        "muzzle ends {reach}, eye is at {eye}"
    );
}
