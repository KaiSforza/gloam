//! A recorded run can be played back from its seed to the same run.

use super::*;
use crate::combat::Action;

/// A bot that plays a whole run through the rules entry points, with small deterministic
/// habits (which choice it takes depends on the step), so many parts of the log get used.
pub(super) fn bot(seed: Seed, character: Character, mode: RunMode, careful: bool) -> Run {
    bot_with(seed, character, mode, careful, 0)
}

/// [`bot`], with `hp` more HP than the character has, from the very start (a replay must give
/// the same head start).
pub(super) fn bot_with(
    seed: Seed,
    character: Character,
    mode: RunMode,
    careful: bool,
    hp: i32,
) -> Run {
    let mut r = Run::with_mode(seed, character, mode);
    r.hp += hp;
    r.max_hp += hp;
    for step in 0..6000usize {
        // Every state a played run passes through is one a save may be read back from.
        r.validate()
            .unwrap_or_else(|e| panic!("step {step}, act {}: {e}", r.act));
        if r.dead || r.is_finished_victory() {
            break;
        }
        if r.pool_pending() {
            r.confirm_pool(&[0, 2, 4]).unwrap();
            continue;
        }
        if !r.offers.is_empty() {
            let n = r.offers.len();
            let ok = (0..n)
                .map(|i| (i + step) % n)
                .any(|i| r.choose_boon(i).is_ok());
            assert!(ok, "no boon can be taken");
            continue;
        }
        if r.innate_pending > 0 {
            let i = (0..r.deck.len()).find(|&i| r.choose_innate(i).is_ok());
            assert!(i.is_some());
            continue;
        }
        if r.rewards.is_some() {
            take_rewards(&mut r, step);
            continue;
        }
        match r.room.clone() {
            Some(Room::Fight) | Some(Room::Elite) | Some(Room::Boss) => fight(&mut r, careful),
            Some(Room::Rest) => {
                if step % 3 == 0 {
                    let i = (0..r.deck.len()).find(|&i| r.rest_upgrade(i).is_ok());
                    if i.is_none() {
                        let _ = r.rest_heal();
                    }
                } else {
                    let _ = r.rest_heal();
                }
                let _ = r.leave_room();
                if step % 5 == 0 {
                    let _ = r.return_to_room();
                    let _ = r.leave_room();
                }
            }
            Some(Room::Shop(_)) => {
                for _ in 0..2 {
                    let _ = r.buy_removal(step % r.deck.len());
                    let _ = r.buy_card(0);
                    let _ = r.buy_relic(0);
                    let _ = r.buy_incense(0);
                    let _ = r.buy_gray(0);
                }
                let _ = r.leave_room();
            }
            Some(Room::QuickShop(_)) => {
                for i in 0..4 {
                    let _ = r.take_offer(i, Some(0));
                    if r.rewards.is_some() {
                        take_rewards(&mut r, step);
                    }
                }
                let _ = r.leave_room();
            }
            Some(Room::Event(e)) => {
                if e.result.is_none() {
                    let n = r.event_options().len();
                    let done = (0..n).map(|i| (i + step) % n).any(|o| {
                        r.event_choose(o).is_ok()
                            || (0..r.deck.len()).any(|c| r.event_pick(o, c).is_ok())
                    });
                    assert!(done, "no event option can be taken");
                } else {
                    r.leave_event().unwrap();
                }
            }
            None => {
                if r.act_complete {
                    r.next_act().unwrap();
                    continue;
                }
                let nodes = r.available_nodes();
                assert!(!nodes.is_empty(), "stuck on the map");
                r.enter_node(nodes[step % nodes.len()]).unwrap();
            }
        }
    }
    r
}

