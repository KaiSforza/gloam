use super::*;
use crate::ancient::Ancient;
use crate::encounter::EncounterId;
use crate::map::Map;
use crate::run::{Room, Run, RunMode};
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
    for (i, s) in PLAN.iter().enumerate() {
        assert_eq!(m.node(i).kind, s.kind);
    }
}

#[test]
fn a_quick_run_builds_the_quick_map() {
    let r = quick_run();
    assert_eq!(r.mode, RunMode::Quick);
    assert_eq!(r.map, Map::quick());
}

#[test]
fn quick_fights_use_the_plans_acts() {
    let mut r = quick_run();
    for seed in 0..5 {
        r.fights = seed;
        for floor in [0, 1] {
            let enc = fight_at(&mut r, floor);
            assert!(
                EncounterId::easy(Ancient::for_act(1)).contains(&enc),
                "{floor}: {enc:?}"
            );
        }
        let enc = fight_at(&mut r, 3);
        assert!(EncounterId::normals(Ancient::for_act(2)).contains(&enc));
        let enc = fight_at(&mut r, 4);
        assert!(EncounterId::elites(Ancient::for_act(2)).contains(&enc));
    }
    let enc = fight_at(&mut r, 7);
    let mut rng = r.seed.stream_n(Stream::Encounters, 90_000 + BOSS_ACT);
    assert_eq!(
        enc,
        EncounterId::roll_boss(Ancient::for_act(BOSS_ACT), &mut rng)
    );
    assert_eq!(r.act_boss(), enc);
}

#[test]
fn an_old_run_without_a_mode_loads_as_normal() {
    let r = Run::new("K7QM-X2PA".parse().unwrap());
    let mut value = serde_json::to_value(&r).unwrap();
    assert!(value.as_object_mut().unwrap().remove("mode").is_some());
    let back: Run = serde_json::from_value(value).unwrap();
    assert_eq!(back.mode, RunMode::Normal);
}
