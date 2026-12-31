//! Pin: choosing the cards to keep as the turn ends.

use super::*;
use crate::card::haunter_starter_deck;

const LEECH: EnemyKind = EnemyKind::MireLeech;

fn seed() -> Seed {
    "K7QM-X2PA".parse().unwrap()
}

/// One sturdy Leech that does nothing, and exactly these cards in hand, with `pin` stacks.
fn fight(hand: &[CardId], pin: i32) -> Combat {
    let mut c = Combat::new(seed(), 0, &haunter_starter_deck(), 80, 80, &[LEECH]);
    c.enemies[0].hp = 100;
    c.enemies[0].max_hp = 100;
    c.enemies[0].intent = crate::enemy::bog_wisp::FLICKER;
    c.hand = hand
        .iter()
        .enumerate()
        .map(|(i, &id)| Card {
            uid: 1000 + i as u32,
            id,
            upgraded: false,
        })
        .collect();
    if pin != 0 {
        c.player.statuses.add(Status::Pin, pin);
    }
    c.take_events();
    c
}

fn keep(c: &mut Combat, hand_index: usize) -> Result<Vec<Event>, ActionError> {
    c.apply(Action::Keep { hand_index })
}

fn uid(i: u32) -> u32 {
    1000 + i
}

fn in_hand(c: &Combat, uid: u32) -> bool {
    c.hand.iter().any(|x| x.uid == uid)
}

#[test]
fn pin_asks_what_to_keep_before_the_hand_is_discarded() {
    let mut c = fight(&[CardId::Cut, CardId::Cut, CardId::Cut], 1);
    let events = c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.phase, Phase::Keeping { max: 1 });
    assert_eq!(c.hand.len(), 3, "nothing has left the hand yet");
    assert!(c.discard.is_empty());
    assert_eq!(c.turn, 1, "the turn has not ended");
    assert!(!events.iter().any(|e| matches!(e, Event::EnemyActed { .. })));
    assert_eq!(c.apply(Action::EndTurn), Err(ActionError::WrongPhase));
}

#[test]
fn keeping_nothing_discards_the_whole_hand_as_usual() {
    let mut c = fight(&[CardId::Cut, CardId::Cut, CardId::Cut], 2);
    c.apply(Action::EndTurn).unwrap();
    c.apply(Action::KeepDone).unwrap();
    assert_eq!((c.phase, c.turn), (Phase::PlayerTurn, 2));
    assert_eq!(c.hand.len(), HAND_SIZE as usize, "a fresh hand");
    assert!(c.kept.is_empty());
    assert!((0..3).all(|i| c.discard.iter().any(|x| x.uid == uid(i))));
}

#[test]
fn keeping_one_card_keeps_it_for_the_next_turn() {
    let mut c = fight(&[CardId::Cut, CardId::Shroud, CardId::Cut], 1);
    c.apply(Action::EndTurn).unwrap();
    keep(&mut c, 1).unwrap();
    assert_eq!(c.kept, vec![uid(1)], "marked while asking");
    let events = c.apply(Action::KeepDone).unwrap();
    assert!(in_hand(&c, uid(1)), "the kept card is still there");
    assert!(!in_hand(&c, uid(0)) && !in_hand(&c, uid(2)));
    assert!(c.discard.iter().any(|x| x.uid == uid(0)));
    assert_eq!(
        c.hand.len(),
        1 + HAND_SIZE as usize,
        "kept plus a full draw"
    );
    assert_eq!(c.kept, vec![uid(1)], "marked for the turn that follows");
    assert_eq!(c.turn, 2);
    let kept = c.hand.iter().find(|x| x.uid == uid(1)).unwrap();
    assert!(events.contains(&Event::CardKept { card: *kept }));
}

#[test]
fn the_marks_last_one_turn_only() {
    let mut c = fight(&[CardId::Cut], 1);
    c.apply(Action::EndTurn).unwrap();
    keep(&mut c, 0).unwrap();
    c.apply(Action::KeepDone).unwrap();
    assert_eq!(c.kept, vec![uid(0)]);
    // The next end of turn asks again; the old mark is gone, and keeping nothing lets it go.
    c.apply(Action::EndTurn).unwrap();
    assert!(c.kept.is_empty());
    let events = c.apply(Action::KeepDone).unwrap();
    assert!(c.kept.is_empty());
    assert!(!events.iter().any(|e| matches!(e, Event::CardKept { .. })));
}

