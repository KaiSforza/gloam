//! What the run counts for the score bonuses.

use super::*;
use crate::event::Combatant;
use crate::incense::IncenseId as I;
use crate::relic::RelicId;

fn run() -> Run {
    let mut r = Run::new("K7QM-X2PA".parse().unwrap());
    r.offers.clear();
    r.hp = 50;
    r.max_hp = 70;
    r
}

/// A fight against a leech that ends with the player on `hp` after `turn` turns.
fn fight(r: &Run, hp: i32, turn: u32) -> Combat {
    let mut c = Combat::new(r.seed, 0, &r.deck, r.hp, r.max_hp, &[EnemyKind::MireLeech]);
    c.phase = Phase::Won;
    c.player.hp = hp;
    c.turn = turn;
    c
}

fn win(r: &mut Run, kind: RoomKind, hp: i32, turn: u32) {
    let c = fight(r, hp, turn);
    r.room = Some(match kind {
        RoomKind::Normal => Room::Fight,
        RoomKind::Elite => Room::Elite,
        RoomKind::Boss => Room::Boss,
    });
    r.finish_combat(&c, kind);
    r.rewards = None;
}

#[test]
fn a_fight_won_with_no_hp_lost_is_flawless_by_its_kind() {
    let mut r = run();
    win(&mut r, RoomKind::Normal, 50, 9);
    win(&mut r, RoomKind::Normal, 51, 9);
    r.hp = 50;
    win(&mut r, RoomKind::Elite, 50, 9);
    win(&mut r, RoomKind::Boss, 50, 9);
    let s = r.stats;
    assert_eq!((s.clean_fights, s.clean_elites, s.clean_bosses), (2, 1, 1));
}

#[test]
fn losing_one_hp_spoils_a_flawless_fight() {
    let mut r = run();
    win(&mut r, RoomKind::Normal, 49, 9);
    assert_eq!(r.stats.clean_fights, 0);
}

#[test]
fn a_swift_win_is_by_the_third_turn() {
    let mut r = run();
    win(&mut r, RoomKind::Normal, 40, SWIFT_TURNS);
    assert_eq!(r.stats.swift_wins, 1);
    r.hp = 50;
    win(&mut r, RoomKind::Normal, 40, SWIFT_TURNS + 1);
    assert_eq!(r.stats.swift_wins, 1);
}

#[test]
fn a_close_shave_is_a_win_on_a_fifth_of_max_hp_after_losing_some() {
    let mut r = run();
    // 20% of 70 is 14.
    win(&mut r, RoomKind::Normal, 14, 9);
    assert_eq!(r.stats.close_shaves, 1);
    r.hp = 50;
    win(&mut r, RoomKind::Normal, 15, 9);
    assert_eq!(r.stats.close_shaves, 1);
    // Starting low and losing nothing is flawless, not a close shave.
    r.hp = 10;
    win(&mut r, RoomKind::Normal, 10, 9);
    assert_eq!((r.stats.close_shaves, r.stats.clean_fights), (1, 1));
}

#[test]
fn a_lost_fight_earns_no_fight_bonus_but_its_records_stand() {
    let mut r = run();
    let mut c = fight(&r, 0, 1);
    c.phase = Phase::Lost;
    c.best_turn_cards = 6;
    r.finish_combat(&c, RoomKind::Normal);
    let s = r.stats;
    assert_eq!((s.clean_fights, s.swift_wins, s.close_shaves), (0, 0, 0));
    assert_eq!(s.best_turn_cards, 6);
}

#[test]
fn incense_gone_after_a_fight_was_burned() {
    let mut r = run();
    r.incense = [Some(I::Stone), Some(I::Needle), None];
    let mut c = fight(&r, 50, 5);
    c.incense = [None, Some(I::Needle), None];
    r.room = Some(Room::Fight);
    r.finish_combat(&c, RoomKind::Normal);
    assert_eq!(r.stats.incense_used, 1);
    assert_eq!(r.incense, [None, Some(I::Needle), None]);
}

#[test]
fn incense_used_outside_a_fight_counts_too() {
    let mut r = run();
    r.incense[0] = Some(I::Life);
    r.hp = 10;
    assert_eq!(r.use_incense(0), Ok(I::Life));
    assert_eq!(r.stats.incense_used, 1);
}

#[test]
fn the_best_turns_are_kept_across_fights() {
    let mut r = run();
    let mut c = fight(&r, 50, 5);
    (c.best_turn_damage, c.best_turn_cards) = (40, 7);
    r.room = Some(Room::Fight);
    r.finish_combat(&c, RoomKind::Normal);
    let mut c = fight(&r, 50, 5);
    (c.best_turn_damage, c.best_turn_cards) = (25, 9);
    r.room = Some(Room::Fight);
    r.finish_combat(&c, RoomKind::Normal);
    assert_eq!((r.stats.best_turn_damage, r.stats.best_turn_cards), (40, 9));
}

#[test]
fn a_combat_tracks_the_damage_of_a_turn_and_the_cards_played() {
    let r = run();
    let mut c = Combat::new(r.seed, 0, &r.deck, r.hp, r.max_hp, &[EnemyKind::MireLeech]);
    assert_eq!((c.turn_damage, c.best_turn_damage), (0, 0));
    c.hit(Combatant::Enemy(0), 4, true);
    c.hit(Combatant::Enemy(0), 3, true);
    assert_eq!((c.turn_damage, c.best_turn_damage), (7, 7));
    // Damage to you is not damage dealt.
    c.hit(Combatant::Player, 5, true);
    assert_eq!(c.turn_damage, 7);
}

#[test]
fn relics_found_count_once_each_and_not_the_starter() {
    let mut r = run();
    assert_eq!(r.stats.relics_found, 0);
    r.gain_relic(RelicId::MasonsChisel);
    r.gain_relic(RelicId::MasonsChisel);
    r.gain_relic(RelicId::SmithsAnvil);
    assert_eq!(r.stats.relics_found, 2);
}

#[test]
fn the_record_scores_the_bonuses() {
    let mut r = run();
    win(&mut r, RoomKind::Normal, 50, 2);
    let rec = r.record(0);
    let labels: Vec<_> = rec.score.lines.iter().map(|l| l.label).collect();
    assert!(labels.contains(&"Flawless fights"), "{labels:?}");
    assert!(labels.contains(&"Swift victories"), "{labels:?}");
    assert_eq!(rec.entry.score, rec.score.total);
}

#[test]
fn a_save_from_before_the_bonuses_loads_with_them_at_zero() {
    let mut r = run();
    r.stats.rooms = 7;
    r.stats.spent = 40;
    let mut json: serde_json::Value = serde_json::to_value(&r).unwrap();
    let stats = json["stats"].as_object_mut().unwrap();
    for key in [
        "clean_fights",
        "clean_elites",
        "clean_bosses",
        "swift_wins",
        "close_shaves",
        "incense_used",
        "relics_found",
        "pruned",
        "best_turn_damage",
        "best_turn_cards",
    ] {
        assert!(stats.remove(key).is_some(), "{key} is saved");
    }
    let old: Run = serde_json::from_value(json).unwrap();
    assert_eq!((old.stats.rooms, old.stats.spent), (7, 40));
    assert_eq!(
        old.stats,
        RunStats {
            rooms: 7,
            spent: 40,
            ..RunStats::default()
        }
    );
    // Four base rows and the gold line.
    assert_eq!(old.record(0).score.lines.len(), 5);
}
