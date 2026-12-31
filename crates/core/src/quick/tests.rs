use super::*;
use crate::ancient::Ancient;
use crate::card::{CardId, CardRarity};
use crate::character::Character;
use crate::encounter::EncounterId;
use crate::map::Map;
use crate::run::{Room, Run, RunError, RunMode};
use crate::seed::{Seed, Stream};

fn quick_run() -> Run {
    let mut r = Run::with_mode(
        "K7QM-X2PA".parse().unwrap(),
        crate::character::Character::Haunter,
        RunMode::Quick,
    );
    r.offers.clear();
    r
}

/// Put the run on stop `floor` of the route and start its fight.
fn fight_at(r: &mut Run, floor: usize) -> EncounterId {
    r.position = Some(floor);
    r.room = Some(match r.map.node(floor).kind {
        crate::map::NodeKind::Elite => Room::Elite,
        crate::map::NodeKind::Boss => Room::Boss,
        _ => Room::Fight,
    });
    r.rewards = None;
    r.start_room_combat().unwrap().2
}

#[test]
fn quick_map_is_the_route() {
    use crate::map::NodeKind::*;
    let m = Map::quick();
    let kinds: Vec<_> = m.nodes.iter().map(|n| n.kind).collect();
    assert_eq!(
        kinds,
        vec![Fight, Fight, Shop, Fight, Elite, Treasure, Rest, Boss]
    );
    for (i, n) in m.nodes.iter().enumerate() {
        assert_eq!(n.floor, i);
        if i < 7 {
            assert_eq!(n.next, vec![i + 1]);
        } else {
            assert!(n.next.is_empty());
        }
    }
    assert_eq!(m.floor_count(), 7);
    assert_eq!(m.boss(), 7);
    assert_eq!(m.start_nodes(), vec![0]);
}

#[test]
fn a_normal_map_has_fifteen_floors() {
    let m = Map::generate(&mut Seed::from_bits(1).stream(Stream::Map));
    assert_eq!(m.floor_count(), 15);
}

#[test]
fn the_plan_matches_the_map() {
    let m = Map::quick();
    for (i, k) in PLAN.iter().enumerate() {
        assert_eq!(m.node(i).kind, *k);
    }
}

#[test]
fn a_quick_run_builds_the_quick_map() {
    let r = quick_run();
    assert_eq!(r.mode, RunMode::Quick);
    assert_eq!(r.map, Map::quick());
}

#[test]
fn quick_fights_use_the_acts_pools() {
    let mut r = quick_run();
    for act in 1..=3 {
        let ancient = Ancient::for_act(act);
        assert_eq!(r.ancient, ancient);
        for seed in 0..5 {
            r.fights = seed;
            for floor in [0, 1] {
                let enc = fight_at(&mut r, floor);
                assert!(
                    EncounterId::easy(ancient).contains(&enc),
                    "{act} {floor}: {enc:?}"
                );
            }
            let enc = fight_at(&mut r, 3);
            assert!(
                EncounterId::normals(ancient).contains(&enc),
                "{act}: {enc:?}"
            );
            let enc = fight_at(&mut r, 4);
            assert!(
                EncounterId::elites(ancient).contains(&enc),
                "{act}: {enc:?}"
            );
        }
        let enc = fight_at(&mut r, 7);
        let mut rng = r
            .seed
            .stream_n(Stream::Encounters, crate::seed::keys::ACT_BOSS + act);
        assert_eq!(enc, EncounterId::roll_boss(ancient, &mut rng));
        assert_eq!(r.act_boss(), enc);
        r.act_complete = true;
        r.offers.clear();
        if act < 3 {
            r.next_act().unwrap();
            r.offers.clear();
        }
    }
}

/// Beat the boss of the act the run is in (the run must be on its map).
fn beat_boss(r: &mut Run) {
    r.position = Some(7);
    r.room = Some(Room::Boss);
    let mut c = r
        .start_combat(&[crate::enemy::EnemyKind::MireLeech])
        .unwrap();
    c.phase = crate::combat::Phase::Won;
    r.finish_combat(&c, crate::rewards::RoomKind::Boss);
}