#[test]
fn up_to_n_cards_may_be_kept_and_one_more_is_refused() {
    let mut c = fight(&[CardId::Cut, CardId::Cut, CardId::Cut, CardId::Cut], 2);
    c.apply(Action::EndTurn).unwrap();
    keep(&mut c, 0).unwrap();
    keep(&mut c, 3).unwrap();
    assert_eq!(keep(&mut c, 1), Err(ActionError::KeepFull));
    assert_eq!(c.kept, vec![uid(0), uid(3)], "nothing changed");
    // Taking a mark off makes room.
    keep(&mut c, 0).unwrap();
    assert_eq!(c.kept, vec![uid(3)]);
    keep(&mut c, 1).unwrap();
    c.apply(Action::KeepDone).unwrap();
    assert!(in_hand(&c, uid(1)) && in_hand(&c, uid(3)));
    assert!(!in_hand(&c, uid(0)) && !in_hand(&c, uid(2)));
    assert_eq!(c.hand.len(), 2 + HAND_SIZE as usize);
}

#[test]
fn a_bad_card_or_the_wrong_phase_is_refused_and_changes_nothing() {
    let mut c = fight(&[CardId::Cut], 1);
    assert_eq!(
        keep(&mut c, 0),
        Err(ActionError::WrongPhase),
        "not asking yet"
    );
    assert_eq!(c.apply(Action::KeepDone), Err(ActionError::WrongPhase));
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(keep(&mut c, 5), Err(ActionError::BadHandIndex));
    assert_eq!(
        c.apply(Action::PlayCard {
            hand_index: 0,
            target: Some(0)
        }),
        Err(ActionError::WrongPhase)
    );
    assert!(c.kept.is_empty());
    assert_eq!(c.phase, Phase::Keeping { max: 1 });
}

#[test]
fn an_empty_hand_is_not_asked() {
    let mut c = fight(&[], 3);
    c.apply(Action::EndTurn).unwrap();
    assert_eq!((c.phase, c.turn), (Phase::PlayerTurn, 2));
    assert_eq!(c.hand.len(), HAND_SIZE as usize);
}

#[test]
fn without_pin_nothing_is_asked() {
    let mut c = fight(&[CardId::Cut], 0);
    c.apply(Action::EndTurn).unwrap();
    assert_eq!((c.phase, c.turn), (Phase::PlayerTurn, 2));
    assert!(!in_hand(&c, uid(0)));
}

#[test]
fn an_ethereal_card_still_exhausts_even_when_kept() {
    let mut c = fight(&[CardId::FleetingCut, CardId::Cut], 2);
    c.apply(Action::EndTurn).unwrap();
    keep(&mut c, 0).unwrap();
    keep(&mut c, 1).unwrap();
    let events = c.apply(Action::KeepDone).unwrap();
    assert!(c.exhaust.iter().any(|x| x.uid == uid(0)));
    assert!(!in_hand(&c, uid(0)));
    assert!(in_hand(&c, uid(1)));
    assert_eq!(c.kept, vec![uid(1)], "only what stayed is marked");
    assert_eq!(
        events
            .iter()
            .filter(|e| matches!(e, Event::CardKept { .. }))
            .count(),
        1
    );
}

#[test]
fn a_card_that_retains_stays_whether_or_not_it_is_marked() {
    assert!(CardId::Slink.def().retain);
    let mut c = fight(&[CardId::Slink, CardId::Cut], 1);
    c.apply(Action::EndTurn).unwrap();
    c.apply(Action::KeepDone).unwrap();
    assert!(in_hand(&c, uid(0)), "it retains by itself");
    assert!(!in_hand(&c, uid(1)));
    assert!(c.kept.is_empty(), "it was not marked");
}

#[test]
fn pin_stacks_add_up_and_the_card_that_gives_it_works() {
    let mut c = fight(&[CardId::ProbePin, CardId::ProbePin, CardId::Cut], 0);
    play(&mut c, 0);
    assert_eq!(c.player.statuses.get(Status::Pin), 2);
    play(&mut c, 0);
    assert_eq!(c.player.statuses.get(Status::Pin), 4);
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.phase, Phase::Keeping { max: 4 });
}

#[test]
fn pin_lasts_the_whole_fight_through_every_turn() {
    let mut c = fight(&[CardId::Cut], 1);
    for turn in 1..=3 {
        assert_eq!(c.turn, turn);
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.phase, Phase::Keeping { max: 1 }, "turn {turn}");
        c.apply(Action::KeepDone).unwrap();
        assert_eq!(c.player.statuses.get(Status::Pin), 1);
    }
}

#[test]
fn still_water_keeps_all_so_pin_does_not_ask() {
    let mut c = fight(&[CardId::Cut, CardId::Cut, CardId::FleetingCut], 1);
    c.player.statuses.add(Status::StillWater, 1);
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.phase, Phase::PlayerTurn, "nothing to choose");
    assert_eq!(c.turn, 2);
    assert!(
        in_hand(&c, uid(0)) && in_hand(&c, uid(1)),
        "Still Water keeps the hand"
    );
    assert!(c.exhaust.iter().any(|x| x.uid == uid(2)), "ethereal goes");
    assert!(c.discard.is_empty());
    assert!(c.kept.is_empty());
}

