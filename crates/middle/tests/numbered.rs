//! The commands of a player who names things by the numbers a list shows (hand card 2,
//! enemy 1, incense slot 3, option 4): the refusals they get and what they do. This is the
//! game logic a text driver used to carry; `Session` answers it so every driver agrees.

use gloam_core::card::{Card, CardId};
use gloam_core::combat::Phase;
use gloam_core::incense::IncenseId;
use gloam_core::map::NodeKind;
use gloam_core::run::Room;
use gloam_core::seed::Seed;
use gloam_middle::command::Command;
use gloam_middle::session::{
    AimError, Answer, Awaiting, IncenseAct, IncenseTry, LineName, Outcome, PickWhat, PlayVerb,
    Refusal, Screen, Session,
};

fn on_the_map() -> Session {
    let seed: Seed = "K7QM-X2PA".parse().unwrap();
    let mut s = Session::new(seed);
    s.start_run();
    s.run.offers.clear();
    assert_eq!(s.screen(), Screen::Map);
    s
}

fn in_a_fight() -> Session {
    let mut s = on_the_map();
    let fight = s
        .available_nodes()
        .into_iter()
        .find(|&n| s.run.map.node(n).kind == NodeKind::Fight)
        .expect("the first floor has a fight");
    s.apply(Command::EnterNode(fight));
    assert_eq!(s.screen(), Screen::Combat);
    s
}

fn card(uid: u32, id: CardId) -> Card {
    Card {
        uid,
        id,
        upgraded: false,
    }
}

/// A fight with Sting (aimed, 1 Energy), Shroud (not aimed) and Stand-in costs to spare, and
/// `enemies` enemies alive.
fn fight_with(enemies: usize) -> Session {
    let mut s = in_a_fight();
    let c = &mut s.combat.as_mut().unwrap().combat;
    c.hand = vec![card(900, CardId::Sting), card(901, CardId::Shroud)];
    c.player.energy = 3;
    c.enemies.truncate(1);
    while c.enemies.len() < enemies {
        let again = c.enemies[0].clone();
        c.enemies.push(again);
    }
    s
}

fn targeting(s: &Session) -> bool {
    s.combat.as_ref().unwrap().targeting.is_some()
}

// ---- aiming -------------------------------------------------------------------

#[test]
fn the_target_may_be_left_out_when_one_enemy_is_alive() {
    let mut s = fight_with(1);
    let hp = s.combat.as_ref().unwrap().combat.enemies[0].hp;
    s.play_numbered(1, None).unwrap();
    assert!(!targeting(&s));
    assert!(s.combat.as_ref().unwrap().combat.enemies[0].hp < hp);
}

#[test]
fn several_enemies_need_a_target_and_the_refusal_stops_the_aim() {
    let mut s = fight_with(2);
    let err = s.play_numbered(1, None).unwrap_err();
    assert_eq!(err, AimError::Needed { living: vec![0, 1] });
    assert!(!targeting(&s), "left aiming");
    assert_eq!(s.combat.as_ref().unwrap().combat.hand.len(), 2);
}

#[test]
fn an_enemy_that_is_not_there_is_refused_and_the_aim_is_cancelled() {
    let mut s = fight_with(2);
    for t in [0, 3, 99] {
        let err = s.play_numbered(1, Some(t)).unwrap_err();
        assert_eq!(err, AimError::NotThere { living: vec![0, 1] }, "{t}");
        assert!(!targeting(&s), "{t}");
    }
    // A dead one is not there either; the living one still can be aimed at.
    s.combat.as_mut().unwrap().combat.enemies[0].hp = 0;
    let err = s.play_numbered(1, Some(1)).unwrap_err();
    assert_eq!(err, AimError::NotThere { living: vec![1] });
    s.play_numbered(1, Some(2)).unwrap();
    assert_eq!(s.combat.as_ref().unwrap().combat.hand.len(), 1);
}

#[test]
fn aim_at_says_who_is_aimed_at_and_leaves_the_letting_go_to_the_driver() {
    use gloam_middle::command::CombatCommand;
    let mut s = fight_with(2);
    let hp = s.combat.as_ref().unwrap().combat.enemies[1].hp;
    s.apply(Command::Combat(CombatCommand::Play(0)));
    assert!(targeting(&s));
    assert_eq!(s.aim_at(Some(2)), Ok(Some(1)));
    assert!(targeting(&s), "still waiting for the driver to let go");
    assert_eq!(s.combat.as_ref().unwrap().combat.enemies[1].hp, hp);
    assert_eq!(s.aim_at(None), Err(AimError::Needed { living: vec![0, 1] }));
    assert!(!targeting(&s), "a refusal cancels");
    assert_eq!(s.aim_at(Some(1)), Ok(None), "nothing waits");
    let mut one = fight_with(1);
    one.apply(Command::Combat(CombatCommand::Play(0)));
    assert_eq!(one.aim_at(None), Ok(Some(0)));
}