fn take_rewards(r: &mut Run, step: usize) {
    let _ = r.claim_gold();
    let _ = r.claim_relic();
    let _ = r.claim_incense();
    for _ in 0..3 {
        if r.rewards.as_ref().is_some_and(|w| w.cards.is_some()) {
            match step % 3 {
                0 => {
                    let _ = r.claim_card(step % 3);
                }
                1 => {
                    let _ = r.skip_cards();
                }
                _ => {
                    if r.claim_gold_instead_of_card().is_err() {
                        let _ = r.claim_card(0);
                    }
                }
            }
        }
    }
    if r.rewards.is_some() {
        r.leave_rewards();
    }
}

fn fight(r: &mut Run, careful: bool) {
    let (mut c, kind, _) = r.start_room_combat().unwrap();
    for _ in 0..800 {
        let action = match c.phase {
            Phase::Won | Phase::Lost => break,
            Phase::Discarding { .. } => Action::Discard { hand_index: 0 },
            Phase::Choosing { .. } => Action::ChooseCard { index: 0 },
            Phase::PickingIncense => {
                Action::PickIncense(c.incense.iter().position(|s| s.is_some()).unwrap_or(0))
            }
            Phase::PickingCard { .. } => Action::PickCard(0),
            Phase::Keeping { .. } => Action::KeepDone,
            Phase::PlayerTurn => {
                let target = c.enemies.iter().position(|e| e.is_alive());
                // Block when low and careful, otherwise the first card that can be played.
                let mut order: Vec<usize> = (0..c.hand.len()).collect();
                if careful && c.player.hp * 2 < c.player.max_hp {
                    order.reverse();
                }
                let play = order.into_iter().find_map(|i| {
                    let mut probe = c.clone();
                    let a = Action::PlayCard {
                        hand_index: i,
                        target,
                    };
                    probe.apply(a).ok().map(|_| a)
                });
                let burn = (0..c.incense.len()).find_map(|s| {
                    let mut probe = c.clone();
                    let a = Action::UseIncense { slot: s, target };
                    (c.turn % 2 == 0 && probe.apply(a).is_ok()).then_some(a)
                });
                play.or(burn).unwrap_or(Action::EndTurn)
            }
        };
        if c.apply(action).is_err() {
            // A choice that can't be taken: end the turn, or fall back to the first choice.
            let _ = c.apply(Action::EndTurn);
        }
    }
    r.finish_combat(&c, kind);
}

fn same(a: &Run, b: &Run) {
    assert_eq!(
        serde_json::to_value(a).unwrap(),
        serde_json::to_value(b).unwrap()
    );
}

#[test]
fn a_replayed_run_is_the_run_for_every_character_and_mode() {
    let mut lost = 0;
    for character in Character::ALL {
        for (mode, careful) in [
            (RunMode::Normal, false),
            (RunMode::Normal, true),
            (RunMode::Quick, true),
        ] {
            for n in 1..=6u64 {
                let seed = Seed::from_bits(n * 7919);
                let run = bot(seed, character, mode, careful);
                assert!(run.log_complete, "{character:?} {mode:?} {n}");
                assert!(!run.log.is_empty());
                let again = Run::replay(seed, character, mode, &run.log)
                    .unwrap_or_else(|e| panic!("{character:?} {mode:?} {n}: {e}"));
                same(&run, &again);
                assert_eq!(run.record(10).score, again.record(10).score);
                lost += run.dead as u32;
            }
        }
    }
    assert!(lost > 0, "the test needs lost runs");
}

#[test]
fn a_won_run_replays_too() {
    let mut won = 0;
    for character in Character::ALL {
        for mode in [RunMode::Normal, RunMode::Quick] {
            for n in 1..=3u64 {
                let seed = Seed::from_bits(n * 104_729);
                // A head start of 5000 HP, given again to the replay.
                let run = bot_with(seed, character, mode, true, 5000);
                let mut replayer = Replayer::new(seed, character, mode, &run.log);
                replayer.run.hp += 5000;
                replayer.run.max_hp += 5000;
                while replayer.step().unwrap_or_else(|e| panic!("{e}")).is_some() {}
                same(&run, &replayer.run);
                if run.won {
                    // A whole run's log is some tens of kilobytes at most.
                    let bytes = serde_json::to_string(&run.log).unwrap().len();
                    assert!(bytes < 100_000, "{bytes} bytes");
                    won += 1;
                    assert_eq!(run.stats.bosses, 3);
                    assert!(run.is_finished_victory());
                }
            }
        }
    }
    println!("won {won}");
    assert!(won > 0, "the test needs won runs");
}

