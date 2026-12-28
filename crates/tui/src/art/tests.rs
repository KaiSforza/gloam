use super::{ICON_W, boss_icon, card, enemy, enemy_icon};
use crate::widgets::CARD_W;
use gloam_core::ancient::Ancient;
use gloam_core::card::CardId;
use gloam_core::encounter::EncounterId;
use gloam_core::enemy::EnemyKind;
use gloam_core::rewards::RoomKind;

#[test]
fn every_card_has_art_that_fits_the_face() {
    for id in CardId::ALL {
        let art = card(id);
        assert!(
            art.iter().any(|l| !l.trim().is_empty()),
            "{id:?} has no art"
        );
        for line in art {
            assert!(
                line.chars().count() <= (CARD_W - 2) as usize,
                "{id:?}: {line}"
            );
        }
    }
}

/// The tables match the art the cards carried before it left the core crate.
#[test]
fn card_art_matches_the_recorded_copy() {
    let golden = include_str!("../../tests/golden/card_art.txt");
    let mut lines = golden.lines();
    let mut seen = 0;
    while let Some(name) = lines.next() {
        let id = CardId::ALL
            .into_iter()
            .find(|id| format!("{id:?}") == name)
            .unwrap_or_else(|| panic!("recorded card {name} is gone"));
        let want: Vec<String> = (0..5).map(|_| lines.next().unwrap().to_string()).collect();
        let got: Vec<String> = card(id).iter().map(|r| format!("{r:?}")).collect();
        assert_eq!(got, want, "{id:?}");
        seen += 1;
    }
    assert_eq!(seen, CardId::ALL.len(), "every card is recorded");
}

#[test]
fn every_enemy_has_art() {
    for k in EnemyKind::ALL {
        assert!(
            enemy(k).iter().any(|l| !l.trim().is_empty()),
            "{k:?} has no art"
        );
    }
}

#[test]
fn bosses_are_drawn_taller_than_seven_rows() {
    for a in Ancient::ALL {
        for b in EncounterId::bosses(a) {
            let boss = b.enemies();
            let mid = boss[boss.len() / 2];
            assert!(enemy(mid).len() > 7, "{mid:?}");
        }
    }
}

#[test]
fn only_boss_encounters_have_a_map_icon_and_the_two_of_an_act_differ() {
    for e in EncounterId::ALL {
        assert_eq!(boss_icon(e).is_some(), e.tier() == RoomKind::Boss, "{e:?}");
    }
    for a in Ancient::ALL {
        let [one, two] = EncounterId::bosses(a) else {
            panic!("{a:?} has two bosses")
        };
        assert_ne!(boss_icon(*one), boss_icon(*two), "{a:?}");
    }
}

#[test]
fn map_icons_are_one_row_of_matching_cells() {
    for k in EnemyKind::ALL {
        if let Some((cells, paint)) = enemy_icon(k) {
            assert_eq!(cells.chars().count(), ICON_W, "{k:?}");
            assert_eq!(paint.chars().count(), ICON_W, "{k:?}");
        }
    }
}

/// The tables match the art and icons the enemies carried before they left the core
/// crate.
#[test]
fn enemy_art_matches_the_recorded_copy() {
    let golden = include_str!("../../tests/golden/enemy_art.txt");
    let mut lines = golden.lines().peekable();
    let mut seen = 0;
    while let Some(name) = lines.next() {
        if let Some(rest) = name.strip_prefix("boss ") {
            let (enc, want) = rest.split_once(' ').unwrap();
            let id = EncounterId::ALL
                .into_iter()
                .find(|id| format!("{id:?}") == enc)
                .unwrap_or_else(|| panic!("recorded encounter {enc} is gone"));
            assert_eq!(format!("{:?}", boss_icon(id)), want, "{id:?}");
            continue;
        }
        let kind = EnemyKind::ALL
            .into_iter()
            .find(|k| format!("{k:?}") == name)
            .unwrap_or_else(|| panic!("recorded enemy {name} is gone"));
        let icon = lines.next().unwrap().strip_prefix("icon ").unwrap();
        assert_eq!(format!("{:?}", enemy_icon(kind)), icon, "{kind:?}");
        let n: usize = lines
            .next()
            .unwrap()
            .strip_prefix("rows ")
            .unwrap()
            .parse()
            .unwrap();
        let want: Vec<String> = (0..n).map(|_| lines.next().unwrap().to_string()).collect();
        let got: Vec<String> = enemy(kind).iter().map(|r| format!("{r:?}")).collect();
        assert_eq!(got, want, "{kind:?}");
        seen += 1;
    }
    assert_eq!(seen, EnemyKind::ALL.len(), "every enemy is recorded");
}