#[test]
fn a_quick_run_has_three_acts_each_with_its_own_boss() {
    let mut r = quick_run();
    r.confirm_pool(&[]).unwrap();
    let mut bosses = Vec::new();
    for act in 1..=3u32 {
        assert_eq!(r.act, act);
        assert_eq!(r.ancient, Ancient::for_act(act));
        assert_eq!(r.map, Map::quick());
        assert_eq!(r.position, None);
        bosses.push(r.act_boss());
        beat_boss(&mut r);
        assert_eq!(r.stats.bosses, act);
        assert!(r.act_complete);
        assert_eq!(r.won, act == 3, "act {act}");
        if act < 3 {
            r.next_act().unwrap();
            assert!(!r.act_complete);
            assert_eq!(r.act, act + 1);
            assert_eq!(r.position, None);
            assert!(r.visited.is_empty());
            assert!(!r.offers.is_empty(), "a fresh ancient");
            r.offers.clear();
            assert_eq!(r.available_nodes(), vec![0]);
        }
    }
    assert!(r.is_finished_victory());
    assert_ne!(bosses[0], bosses[1]);
    assert_ne!(bosses[1], bosses[2]);
}

#[test]
fn each_act_gets_different_shop_offers() {
    let mut r = quick_run();
    r.confirm_pool(&[]).unwrap();
    let mut seen = Vec::new();
    for act in 1..=3 {
        r.position = Some(1);
        r.enter_node(2).unwrap();
        let Some(Room::QuickShop(s)) = r.room.clone() else {
            panic!("no quick shop in act {act}");
        };
        seen.push(s.offers);
        r.act_complete = true;
        r.room = None;
        r.next_act().unwrap();
        r.offers.clear();
    }
    assert_ne!(seen[0], seen[1]);
    assert_ne!(seen[1], seen[2]);
    assert_ne!(seen[0], seen[2]);
}

#[test]
fn the_streams_of_a_quick_stop_differ_per_act() {
    let mut r = quick_run();
    r.confirm_pool(&[]).unwrap();
    let mut chests = Vec::new();
    for _ in 1..=3 {
        r.position = Some(4);
        r.enter_node(5).unwrap();
        chests.push(r.rewards.clone());
        r.act_complete = true;
        r.next_act().unwrap();
        r.offers.clear();
    }
    assert!(
        chests[0] != chests[1] || chests[1] != chests[2],
        "{chests:?}"
    );
}

#[test]
fn the_pool_is_offered_only_at_the_start() {
    let mut r = quick_run();
    assert!(r.pool_pending());
    r.confirm_pool(&[1]).unwrap();
    for _ in 1..=2 {
        r.act_complete = true;
        r.next_act().unwrap();
        assert!(!r.pool_pending());
        assert!(r.quick_pool.is_empty());
        assert_eq!(r.confirm_pool(&[0]), Err(RunError::NoPoolPending));
        r.offers.clear();
        assert_eq!(r.available_nodes(), vec![0]);
    }
}

fn pool_of(character: Character, n: u32) -> Vec<CardId> {
    roll_pool(
        character,
        &mut Seed::from_bits(n as u64).stream(Stream::Rewards),
    )
}

#[test]
fn pool_has_20_distinct_cards_for_each_character() {
    for character in Character::ALL {
        for n in 0..50 {
            let pool = pool_of(character, n);
            assert_eq!(pool.len(), POOL_SIZE);
            let mut sorted = pool.clone();
            sorted.sort_by_key(|c| format!("{c:?}"));
            sorted.dedup();
            assert_eq!(sorted.len(), POOL_SIZE, "{character:?} {n}");
            for c in &pool {
                assert!(
                    matches!(
                        c.rarity(),
                        CardRarity::Common | CardRarity::Uncommon | CardRarity::Rare
                    ),
                    "{c:?}"
                );
            }
        }
    }
}

#[test]
fn the_same_seed_gives_the_same_pool() {
    assert_eq!(pool_of(Character::Witch, 7), pool_of(Character::Witch, 7));
    let a = quick_run();
    let b = quick_run();
    assert_eq!(a.quick_pool, b.quick_pool);
    assert_eq!(a.quick_pool.len(), POOL_SIZE);
}

#[test]
fn a_rarity_with_no_cards_left_falls_back() {
    let mut pools = [
        (CardRarity::Common, Vec::new()),
        (
            CardRarity::Uncommon,
            CardId::of_rarity(CardRarity::Uncommon, Character::Witch),
        ),
        (
            CardRarity::Rare,
            CardId::of_rarity(CardRarity::Rare, Character::Witch),
        ),
    ];
    let mut rng = Seed::from_bits(3).stream(Stream::Rewards);
    let mut n = 0;
    while let Some(c) = pick_card(&mut pools, &mut rng) {
        assert_ne!(c.rarity(), CardRarity::Common);
        n += 1;
    }
    assert!(n >= 10, "{n}");
}