#[test]
fn aiming_with_nothing_waiting_does_nothing() {
    let mut s = fight_with(2);
    assert!(s.aim(Some(7)).is_ok(), "nothing waits for a target");
    assert!(s.aim(None).is_ok());
}

#[test]
fn playing_what_needs_no_aim_leaves_no_aim_behind() {
    // These are the cases the old text driver guarded by hand; the session already
    // answers them the same way, so nothing is waiting for a target after any of them.
    // Not aimed:
    let mut s = fight_with(2);
    s.play_numbered(2, None).unwrap();
    assert!(!targeting(&s));
    // Too dear:
    let mut s = fight_with(2);
    s.combat.as_mut().unwrap().combat.hand[0] = card(902, CardId::Cut);
    s.combat.as_mut().unwrap().combat.player.energy = 0;
    assert!(!s.combat.as_ref().unwrap().combat.can_play(0));
    s.play_numbered(1, Some(1)).unwrap();
    assert!(!targeting(&s));
    assert_eq!(s.combat.as_ref().unwrap().combat.hand.len(), 2);
    // Discarding:
    let mut s = fight_with(2);
    s.combat.as_mut().unwrap().combat.phase = Phase::Discarding { count: 1 };
    s.play_numbered(1, None).unwrap();
    assert!(!targeting(&s));
    assert_eq!(s.combat.as_ref().unwrap().combat.hand.len(), 1);
}

// ---- what the fight waits for -------------------------------------------------

#[test]
fn a_prompt_refuses_every_command_but_its_answer() {
    let mut s = fight_with(1);
    assert_eq!(s.awaiting(), None);
    assert!(s.check_prompt(Answer::Other).is_ok());

    s.combat.as_mut().unwrap().combat.phase = Phase::Choosing {
        choices: [CardId::Cut, CardId::Cut, CardId::Cut],
    };
    assert_eq!(s.awaiting(), Some(Awaiting::Offer));
    assert_eq!(
        s.check_prompt(Answer::Other),
        Err(Refusal::Prompt(Awaiting::Offer))
    );
    assert_eq!(
        s.check_prompt(Answer::Pick),
        Err(Refusal::Prompt(Awaiting::Offer))
    );
    assert!(s.check_prompt(Answer::Choose).is_ok());

    s.combat.as_mut().unwrap().combat.phase = Phase::PickingIncense;
    assert_eq!(s.awaiting(), Some(Awaiting::Incense));
    assert_eq!(
        s.check_prompt(Answer::Choose),
        Err(Refusal::Prompt(Awaiting::Incense))
    );
    assert!(s.check_prompt(Answer::Pick).is_ok());

    // Outside a fight nothing waits.
    assert_eq!(on_the_map().awaiting(), None);
}

#[test]
fn play_and_discard_are_told_apart_and_ranges_are_checked() {
    let mut s = fight_with(1);
    assert_eq!(
        s.check_play(PlayVerb::Discard, 1),
        Err(Refusal::NothingToDiscard)
    );
    assert!(s.check_play(PlayVerb::Play, 1).is_ok());
    assert_eq!(
        s.check_play(PlayVerb::Play, 0),
        Err(Refusal::NoCardToPlay { hand: 0, size: 2 })
    );
    assert_eq!(
        s.check_play(PlayVerb::Play, 3),
        Err(Refusal::NoCardToPlay { hand: 3, size: 2 })
    );
    s.combat.as_mut().unwrap().combat.phase = Phase::Discarding { count: 1 };
    assert_eq!(
        s.check_play(PlayVerb::Play, 1),
        Err(Refusal::WaitingForDiscard)
    );
    assert!(s.check_play(PlayVerb::Discard, 1).is_ok());
    // Not in a fight.
    assert_eq!(
        on_the_map().check_play(PlayVerb::Play, 1),
        Err(Refusal::NotInFight)
    );
}

