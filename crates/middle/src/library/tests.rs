use super::*;
use gloam_core::card::CardId;

#[test]
fn no_filter_shows_everything() {
    assert_eq!(RelicFilter::default().apply(), RelicId::ALL.to_vec());
    assert_eq!(EnemyFilter::default().apply(), EnemyKind::ALL.to_vec());
    let cards: Vec<CardRef> = CardId::ALL
        .iter()
        .map(|&id| CardRef {
            id,
            upgraded: false,
            innate: false,
        })
        .collect();
    assert_eq!(CardFilter::default().apply(cards.clone()), cards);
}

#[test]
fn a_box_steps_off_in_out_and_off_again() {
    let mut m = Marks::default();
    assert_eq!(m.get(3), Mark::Off);
    m.cycle(3);
    assert_eq!(m.get(3), Mark::In);
    m.cycle(3);
    assert_eq!(m.get(3), Mark::Out);
    m.cycle(3);
    assert_eq!(m.get(3), Mark::Off);
    assert!(!m.is_active());
}

#[test]
fn ins_are_any_of_and_outs_are_none_of() {
    let mut m = Marks::default();
    assert!(m.allows(0) && m.allows(4));
    m.cycle(1);
    m.cycle(2);
    // Two ins: either stays, the rest go.
    assert!(m.allows(1) && m.allows(2) && !m.allows(0));
    // An out on a third value changes nothing for the others.
    m.cycle(5);
    m.cycle(5);
    assert_eq!(m.get(5), Mark::Out);
    assert!(m.allows(1) && !m.allows(5) && !m.allows(0));
    // Only outs: everything but them stays.
    let mut o = Marks::default();
    o.cycle(0);
    o.cycle(0);
    assert!(!o.allows(0) && o.allows(1) && o.allows(6));
    o.clear();
    assert!(o.allows(0));
}

#[test]
fn relics_filter_by_rarity_belonging_and_ancient() {
    let mut v = RelicFilter::default();
    v.press(0, 1);
    assert!(v.apply().iter().all(|r| r.rarity() == Rarity::Common));
    // Ancient rarity alone, then only those the Gravewarden offers.
    let mut v = RelicFilter::default();
    v.press(0, 4);
    assert_eq!(v.apply().len(), 32);
    v.press(2, 1);
    let got = v.apply();
    assert_eq!(got.len(), 12);
    assert!(got.contains(&RelicId::BloodiedBanner));
    assert!(
        got.iter()
            .all(|r| Ancient::of_relic(*r) == Some(Ancient::Gravewarden))
    );
    // Out on everyone's relics keeps only the characters'.
    let mut v = RelicFilter::default();
    v.press(1, Character::ALL.len());
    v.press(1, Character::ALL.len());
    let own = v.apply();
    assert!(own.iter().all(|r| r.character().is_some()));
    assert!(own.contains(&RelicId::PaleWick));
    // A character's own, by in.
    let mut v = RelicFilter::default();
    v.press(1, 1);
    let keeper = v.apply();
    assert!(keeper.contains(&RelicId::SootLens) && !keeper.contains(&RelicId::PaleWick));
    assert!(
        keeper
            .iter()
            .all(|r| r.character() == Some(Character::ALL[1]))
    );
}

#[test]
fn cards_filter_by_type_rarity_and_character() {
    let all: Vec<CardRef> = CardId::ALL
        .iter()
        .map(|&id| CardRef {
            id,
            upgraded: false,
            innate: false,
        })
        .collect();
    let mut f = CardFilter::default();
    f.press(1, 0);
    let attacks = f.apply(all.clone());
    assert!(!attacks.is_empty() && attacks.iter().all(|c| c.def().kind == KINDS[0]));
    // Attacks, but not the Witch's.
    f.press(3, 2);
    f.press(3, 2);
    let some = f.apply(all.clone());
    assert!(some.len() < attacks.len());
    assert!(
        some.iter()
            .all(|c| c.id.character() != Some(Character::ALL[2]))
    );
    // Clearing puts every box back; the sort stays.
    f.press(0, 1);
    f.clear();
    assert_eq!(f.sort, CardSort::ALL[1]);
    assert!(!f.kind.is_active() && !f.who.is_active());
    assert_eq!(f.apply(all.clone()).len(), all.len());
}

#[test]
fn a_radio_group_has_exactly_one_chosen() {
    let mut f = EnemyFilter::default();
    f.press(0, 2);
    let chosen: Vec<usize> = (0..3).filter(|&i| f.mark(0, i) == Mark::In).collect();
    assert_eq!(chosen, vec![2]);
    assert!(f.groups()[0].radio);
}

#[test]
fn every_item_can_be_reached_in_order() {
    for g in [
        CardFilter::default().groups(),
        RelicFilter::default().groups(),
        EnemyFilter::default().groups(),
    ] {
        let all = items(&g);
        assert_eq!(all.len(), g.iter().map(|x| x.labels.len()).sum::<usize>());
        assert!(g.iter().all(|x| x.labels.len() <= 32));
        assert_eq!(all[0], (0, 0));
    }
}