#[test]
fn confirming_adds_the_picked_cards_to_the_deck() {
    let mut r = quick_run();
    assert!(r.pool_pending());
    let want: Vec<_> = [4, 0, 9].iter().map(|&i| r.quick_pool[i]).collect();
    let before = r.deck.len();
    r.confirm_pool(&[4, 0, 9]).unwrap();
    assert_eq!(r.deck.len(), before + 3);
    let added: Vec<_> = r.deck[before..].iter().map(|c| c.id).collect();
    assert_eq!(added, want);
    assert!(!r.pool_pending());
    assert!(r.quick_pool.is_empty());
    assert_eq!(r.confirm_pool(&[]), Err(RunError::NoPoolPending));
}

#[test]
fn confirm_allows_0_to_3_and_refuses_4() {
    let mut r = quick_run();
    assert_eq!(r.confirm_pool(&[0, 1, 2, 3]), Err(RunError::TooManyPicks));
    assert!(r.pool_pending());
    let before = r.deck.len();
    r.confirm_pool(&[]).unwrap();
    assert_eq!(r.deck.len(), before);
    assert!(!r.pool_pending());
}

#[test]
fn confirm_refuses_a_bad_or_repeated_index() {
    let mut r = quick_run();
    assert_eq!(r.confirm_pool(&[20]), Err(RunError::BadChoice));
    assert_eq!(r.confirm_pool(&[1, 1]), Err(RunError::BadChoice));
    assert!(r.pool_pending());
    assert_eq!(r.deck.len(), Character::Haunter.starter_deck().len());
}

#[test]
fn the_map_is_blocked_while_the_pool_is_pending() {
    let mut r = quick_run();
    assert!(r.available_nodes().is_empty());
    assert_eq!(r.enter_node(0), Err(RunError::PoolPending));
    r.confirm_pool(&[]).unwrap();
    assert_eq!(r.available_nodes(), vec![0]);
    assert!(r.enter_node(0).is_ok());
}

#[test]
fn a_normal_run_has_no_pool() {
    let r = Run::new("K7QM-X2PA".parse().unwrap());
    assert!(!r.pool_pending());
}

#[test]
fn an_old_run_without_a_mode_loads_as_normal() {
    let r = Run::new("K7QM-X2PA".parse().unwrap());
    let mut value = serde_json::to_value(&r).unwrap();
    assert!(value.as_object_mut().unwrap().remove("mode").is_some());
    let back: Run = serde_json::from_value(value).unwrap();
    assert_eq!(back.mode, RunMode::Normal);
}

#[test]
fn quick_play_never_offers_gray_relics_or_the_gold_relics() {
    use crate::ancient::{Gain, Tier};
    use crate::relic::RelicId;
    let banned = [
        RelicId::PedlarsCoin,
        RelicId::HagglersLamp,
        RelicId::GraveRobbersHook,
        RelicId::BoneChime,
        RelicId::PressedPosy,
        RelicId::HeirloomLocket,
        RelicId::OilPurse,
        RelicId::MerchantsLamp,
        RelicId::TitheChest,
    ];
    for who in Character::ALL {
        for n in 0..120u64 {
            let mut r = Run::with_mode(Seed::from_bits(n), who, RunMode::Quick);
            for ancient in Ancient::ALL {
                r.ancient = ancient;
                let mut rng = Seed::from_bits(n).stream(Stream::Events);
                let offers = ancient.roll_offers(&r, &mut rng);
                assert_eq!(offers.len(), 3, "{ancient:?} seed {n}: still a full offer");
                for boon in offers {
                    if let Gain::Relic(relic) = boon.gain {
                        assert!(!banned.contains(&relic), "{ancient:?} seed {n}: {relic:?}");
                    }
                }
            }
        }
    }
    // They are all still offered in a normal run: only Quick Play leaves them out.
    let r = Run::new(Seed::from_bits(1));
    for relic in banned {
        let offered = Ancient::ALL.iter().any(|a| {
            [Tier::Gift, Tier::Bargain]
                .into_iter()
                .any(|t| a.pool(t).iter().any(|b| b.gain == Gain::Relic(relic)))
        });
        assert!(offered, "{relic:?} is in a pool");
        assert!(!relic.offered_in_quick_play());
    }
    assert!(r.mode == RunMode::Normal);
}