#[test]
fn a_log_that_stops_at_a_node_has_started_that_fight_and_only_a_fight() {
    let mut fights = 0;
    let mut others = 0;
    for n in 1..=3u64 {
        let seed = Seed::from_bits(n * 7919);
        let run = bot(seed, Character::Haunter, RunMode::Normal, true);
        for (i, entry) in run.log.iter().enumerate() {
            if !matches!(entry, LogEntry::Node(_)) {
                continue;
            }
            let prefix = &run.log[..=i];
            let mut replayer = Replayer::new(seed, Character::Haunter, RunMode::Normal, prefix);
            while replayer.step().unwrap().is_some() {}
            let fight_open = matches!(
                replayer.run.room,
                Some(Room::Fight | Room::Elite | Room::Boss)
            );
            let stepped = replayer.run.clone();
            let finished = replayer.finish();
            let replayed = Run::replay(seed, Character::Haunter, RunMode::Normal, prefix).unwrap();
            same(&finished, &replayed);
            if fight_open {
                assert_eq!(finished.fights, stepped.fights + 1, "seed {n}, entry {i}");
                fights += 1;
            } else {
                same(&stepped, &finished);
                others += 1;
            }
        }
    }
    assert!(fights > 0 && others > 0, "{fights} fights, {others} others");
}

#[test]
fn a_log_that_stops_at_an_event_fight_has_started_that_fight() {
    use crate::event_room::{EventId, EventRoom};
    let seed = Seed::from_bits(11);
    let in_the_reeds = |r: &mut Run| {
        r.offers.clear();
        r.room = Some(Room::Event(EventRoom {
            id: EventId::LampInTheReeds,
            result: None,
        }));
    };
    // The run as it was played: the option, then the fight started and not yet logged.
    let mut played = Run::new(seed);
    in_the_reeds(&mut played);
    played.event_choose(0).unwrap();
    played.start_room_combat().unwrap();
    // Its log, replayed from the same room.
    let log = [LogEntry::Event(0)];
    let mut replayer = Replayer::new(seed, Character::Haunter, RunMode::Normal, &log);
    in_the_reeds(&mut replayer.run);
    while replayer.step().unwrap().is_some() {}
    let stepped = replayer.run.fights;
    let finished = replayer.finish();
    assert_eq!(finished.fights, stepped + 1);
    assert_eq!(finished.fights, played.fights);
    assert_eq!(finished.room, played.room);
    // An option that starts no fight starts none here.
    let log = [LogEntry::Event(1)];
    let mut replayer = Replayer::new(seed, Character::Haunter, RunMode::Normal, &log);
    in_the_reeds(&mut replayer.run);
    while replayer.step().unwrap().is_some() {}
    let stepped = replayer.run.fights;
    assert_eq!(replayer.finish().fights, stepped);
}

#[test]
fn the_log_survives_a_save_and_an_old_save_has_none() {
    let seed = Seed::from_bits(5);
    let run = bot(seed, Character::Haunter, RunMode::Normal, true);
    let text = serde_json::to_string(&run).unwrap();
    let back: Run = serde_json::from_str(&text).unwrap();
    assert_eq!(back.log, run.log);
    assert!(back.log_complete);
    // A save from before the log: neither field is there.
    let mut value: serde_json::Value = serde_json::from_str(&text).unwrap();
    let object = value.as_object_mut().unwrap();
    assert!(object.remove("log").is_some() && object.remove("log_complete").is_some());
    let old: Run = serde_json::from_value(value).unwrap();
    assert!(old.log.is_empty());
    assert!(!old.replayable(), "an old save can not be replayed");
    assert!(!old.record(0).replayable);
    // It plays on, and what it logs from here is only the rest of the run.
    assert_eq!(old.hp, run.hp);
}

