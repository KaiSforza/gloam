use super::*;

#[test]
fn no_filter_shows_everything() {
    assert_eq!(RelicView::default().apply(), RelicId::ALL.to_vec());
    assert_eq!(EnemyView::default().apply(), EnemyKind::ALL.to_vec());
}

#[test]
fn relics_filter_by_rarity_character_and_ancient() {
    let mut v = RelicView::default();
    v.cycle(0);
    v.cycle(0);
    assert_eq!(v.rarity, Some(Rarity::Common));
    assert!(v.apply().iter().all(|r| r.rarity() == Rarity::Common));
    v.rarity = Some(Rarity::Ancient);
    assert_eq!(v.apply().len(), 26);
    v.ancient = Some(Ancient::Gravewarden);
    let got = v.apply();
    assert_eq!(got.len(), 10);
    assert!(got.contains(&RelicId::BloodiedBanner));
    assert!(
        got.iter()
            .all(|r| Ancient::of_relic(*r) == Some(Ancient::Gravewarden))
    );
    // "For" keeps what the character can get, theirs and everyone's.
    let keeper = RelicView {
        who: Some(Character::Keeper),
        ..RelicView::default()
    }
    .apply();
    assert!(keeper.contains(&RelicId::SootLens) && !keeper.contains(&RelicId::PaleWick));
    assert!(keeper.contains(&RelicId::AdderFang));
}

#[test]
fn cycling_goes_through_every_value_and_back_to_all() {
    let mut v = RelicView::default();
    for _ in 0..RARITIES.len() {
        v.cycle(0);
        assert!(v.rarity.is_some());
    }
    v.cycle(0);
    assert_eq!(v.rarity, None);
    let mut e = EnemyView::default();
    for _ in 0..Ancient::ALL.len() {
        e.cycle(0);
    }
    e.cycle(0);
    assert_eq!(e.ancient, None);
}

#[test]
fn every_enemy_has_a_place_and_a_tier() {
    for a in Ancient::ALL {
        let here = EnemyView {
            ancient: Some(a),
            ..EnemyView::default()
        }
        .apply();
        assert!(here.len() >= 5, "{a:?}");
    }
    let total: usize = Ancient::ALL
        .into_iter()
        .map(|a| {
            EnemyView {
                ancient: Some(a),
                ..EnemyView::default()
            }
            .apply()
            .len()
        })
        .sum();
    assert_eq!(total, EnemyKind::ALL.len());
    assert_eq!(enemy_tier(EnemyKind::MotherMire), RoomKind::Boss);
    assert_eq!(enemy_tier(EnemyKind::Sexton), RoomKind::Boss);
    assert_eq!(enemy_tier(EnemyKind::AshenTempest), RoomKind::Boss);
    assert_eq!(enemy_tier(EnemyKind::MireLeech), RoomKind::Normal);
    assert_eq!(enemy_tier(EnemyKind::TwinBell), RoomKind::Elite);
    assert_eq!(enemy_home(EnemyKind::Sporeling), Ancient::Lamplighter);
    assert_eq!(enemy_home(EnemyKind::Pallbearer), Ancient::Gravewarden);
    assert_eq!(enemy_home(EnemyKind::Thunderhead), Ancient::Ashweather);
}

#[test]
fn each_place_has_a_full_cast() {
    for a in Ancient::ALL {
        let count = |t: RoomKind| {
            EnemyView {
                ancient: Some(a),
                tier: Some(t),
                ..EnemyView::default()
            }
            .apply()
            .len()
        };
        // The Spore Cluster's Sporeling is one of the Mire's.
        assert!((10..=13).contains(&count(RoomKind::Normal)), "{a:?}");
        assert_eq!(count(RoomKind::Elite), 3, "{a:?}");
        assert_eq!(count(RoomKind::Boss), 2, "{a:?}");
    }
}

#[test]
fn enemies_sort_by_name_and_hp() {
    let by_name = EnemyView {
        sort: EnemySort::Name,
        ..EnemyView::default()
    }
    .apply();
    let mut names: Vec<_> = by_name.iter().map(|k| k.name()).collect();
    let sorted = {
        let mut n = names.clone();
        n.sort();
        n
    };
    assert_eq!(names, sorted);
    names.clear();
    let by_hp = EnemyView {
        sort: EnemySort::Hp,
        ..EnemyView::default()
    }
    .apply();
    assert!(
        by_hp
            .windows(2)
            .all(|w| w[0].hp_range().1 <= w[1].hp_range().1)
    );
}
