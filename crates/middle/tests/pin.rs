//! Pin in the session: the question at the end of the turn, how it is answered and worded.

use gloam_core::card::{Card, CardId, haunter_starter_deck};
use gloam_core::character::Character;
use gloam_core::combat::{Combat, Phase};
use gloam_core::encounter::EncounterId;
use gloam_core::enemy::EnemyKind;
use gloam_core::rewards::RoomKind;
use gloam_core::seed::Seed;
use gloam_core::status::Status;
use gloam_middle::combat_session::{CombatSession, PromptKind};
use gloam_middle::command::{CombatCommand, Command};
use gloam_middle::session::{Answer, Awaiting, Refusal, Session};

fn seed() -> Seed {
    "K7QM-X2PA".parse().unwrap()
}

/// A fight with `pin` stacks and these cards in hand.
fn fight(hand: &[CardId], pin: i32) -> Session {
    let mut c = Combat::with_character(
        Seed::from_bits(1),
        0,
        &haunter_starter_deck(),
        70,
        70,
        &[EnemyKind::MireLeech],
        &[],
        Character::Haunter,
    );
    c.enemies[0].hp = 100;
    c.enemies[0].intent = gloam_core::enemy::bog_wisp::FLICKER;
    c.hand = hand
        .iter()
        .enumerate()
        .map(|(i, &id)| Card {
            uid: 500 + i as u32,
            id,
            upgraded: false,
        })
        .collect();
    c.player.statuses.add(Status::Pin, pin);
    let mut s = Session::new(seed());
    s.start_run();
    s.run.offers.clear();
    s.combat = Some(CombatSession::new(
        c,
        RoomKind::Normal,
        EncounterId::LeechPair,
    ));
    s
}

fn ui(s: &Session) -> &CombatSession {
    s.combat.as_ref().unwrap()
}

fn cmd(s: &mut Session, c: CombatCommand) {
    s.apply(Command::Combat(c));
}

#[test]
fn ending_the_turn_with_pin_asks_what_to_keep() {
    let mut s = fight(&[CardId::Cut, CardId::Shroud], 1);
    assert_eq!(s.awaiting(), None);
    cmd(&mut s, CombatCommand::EndTurn);
    assert_eq!(ui(&s).combat.phase, Phase::Keeping { max: 1 });
    assert_eq!(s.awaiting(), Some(Awaiting::Keep));
    let p = ui(&s).prompt().unwrap();
    assert_eq!(p.kind, PromptKind::Keeping);
    assert_eq!(p.tag, "KEEP");
    assert!(
        p.text.contains("1 card") && p.text.contains("0 of 1"),
        "{}",
        p.text
    );
    assert!(p.text.is_ascii() && p.tag.is_ascii());
}

#[test]
fn playing_a_card_marks_it_and_end_turn_finishes() {
    let mut s = fight(&[CardId::Cut, CardId::Shroud], 1);
    cmd(&mut s, CombatCommand::EndTurn);
    cmd(&mut s, CombatCommand::PlaySelected);
    assert!(ui(&s).is_kept(0), "the selected card is marked");
    assert!(!ui(&s).is_kept(1));
    assert!(ui(&s).prompt().unwrap().text.contains("1 of 1"));
    // One too many is refused in the log, and nothing changes.
    cmd(&mut s, CombatCommand::Play(1));
    assert!(
        ui(&s).log.last().unwrap().starts_with("! "),
        "{:?}",
        ui(&s).log.last()
    );
    assert!(!ui(&s).is_kept(1));
    // Clicking it again unmarks it.
    cmd(&mut s, CombatCommand::Play(0));
    assert!(!ui(&s).is_kept(0));
    cmd(&mut s, CombatCommand::Play(1));
    cmd(&mut s, CombatCommand::EndTurn);
    assert_eq!(ui(&s).combat.phase, Phase::PlayerTurn);
    assert_eq!(ui(&s).combat.turn, 2);
    assert!(
        ui(&s).combat.hand.iter().any(|c| c.uid == 501),
        "Shroud stayed"
    );
    assert!(
        ui(&s).is_kept(
            ui(&s)
                .combat
                .hand
                .iter()
                .position(|c| c.uid == 501)
                .unwrap()
        )
    );
    assert!(
        ui(&s).log.iter().any(|l| l == "You keep Shroud."),
        "{:?}",
        ui(&s).log
    );
}