#[test]
fn a_new_run_is_replayable_and_a_fight_not_begun_from_a_room_is_not() {
    let mut r = run();
    assert!(r.replayable() && r.log.is_empty());
    let mut c = r.start_combat(&[EnemyKind::MireLeech]).unwrap();
    c.phase = Phase::Won;
    r.finish_combat(&c, RoomKind::Normal);
    assert!(!r.replayable());
    assert!(matches!(
        r.log.last(),
        Some(LogEntry::Fight { e: None, .. })
    ));
}

fn run() -> Run {
    let mut r = Run::new(Seed::from_bits(11));
    r.offers.clear();
    r
}

#[test]
fn a_replay_stops_at_the_entry_that_is_not_legal() {
    let seed = Seed::from_bits(5);
    let run = bot(seed, Character::Haunter, RunMode::Normal, true);
    let replay = |log: &[LogEntry]| Run::replay(seed, Character::Haunter, RunMode::Normal, log);
    assert!(replay(&run.log).is_ok());
    // Another map node than the one the log reaches from the start.
    let mut bad = run.log.clone();
    let i = bad
        .iter()
        .position(|e| matches!(e, LogEntry::Node(_)))
        .unwrap();
    bad[i] = LogEntry::Node(9999);
    let e = replay(&bad).unwrap_err();
    assert_eq!(e.index, i);
    // A card that is not in the hand.
    let mut bad = run.log.clone();
    let i = bad
        .iter()
        .position(|e| matches!(e, LogEntry::Fight { .. }))
        .unwrap();
    if let LogEntry::Fight { a, .. } = &mut bad[i] {
        let j = a.iter().position(|x| matches!(x, Act::Play(..))).unwrap();
        if let Act::Play(_, c, t) = a[j] {
            a[j] = Act::Play(99, c, t);
        }
    }
    let e = replay(&bad).unwrap_err();
    assert_eq!(e.index, i);
    assert!(e.message.contains("action"), "{e}");
    // A log cut short is a shorter run, and one with an extra decision is refused.
    assert!(replay(&run.log[..run.log.len() / 2]).is_ok());
    let mut more = run.log[..3].to_vec();
    more.push(LogEntry::NextAct);
    assert!(replay(&more).is_err());
}

#[test]
fn the_log_is_in_the_order_things_were_done_and_holds_only_what_was_accepted() {
    let mut r = run();
    // Refused: no room is entered.
    assert!(r.buy_card(0).is_err());
    assert!(r.rest_heal().is_err());
    assert!(r.log.is_empty());
    let start = r.map.start_nodes()[0];
    r.enter_node(start).unwrap();
    assert_eq!(r.log, vec![LogEntry::Node(start)]);
    r.leave_rewards();
    assert_eq!(r.log.len(), 1, "nothing was left to leave");
}

#[test]
fn a_summary_counts_fights_turns_and_cards() {
    let log = vec![
        LogEntry::Node(0),
        LogEntry::Fight {
            k: RoomKind::Normal,
            e: Some(EncounterId::LeechPair),
            a: vec![
                Act::Play(0, CardId::Cut, Some(0)),
                Act::Play(1, CardId::Cut, Some(0)),
                Act::Play(0, CardId::Shroud, None),
                Act::EndTurn,
            ],
            t: 2,
        },
        LogEntry::Fight {
            k: RoomKind::Elite,
            e: None,
            a: vec![Act::Play(0, CardId::Cut, Some(0)), Act::EndTurn],
            t: 1,
        },
    ];
    let s = summarize(&log, 2);
    assert_eq!((s.entries, s.fights, s.turns, s.cards_played), (3, 2, 3, 4));
    assert_eq!(s.top_cards, vec![(CardId::Cut, 3), (CardId::Shroud, 1)]);
    assert_eq!(summarize(&log, 1).top_cards.len(), 1);
    assert_eq!(summarize(&[], 3), LogSummary::default());
}