#[test]
fn pin_still_asks_when_one_card_would_be_discarded() {
    let mut c = fight(&[CardId::FleetingCut, CardId::Cut], 1);
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.phase, Phase::Keeping { max: 1 });
}

#[test]
fn murk_block_comes_once_after_the_choice_not_before() {
    let mut c = fight(&[CardId::Cut], 1);
    c.player.statuses.add(Status::Murk, 5);
    let asking = c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.player.block, 0, "not yet");
    assert!(
        !asking
            .iter()
            .any(|e| matches!(e, Event::BlockGained { .. }))
    );
    let events = c.apply(Action::KeepDone).unwrap();
    let gained: i32 = events
        .iter()
        .filter_map(|e| match e {
            Event::BlockGained {
                who: Combatant::Player,
                amount,
            } => Some(*amount),
            _ => None,
        })
        .sum();
    assert_eq!(gained, 5);
}

#[test]
fn an_enemy_dying_of_poison_after_the_choice_ends_the_fight_cleanly() {
    let mut c = fight(&[CardId::Cut, CardId::Cut], 1);
    c.enemies[0].hp = 1;
    c.enemies[0].statuses.add(Status::Poison, 3);
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.phase, Phase::Keeping { max: 1 }, "still asked");
    keep(&mut c, 0).unwrap();
    c.apply(Action::KeepDone).unwrap();
    assert_eq!(c.phase, Phase::Won);
    assert!(c.is_over());
}

#[test]
fn a_turn_that_ended_the_fight_is_not_asked() {
    // Burn bites at the end of the turn: with 1 HP it kills you before any question.
    let mut c = fight(&[CardId::Burn, CardId::Cut], 1);
    c.player.hp = 1;
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.phase, Phase::Lost);
    assert_eq!(keep(&mut c, 1), Err(ActionError::WrongPhase));
}

#[test]
fn pin_applied_by_an_effect_asks_at_the_end_of_the_same_turn() {
    let mut c = fight(&[CardId::Cut], 0);
    c.resolve_effect(Effect::Pin(1), &[]);
    assert_eq!(c.player.statuses.get(Status::Pin), 1);
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.phase, Phase::Keeping { max: 1 });
}

#[test]
fn foreseeing_the_enemy_turn_does_not_stop_at_the_question() {
    let mut c = fight(&[CardId::Cut], 1);
    c.enemies[0].intent = crate::enemy::mire_leech::BITE;
    let before = (c.phase, c.hand.clone(), c.kept.clone(), c.player.hp);
    let preview = c.enemy_turn_preview();
    assert!(preview[0].is_some_and(|p| p.hurts), "the bite is foreseen");
    assert_eq!(
        (c.phase, c.hand.clone(), c.kept.clone(), c.player.hp),
        before
    );
}

#[test]
fn the_same_choices_give_the_same_fight_and_a_log_that_plays_back() {
    let play_it = |c: &mut Combat| {
        for _ in 0..3 {
            c.apply(Action::EndTurn).unwrap();
            let Phase::Keeping { .. } = c.phase else {
                panic!("asked")
            };
            keep(c, 0).unwrap();
            keep(c, 0).unwrap();
            keep(c, 1).unwrap();
            c.apply(Action::KeepDone).unwrap();
        }
    };
    let start = fight(&[CardId::Cut, CardId::Shroud, CardId::Cut], 1);
    let (mut a, mut b) = (start.clone(), start.clone());
    play_it(&mut a);
    play_it(&mut b);
    assert_eq!(a.hand, b.hand);
    assert_eq!(a.draw, b.draw);
    assert_eq!(a.discard, b.discard);
    assert_eq!(a.kept, b.kept);
    assert_eq!(a.actions, b.actions);
    assert!(a.actions.contains(&crate::run::Act::KeepDone));
    assert!(
        a.actions
            .contains(&crate::run::Act::Keep(1, CardId::Shroud))
    );

    // Playing the recorded actions back on the start of the fight lands on the same fight.
    let mut again = start;
    for act in a.actions.clone() {
        let action = act.action(&again).unwrap();
        again.apply(action).unwrap();
    }
    assert_eq!(again.hand, a.hand);
    assert_eq!(again.draw, a.draw);
    assert_eq!(again.kept, a.kept);
    assert_eq!(again.player.hp, a.player.hp);
    assert_eq!(again.turn, a.turn);
}

#[test]
fn the_log_refuses_a_mark_on_a_card_that_is_not_there() {
    let c = fight(&[CardId::Cut], 1);
    assert!(crate::run::Act::Keep(0, CardId::Shroud).action(&c).is_err());
    assert!(crate::run::Act::Keep(4, CardId::Cut).action(&c).is_err());
    assert!(crate::run::Act::Keep(0, CardId::Cut).action(&c).is_ok());
}

fn play(c: &mut Combat, hand_index: usize) {
    c.apply(Action::PlayCard {
        hand_index,
        target: None,
    })
    .unwrap();
}