#[test]
fn every_enemy_has_a_place_and_a_tier() {
    let place = |a| {
        let mut f = EnemyFilter::default();
        f.press(1, index_of(&Ancient::ALL, &a));
        f
    };
    for a in Ancient::ALL {
        assert!(place(a).apply().len() >= 5, "{a:?}");
    }
    let total: usize = Ancient::ALL
        .into_iter()
        .map(|a| place(a).apply().len())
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
            let mut f = EnemyFilter::default();
            f.press(1, index_of(&Ancient::ALL, &a));
            f.press(2, index_of(&TIERS, &t));
            f.apply().len()
        };
        // The Spore Cluster's Sporeling is one of the Mire's.
        assert!((10..=15).contains(&count(RoomKind::Normal)), "{a:?}");
        // Three elites in the Mire and the Ashfall, four in the Barrow (the Mortsafe).
        let elites = if a == Ancient::Gravewarden { 4 } else { 3 };
        assert_eq!(count(RoomKind::Elite), elites, "{a:?}");
        assert_eq!(count(RoomKind::Boss), 2, "{a:?}");
    }
}

#[test]
fn enemies_sort_by_name_and_hp() {
    let mut f = EnemyFilter::default();
    f.press(0, 1);
    let names: Vec<_> = f.apply().iter().map(|k| k.name()).collect();
    let mut sorted = names.clone();
    sorted.sort();
    assert_eq!(names, sorted);
    f.press(0, 2);
    assert!(
        f.apply()
            .windows(2)
            .all(|w| w[0].hp_range().1 <= w[1].hp_range().1)
    );
}

#[test]
fn incense_filter_by_reach_and_owner() {
    assert_eq!(IncenseFilter::default().apply(), IncenseId::ALL.to_vec());
    // Thrown at one enemy.
    let mut f = IncenseFilter::default();
    f.press(0, index_of(&REACHES, &Reach::Enemy));
    let thrown = f.apply();
    assert!(!thrown.is_empty() && thrown.iter().all(|i| i.reach() == Reach::Enemy));
    // The Witch's own: the Kindred and the Seedling. Out: everything but them.
    let witch = Character::ALL
        .iter()
        .position(|c| *c == Character::Witch)
        .unwrap();
    let mut own = IncenseFilter::default();
    own.press(1, witch);
    assert_eq!(own.apply(), vec![IncenseId::Kindred, IncenseId::Seedling]);
    own.press(1, witch);
    let rest = own.apply();
    assert_eq!(rest.len(), IncenseId::ALL.len() - 2);
    assert!(!rest.contains(&IncenseId::Seedling) && !rest.contains(&IncenseId::Kindred));
    // Everyone's, and thrown at one enemy.
    let mut both = IncenseFilter::default();
    both.press(0, index_of(&REACHES, &Reach::Enemy));
    both.press(1, Character::ALL.len());
    assert_eq!(both.apply(), vec![IncenseId::Needle, IncenseId::Hex]);
    both.clear();
    assert_eq!(both.apply().len(), IncenseId::ALL.len());
    // Every reach has a box, and every incense a place in it.
    let groups = IncenseFilter::default().groups();
    assert_eq!(groups[0].labels.len(), REACHES.len());
    assert!(IncenseId::ALL.iter().all(|i| REACHES.contains(&i.reach())));
}

#[test]
fn every_status_and_card_word_is_listed_once_and_sorted_into_a_kind() {
    let all = EffectItem::all();
    // Every status, and every card word that is not also a status.
    assert!(
        Status::ALL
            .iter()
            .all(|s| all.contains(&EffectItem::Status(*s)))
    );
    let words = all
        .iter()
        .filter(|e| matches!(e, EffectItem::Word(_)))
        .count();
    let tied = Keyword::ALL
        .iter()
        .filter(|k| {
            Status::ALL
                .iter()
                .any(|s| Keyword::of_status(*s) == Some(**k))
        })
        .count();
    assert_eq!(words, Keyword::ALL.len() - tied);
    assert_eq!(all.len(), Status::ALL.len() + words);
    for e in &all {
        assert!(!e.name().is_empty() && !e.explain().is_empty(), "{e:?}");
        assert_eq!(all.iter().filter(|o| *o == e).count(), 1, "{e:?}");
    }
    assert_eq!(EffectItem::Status(Status::Weak).kind(), EffectKind::Debuff);
    assert_eq!(
        EffectItem::Status(Status::Strength).kind(),
        EffectKind::Buff
    );
    assert_eq!(
        EffectItem::Status(Status::Murk).kind(),
        EffectKind::PowerCard
    );
    assert_eq!(
        EffectItem::Word(Keyword::Exhaust).kind(),
        EffectKind::CardWord
    );
}

#[test]
fn effects_filter_by_kind() {
    assert_eq!(EffectFilter::default().apply(), EffectItem::all());
    let mut f = EffectFilter::default();
    f.press(0, 1);
    let bad = f.apply();
    assert!(!bad.is_empty() && bad.iter().all(|e| e.kind() == EffectKind::Debuff));
    // Debuffs out: everything else stays.
    f.press(0, 1);
    assert_eq!(f.apply().len(), EffectItem::all().len() - bad.len());
    // Buffs and card words in: either.
    let mut g = EffectFilter::default();
    g.press(0, 0);
    g.press(0, 3);
    assert!(
        g.apply()
            .iter()
            .all(|e| matches!(e.kind(), EffectKind::Buff | EffectKind::CardWord))
    );
}