#[test]
fn a_finished_fight_takes_continue_and_nothing_else() {
    let mut s = fight_with(1);
    assert_eq!(s.check_continue(), Err(Refusal::FightNotOver));
    assert!(s.check_end().is_ok());
    s.combat.as_mut().unwrap().combat.enemies[0].hp = 0;
    s.apply(Command::Combat(
        gloam_middle::command::CombatCommand::EndTurn,
    ));
    assert!(s.combat.as_ref().unwrap().is_over());
    assert_eq!(s.check_continue(), Ok(()));
    assert_eq!(s.check_end(), Err(Refusal::FightOver));
    assert_eq!(s.check_play(PlayVerb::Play, 1), Err(Refusal::FightOver));
    assert_eq!(on_the_map().check_continue(), Err(Refusal::NotInFight));
    assert_eq!(on_the_map().check_end(), Err(Refusal::NotInFight));
}

#[test]
fn ending_the_turn_with_cards_still_to_play_names_them() {
    let mut s = fight_with(1);
    let Err(Refusal::CardsLeft { cards, energy }) = s.check_unspent() else {
        panic!("Sting costs Energy and can be played");
    };
    assert_eq!(energy, 3);
    assert!(!cards.is_empty(), "{cards:?}");
    assert!(cards.iter().all(|(n, name)| *n >= 1 && !name.is_empty()));
    s.combat.as_mut().unwrap().combat.player.energy = 0;
    assert_eq!(s.check_unspent(), Ok(()));
}

#[test]
fn a_node_is_taken_by_its_number() {
    let s = in_a_fight();
    assert_eq!(s.check_node(1), Err(Refusal::NotOnMap));
    let mut s = on_the_map();
    let count = s.available_nodes().len();
    assert_eq!(s.check_node(0), Err(Refusal::NoSuchNode { count }));
    assert_eq!(s.check_node(count + 1), Err(Refusal::NoSuchNode { count }));
    assert_eq!(s.check_node(1), Ok(()));
    let first = s.available_nodes()[0];
    s.enter_node_numbered(1);
    assert_eq!(s.run.position, Some(first));
    // A number that is not there does nothing.
    let mut s = on_the_map();
    assert!(s.enter_node_numbered(99).is_empty());
    assert_eq!(s.run.position, None);
}

#[test]
fn choose_checks_the_screen_and_the_range() {
    let s = on_the_map();
    assert_eq!(s.check_choose(1), Err(Refusal::ChooseOnMap));
    let mut s = fight_with(1);
    assert_eq!(s.check_choose(1), Err(Refusal::ChooseInFight));
    s.combat.as_mut().unwrap().combat.phase = Phase::Choosing {
        choices: [CardId::Cut, CardId::Cut, CardId::Cut],
    };
    assert_eq!(s.check_choose(0), Err(Refusal::OfferRange));
    assert_eq!(s.check_choose(4), Err(Refusal::OfferRange));
    assert_eq!(s.check_choose(3), Ok(()));
    // Taking one of the offer.
    s.choose_numbered(2);
    assert!(s.combat.as_ref().unwrap().offered().is_none());

    let mut s = Session::new("K7QM-X2PA".parse().unwrap());
    s.start_run();
    let count = s.entries().len();
    assert_eq!(s.check_choose(0), Err(Refusal::NoSuchOption { count }));
    assert_eq!(
        s.check_choose(count + 1),
        Err(Refusal::NoSuchOption { count })
    );
    assert_eq!(s.check_choose(1), Ok(()));
    s.choose_numbered(1);
    assert!(s.run.offers.is_empty(), "the first boon was taken");
}

#[test]
fn pick_says_what_is_asked() {
    let mut s = fight_with(1);
    assert_eq!(s.check_pick(1), Err(Refusal::NothingToPick));
    s.combat.as_mut().unwrap().combat.phase = Phase::PickingCard {
        purpose: gloam_core::combat::PickPurpose::CostCut { amount: 1 },
    };
    assert_eq!(s.check_pick(1), Ok(PickWhat::Card));
    assert_eq!(
        s.check_pick(9),
        Err(Refusal::NoHandCard { hand: 9, size: 2 })
    );
    s.combat.as_mut().unwrap().combat.phase = Phase::PickingIncense;
    s.combat.as_mut().unwrap().combat.incense =
        [Some(IncenseId::Stone), None, Some(IncenseId::Seedling)];
    assert_eq!(s.check_pick(1), Ok(PickWhat::Incense));
    assert_eq!(s.check_pick(2), Err(Refusal::EmptySlot { slot: 2 }));
    assert_eq!(s.check_pick(9), Err(Refusal::SlotRange));
    assert_eq!(
        s.check_pick(3),
        Err(Refusal::AllyPick(IncenseId::Seedling)),
        "Seedling is aimed at Mush"
    );
    assert_eq!(on_the_map().check_pick(1), Err(Refusal::NotInFight));
}