#[test]
fn a_text_driver_picks_to_mark_and_ends_to_finish() {
    let mut s = fight(&[CardId::Cut, CardId::Shroud], 2);
    cmd(&mut s, CombatCommand::EndTurn);
    // Ordinary commands are refused, the answers are not.
    assert_eq!(
        s.check_prompt(Answer::Other),
        Err(Refusal::Prompt(Awaiting::Keep))
    );
    assert!(s.check_prompt(Answer::Pick).is_ok());
    assert!(s.check_prompt(Answer::End).is_ok());
    assert!(s.check_end().is_ok());
    assert!(s.check_unspent().is_ok(), "the turn is over already");
    assert!(s.check_pick(2).is_ok());
    assert_eq!(
        s.check_pick(3),
        Err(Refusal::NoHandCard { hand: 3, size: 2 })
    );
    s.pick_card_numbered(1);
    s.pick_card_numbered(2);
    assert_eq!(ui(&s).combat.kept.len(), 2);
    cmd(&mut s, CombatCommand::EndTurn);
    assert_eq!(s.awaiting(), None);
    assert_eq!(ui(&s).combat.turn, 2);
}

#[test]
fn an_unasked_end_turn_and_pick_are_as_they_were() {
    let mut s = fight(&[CardId::Cut], 0);
    assert_eq!(s.check_pick(1), Err(Refusal::NothingToPick));
    assert!(s.check_prompt(Answer::End).is_ok());
    cmd(&mut s, CombatCommand::EndTurn);
    assert_eq!(ui(&s).combat.turn, 2);
}

#[test]
fn the_fight_as_text_says_what_is_marked_and_what_to_do() {
    let mut s = fight(&[CardId::Cut, CardId::Shroud], 1);
    let text = |s: &Session| {
        let ui = ui(s);
        gloam_middle::play_text::combat_text(&ui.combat, "Test", |i| ui.card_segments(i)).join("\n")
    };
    cmd(&mut s, CombatCommand::EndTurn);
    cmd(&mut s, CombatCommand::Play(1));
    let asking = text(&s);
    assert!(asking.contains("marked to keep"), "{asking}");
    assert!(
        asking.contains("Keep up to 1 card(s)") && asking.contains("pick H"),
        "{asking}"
    );
    cmd(&mut s, CombatCommand::EndTurn);
    assert!(text(&s).contains("pinned"), "{}", text(&s));
}

#[test]
fn pin_is_explained_and_its_words_are_plain_ascii() {
    assert_eq!(Status::Pin.name(), "Pin");
    for n in [1, 2, 5] {
        let d = Status::Pin.describe(n);
        assert!(d.is_ascii() && d.contains("keep"), "{d}");
    }
    assert!(Status::Pin.explain().is_ascii());
}

#[test]
fn leaving_the_spoils_drops_the_debt_line() {
    use gloam_core::run::DebtPaid;
    let mut s = fight(&[CardId::Cut], 0);
    s.debt_paid = Some(DebtPaid {
        from_reward: 5,
        from_purse: 0,
        forgiven: 0,
    });
    s.leave_rewards();
    assert_eq!(s.debt_paid, None, "a later spoils screen must not show it");
    s.debt_paid = Some(DebtPaid {
        from_reward: 5,
        from_purse: 0,
        forgiven: 0,
    });
    s.start_run();
    assert_eq!(s.debt_paid, None);
}