#[test]
fn incense_is_checked_before_it_is_used() {
    use gloam_middle::session::IncenseUse::{Burn, Drop, Throw};
    let mut s = fight_with(1);
    s.combat.as_mut().unwrap().combat.incense =
        [Some(IncenseId::Stone), Some(IncenseId::Needle), None];
    assert_eq!(s.check_incense(1, Burn), Ok(()));
    assert_eq!(
        s.check_incense(1, Throw),
        Err(Refusal::IsBurned(IncenseId::Stone))
    );
    assert_eq!(
        s.check_incense(2, Burn),
        Err(Refusal::IsThrown(IncenseId::Needle))
    );
    assert_eq!(s.check_incense(2, Throw), Ok(()));
    assert_eq!(s.check_incense(0, Burn), Err(Refusal::SlotRange));
    assert_eq!(s.check_incense(4, Drop), Err(Refusal::SlotRange));
    assert_eq!(
        s.check_incense(3, Burn),
        Err(Refusal::EmptySlot { slot: 3 })
    );
    assert_eq!(
        s.check_incense(3, Drop),
        Err(Refusal::EmptySlot { slot: 3 })
    );
    assert_eq!(s.check_incense(1, Drop), Ok(()));
    // Burning needs a fight; dropping does not.
    let mut m = on_the_map();
    m.run.incense = [Some(IncenseId::Stone), None, None];
    assert_eq!(m.check_incense(1, Burn), Err(Refusal::NotInFight));
    assert_eq!(m.check_incense(1, Drop), Ok(()));
    // A fight that is over takes none.
    s.combat.as_mut().unwrap().combat.enemies[0].hp = 0;
    s.apply(Command::Combat(
        gloam_middle::command::CombatCommand::EndTurn,
    ));
    assert_eq!(s.check_incense(1, Burn), Err(Refusal::FightOver));
}

#[test]
fn an_incense_row_is_done_by_what_it_does() {
    let mut s = fight_with(1);
    s.combat.as_mut().unwrap().combat.incense = [
        Some(IncenseId::Stone),
        Some(IncenseId::Needle),
        Some(IncenseId::Hex),
    ];
    // Dropping finds its own row, not the first.
    assert_eq!(s.incense_numbered(3, IncenseAct::Discard), IncenseTry::Done);
    assert_eq!(s.incense_held()[2], None);
    // Using burns the incense.
    let block = s.combat.as_ref().unwrap().combat.player.block;
    assert_eq!(s.incense_numbered(1, IncenseAct::Use), IncenseTry::Done);
    assert!(s.combat.as_ref().unwrap().combat.player.block > block);
    // Throwing waits for its target; a pending aim is cancelled by the next menu.
    assert_eq!(s.incense_numbered(2, IncenseAct::Use), IncenseTry::Done);
    assert!(targeting(&s));
    assert_eq!(s.incense_numbered(1, IncenseAct::Pick), IncenseTry::Missing);
    assert!(!targeting(&s));
    // Not on your turn: refused, with the notice.
    s.combat.as_mut().unwrap().combat.phase = Phase::PickingIncense;
    assert_eq!(
        s.incense_numbered(2, IncenseAct::Discard),
        IncenseTry::Refused
    );
    // Between fights a drop goes to the run.
    let mut m = on_the_map();
    m.run.incense = [None, Some(IncenseId::Hex), None];
    assert_eq!(m.incense_numbered(2, IncenseAct::Discard), IncenseTry::Done);
    assert_eq!(m.run.incense[1], None);
}

#[test]
fn lines_are_found_by_name_and_gray_cards_by_number() {
    // The first screen is the ancient's: no gold or relic line.
    let mut s = Session::new("K7QM-X2PA".parse().unwrap());
    s.start_run();
    assert_eq!(s.named_line(LineName::Gold), None);
    assert_eq!(s.gray_line(1), Err(Refusal::NotInShop));
    // A shop with gray cards, and a way out.
    use gloam_core::card::CardRef;
    use gloam_core::shop::{Shop, ShopItem};
    let mut s = on_the_map();
    let item = |id| ShopItem {
        item: CardRef::from(id),
        price: 30,
        was: None,
        sold: false,
    };
    s.run.room = Some(Room::Shop(Shop {
        cards: vec![],
        relics: vec![],
        incense: vec![],
        gray: vec![item(CardId::Cut), item(CardId::Sting)],
        removal_price: 75,
        removal_used: false,
    }));
    let entries = s.entries();
    let want = |n: usize| {
        entries
            .iter()
            .position(|e| e.choice == Command::BuyGray(n - 1))
            .map(|i| i + 1)
            .unwrap()
    };
    assert_eq!(s.gray_line(2), Ok(want(2)));
    assert_eq!(s.gray_line(1), Ok(want(1)));
    assert_eq!(s.gray_line(0), Err(Refusal::NoGrayCard { n: 0 }));
    assert_eq!(s.gray_line(3), Err(Refusal::NoGrayCard { n: 3 }));
    assert_eq!(
        s.named_line(LineName::Leave),
        Some(
            entries
                .iter()
                .position(|e| e.choice == Command::Leave)
                .unwrap()
                + 1
        )
    );
    assert_eq!(s.named_line(LineName::Done), None);
}

// ---- what the enemies are about to do -----------------------------------------

#[test]
fn a_changed_plan_is_told_from_one_that_stayed() {
    use gloam_middle::play_text::{intents, intents_moved};
    let mut s = fight_with(1);
    let c = &mut s.combat.as_mut().unwrap().combat;
    c.enemies[0].intent = gloam_core::enemy::mire_leech::BITE;
    let before = intents(c);
    assert!(!before.is_empty());
    let (big, small) = intents_moved(&before, &intents(c));
    assert!(big.is_empty() && small.is_empty(), "nothing moved");
    c.enemies[0]
        .statuses
        .add(gloam_core::status::Status::Strength, 10);
    c.touch();
    let (big, small) = intents_moved(&before, &intents(c));
    assert_eq!(big.len(), 1, "{big:?}");
    assert!(small.is_empty());
    assert!(big[0].starts_with("1. "), "{big:?}");
}

// ---- the run's summary --------------------------------------------------------

#[test]
fn the_summary_reads_the_fight_while_one_is_on() {
    let mut s = fight_with(1);
    let sum = s.summary();
    assert_eq!(sum.outcome, Outcome::Ongoing);
    assert_eq!(
        sum.fight_hp,
        Some(s.combat.as_ref().unwrap().combat.player.hp)
    );
    s.combat.as_mut().unwrap().combat.player.hp = 5;
    assert_eq!(s.summary().hp, 5);
    s.combat.as_mut().unwrap().combat.player.hp = 0;
    s.combat.as_mut().unwrap().combat.phase = Phase::Lost;
    let sum = s.summary();
    assert_eq!((sum.outcome, sum.hp), (Outcome::Lost, 0));
    assert!(sum.gold.is_some(), "gold counts in a normal run");
}

#[test]
fn the_summary_of_a_quick_run_has_no_gold_and_a_won_run_is_won() {
    let mut s = Session::new("K7QM-X2PA".parse().unwrap());
    s.menu.quick = true;
    s.start_run();
    assert_eq!(s.summary().gold, None);
    let mut s = on_the_map();
    assert_eq!(s.summary().outcome, Outcome::Ongoing);
    assert_eq!(s.summary().fight_hp, None);
    s.run.won = true;
    assert_eq!(s.summary().outcome, Outcome::Won);
    let mut s = on_the_map();
    s.back_to_menu();
    assert!(!s.in_run());
    assert_eq!(s.summary().outcome, Outcome::Lost);
    assert!(s.summary().over && !s.summary().dead);
}

#[test]
fn what_a_command_added_to_the_log_can_be_read_back() {
    let s = on_the_map();
    assert_eq!(s.log_len(), None);
    assert!(s.log_since(None).is_empty());
    assert!(s.enemy_intents().is_empty());
    let mut s = fight_with(1);
    assert!(!s.enemy_intents().is_empty());
    let from = s.log_len();
    assert!(s.log_since(from).is_empty());
    s.play_numbered(2, None).unwrap();
    assert!(!s.log_since(from).is_empty(), "the play was logged");
    // A length the log never had reads as nothing.
    assert!(s.log_since(Some(usize::MAX)).is_empty());
}
