//! Choosing an entry by its place, leaving a finished fight, dropping incense, and the
//! session starting the next fight by itself: what a driver without a screen relies on.

use gloam_core::card::{CardId, CardRef};
use gloam_core::combat::Phase;
use gloam_core::incense::IncenseId;
use gloam_core::map::NodeKind;
use gloam_core::relic::RelicId;
use gloam_core::run::{Room, RunError};
use gloam_core::seed::Seed;
use gloam_core::shop::{Shop, ShopItem};
use gloam_middle::command::Command;
use gloam_middle::event::{BuyKind, GameEvent};
use gloam_middle::session::{Pick, Screen, Session};
use gloam_middle::text::run_error_text;

type S = Session;

fn on_the_map() -> S {
    let seed: Seed = "K7QM-X2PA".parse().unwrap();
    let mut s: S = Session::new(seed);
    s.start_run();
    s.run.offers.clear();
    assert_eq!(s.screen(), Screen::Map);
    s
}

fn at_rest() -> S {
    let mut s = on_the_map();
    s.run.room = Some(Room::Rest);
    s
}

/// A shop with one card for 40, one already sold.
fn in_the_shop(gold: i32) -> S {
    let mut s = on_the_map();
    let cut = CardRef::from(CardId::Cut);
    let item = |sold| ShopItem {
        item: cut,
        price: 40,
        was: None,
        sold,
    };
    s.run.gold = gold;
    s.run.room = Some(Room::Shop(Shop {
        cards: vec![item(false), item(true)],
        relics: vec![ShopItem {
            item: RelicId::PaleWick,
            price: 40,
            was: None,
            sold: false,
        }],
        incense: vec![],
        gray: vec![],
        removal_price: 75,
        removal_used: false,
    }));
    s
}

/// A fight, begun the way the game begins one: by entering a fight room.
fn in_a_fight() -> S {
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

// ---- choose: refusals ----

#[test]
fn a_disabled_entry_is_refused_with_its_notice_and_nothing_changes() {
    let mut s = at_rest();
    s.run.deck = vec![CardRef::from(CardId::Brand)];
    s.apply(Command::RestUpgrade);
    let (run, picking) = (s.run.clone(), s.picking);
    // The only card is already upgraded: the entry is there but disabled.
    assert!(!s.entries()[0].enabled);
    assert_eq!(s.choose(0), Err("You can't choose that.".to_string()));
    assert_eq!(s.notice.as_deref(), Some("You can't choose that."));
    assert_eq!((s.picking, s.ui.pick_preview), (picking, None));
    assert_eq!(s.run.deck, run.deck);
    assert!(matches!(s.run.room, Some(Room::Rest)));
}

#[test]
fn a_shop_entry_that_cannot_be_bought_says_buy() {
    let mut s = in_the_shop(10);
    let entries = s.entries();
    let at = entries
        .iter()
        .position(|e| e.choice == Command::BuyCard(0))
        .expect("the card is on the shelf");
    assert!(!entries[at].enabled, "10 gold is too little");
    assert_eq!(s.choose(at), Err("You can't buy that.".to_string()));
    assert_eq!(s.notice.as_deref(), Some("You can't buy that."));
    assert_eq!(s.run.gold, 10);
    // The sold one is refused the same way.
    let sold = s
        .entries()
        .iter()
        .position(|e| e.choice == Command::BuyCard(1))
        .expect("the sold card shows");
    assert!(s.choose(sold).is_err());
    assert_eq!(s.notice.as_deref(), Some("You can't buy that."));
}

#[test]
fn buying_with_enough_gold_goes_through_choose() {
    let mut s = in_the_shop(100);
    let at = s
        .entries()
        .iter()
        .position(|e| e.choice == Command::BuyCard(0))
        .unwrap();
    let deck = s.run.deck.len();
    let events = s.choose(at).unwrap();
    assert_eq!(
        events,
        vec![GameEvent::Bought {
            kind: BuyKind::Card,
            index: 0
        }]
    );
    assert_eq!((s.run.deck.len(), s.run.gold), (deck + 1, 60));
    assert!(s.notice.is_none());
}

#[test]
fn a_choice_that_is_not_on_the_screen_is_an_error_and_no_notice() {
    let mut s = on_the_map();
    let run_seed = s.run.seed;
    assert!(s.choose(999).is_err());
    assert!(s.notice.is_none());
    assert_eq!(s.run.seed, run_seed);
}

// ---- choose: the upgrade preview ----

#[test]
fn the_first_choice_of_an_upgrade_only_previews_the_second_applies_it() {
    let mut s = at_rest();
    s.apply(Command::RestUpgrade);
    assert_eq!(s.choose(0), Ok(vec![GameEvent::PreviewShown(0)]));
    assert_eq!(s.ui.pick_preview, Some(0));
    assert!(!s.run.deck[0].upgraded);
    assert_eq!(s.picking, Some(Pick::RestUpgrade));
    assert!(s.notice.is_none());

    let events = s.choose(0).unwrap();
    assert_eq!(events[0], GameEvent::Picked);
    assert!(matches!(events[1..], [GameEvent::CardsUpgraded(_)]));
    assert!(s.run.deck[0].upgraded);
    assert_eq!((s.picking, s.ui.pick_preview), (None, None));
    assert!(s.run.room.is_none());
}

#[test]
fn choosing_another_card_moves_the_preview() {
    let mut s = at_rest();
    s.apply(Command::RestUpgrade);
    s.choose(0).unwrap();
    assert_eq!(s.choose(1), Ok(vec![GameEvent::PreviewShown(1)]));
    assert_eq!(s.ui.pick_preview, Some(1));
    assert!(!s.run.deck[0].upgraded && !s.run.deck[1].upgraded);
}

#[test]
fn going_back_with_a_preview_only_clears_it() {
    let mut s = at_rest();
    s.apply(Command::RestUpgrade);
    let back = s.entries().len() - 1;
    assert_eq!(s.entries()[back].choice, Command::BackFromPick);
    s.choose(2).unwrap();
    assert_eq!(s.choose(back), Ok(vec![GameEvent::PreviewCleared(2)]));
    assert_eq!(s.ui.pick_preview, None);
    assert_eq!(s.picking, Some(Pick::RestUpgrade), "the picker stays open");
    // With no preview, back closes the picker.
    assert_eq!(s.choose(back), Ok(Vec::new()));
    assert_eq!(s.picking, None);
}

#[test]
fn the_first_choice_of_a_removal_only_selects_it_and_confirm_removes_it() {
    let mut s = in_the_shop(200);
    s.apply(Command::ShopRemoval);
    let (deck, gold) = (s.run.deck.len(), s.run.gold);
    let before = s.entries().len();
    assert_eq!(s.choose(0), Ok(vec![GameEvent::PreviewShown(0)]));
    assert_eq!(
        (s.removal_selected(), s.run.deck.len(), s.run.gold),
        (Some(0), deck, gold)
    );
    let prompt = s.removal_prompt().unwrap();
    assert!(prompt.starts_with("Remove ") && prompt.ends_with('?') && prompt.is_ascii());
    // A Confirm entry appears before Back.
    let entries = s.entries();
    assert_eq!(entries.len(), before + 1);
    let confirm = &entries[deck];
    assert_eq!(
        (confirm.title.as_str(), confirm.choice),
        ("Confirm", Command::Pick(0))
    );
    assert_eq!(entries[deck + 1].choice, Command::BackFromPick);
    let events = s.choose(deck).unwrap();
    assert_eq!(events[0], GameEvent::Picked);
    assert_eq!(s.run.deck.len(), deck - 1);
    assert!(s.run.gold < gold, "the shop is paid at Confirm");
    assert_eq!((s.picking, s.ui.pick_preview), (None, None));
}

#[test]
fn choosing_the_selected_card_again_confirms_and_another_card_moves_the_selection() {
    let mut s = in_the_shop(200);
    s.apply(Command::ShopRemoval);
    let deck = s.run.deck.len();
    s.choose(0).unwrap();
    assert_eq!(s.choose(1), Ok(vec![GameEvent::PreviewShown(1)]));
    assert_eq!((s.removal_selected(), s.run.deck.len()), (Some(1), deck));
    assert_eq!(s.choose(1).unwrap()[0], GameEvent::Picked);
    assert_eq!(s.run.deck.len(), deck - 1);
}

#[test]
fn backing_out_of_a_removal_deselects_then_leaves_with_the_deck_and_gold_intact() {
    let mut s = in_the_shop(200);
    s.apply(Command::ShopRemoval);
    let (deck, gold) = (s.run.deck.len(), s.run.gold);
    s.choose(2).unwrap();
    let back = s.entries().len() - 1;
    assert_eq!(s.choose(back), Ok(vec![GameEvent::PreviewCleared(2)]));
    assert_eq!(s.removal_selected(), None);
    assert_eq!(s.choose(s.entries().len() - 1), Ok(Vec::new()));
    assert_eq!(
        (s.picking, s.run.deck.len(), s.run.gold),
        (None, deck, gold)
    );
}

#[test]
fn a_text_driver_removes_a_card_with_one_numbered_choice() {
    let mut s = in_the_shop(200);
    s.apply(Command::ShopRemoval);
    let deck = s.run.deck.len();
    let events = s.choose_numbered(1);
    assert_eq!(events[0], GameEvent::Picked);
    assert_eq!((s.run.deck.len(), s.picking), (deck - 1, None));
}

// ---- LeaveFight ----

#[test]
fn leaving_a_won_fight_hands_back_the_spoils() {
    let mut s = in_a_fight();
    s.combat.as_mut().unwrap().combat.phase = Phase::Won;
    assert!(s.apply(Command::LeaveFight).is_empty());
    assert!(s.combat.is_none());
    assert!(s.run.rewards.is_some() && s.rewards_open);
    assert_eq!(s.screen(), Screen::Rewards);
}

#[test]
fn leaving_a_lost_fight_ends_the_run() {
    let mut s = in_a_fight();
    s.combat.as_mut().unwrap().combat.phase = Phase::Lost;
    assert!(s.apply(Command::LeaveFight).is_empty());
    assert!(s.combat.is_none());
    assert!(s.run.dead);
    assert_eq!(s.screen(), Screen::GameOver);
}

#[test]
fn a_fight_still_going_is_not_left() {
    let mut s = in_a_fight();
    assert!(s.apply(Command::LeaveFight).is_empty());
    assert!(s.combat.is_some());
    assert_eq!(s.screen(), Screen::Combat);
}

// ---- DropIncense ----

#[test]
fn dropping_a_held_incense_outside_a_fight_empties_the_slot() {
    let mut s = on_the_map();
    s.run.incense[0] = Some(IncenseId::Stone);
    assert!(s.apply(Command::DropIncense(0)).is_empty());
    assert_eq!(s.run.incense[0], None);
    assert!(s.notice.is_none());
}

#[test]
fn dropping_from_an_empty_slot_leaves_a_notice() {
    let mut s = on_the_map();
    s.run.incense = Default::default();
    assert!(s.apply(Command::DropIncense(1)).is_empty());
    assert_eq!(
        s.notice.as_deref(),
        Some(run_error_text(RunError::NoIncense))
    );
}

#[test]
fn dropping_incense_in_a_fight_is_the_fights_own_discard() {
    let mut s = in_a_fight();
    s.combat.as_mut().unwrap().combat.incense[0] = Some(IncenseId::Stone);
    s.apply(Command::DropIncense(0));
    assert_eq!(s.combat.as_ref().unwrap().combat.incense[0], None);
}

// ---- apply syncs ----

#[test]
fn apply_starts_the_fight_that_is_due_without_a_manual_sync() {
    let mut s = on_the_map();
    s.run.room = Some(Room::Fight);
    assert!(s.combat.is_none());
    // A command that changes nothing still leaves the session consistent.
    s.apply(Command::ReturnToRoom);
    assert!(s.combat.is_some());
    assert!(s.checkpoint.is_some());
    assert!(s.take_top(), "a fight began: the highlight goes to the top");
    assert!(!s.take_top(), "and only once");
}

// ---- BurnIncense ----

#[test]
fn burning_life_incense_on_the_map_heals_and_empties_the_slot() {
    let mut s = on_the_map();
    s.run.max_hp = 70;
    s.run.hp = 30;
    s.run.incense = [None, Some(IncenseId::Life), None];
    let events = s.apply(Command::BurnIncense(1));
    assert_eq!(
        events,
        vec![GameEvent::IncenseBurned {
            id: IncenseId::Life,
            healed: 14
        }]
    );
    assert_eq!((s.run.hp, s.run.incense), (44, [None; 3]));
    assert!(s.notice.is_none());
    // The saved run keeps what happened.
    assert_eq!(s.snapshot().run.incense, [None; 3]);
    assert_eq!(s.snapshot().run.hp, 44);
}

#[test]
fn burning_at_full_hp_is_refused_and_keeps_the_incense() {
    let mut s = on_the_map();
    s.run.hp = s.run.max_hp;
    s.run.incense[0] = Some(IncenseId::Life);
    assert!(s.apply(Command::BurnIncense(0)).is_empty());
    assert_eq!(s.run.incense[0], Some(IncenseId::Life));
    assert_eq!(
        s.notice.as_deref(),
        Some(run_error_text(RunError::AtFullHp))
    );
    assert!(run_error_text(RunError::AtFullHp).is_ascii());
}

#[test]
fn a_combat_only_incense_is_refused_outside_a_fight_and_the_menu_has_no_burn_row() {
    let mut s = on_the_map();
    s.run.hp = 1;
    s.run.incense = [Some(IncenseId::Stone), Some(IncenseId::Life), None];
    assert!(s.apply(Command::BurnIncense(0)).is_empty());
    assert_eq!(s.run.incense[0], Some(IncenseId::Stone));
    assert!(s.notice.is_some());
    let labels = |s: &Session, slot| -> Vec<String> {
        s.incense_rows(slot).into_iter().map(|r| r.1).collect()
    };
    assert_eq!(labels(&s, 0), ["Discard", "Back"]);
    assert_eq!(labels(&s, 1), ["Burn", "Discard", "Back"]);
}

#[test]
fn the_incense_menu_burns_and_a_refusal_keeps_it_open() {
    use gloam_middle::session::IncenseTry;
    let mut s = on_the_map();
    s.run.max_hp = 70;
    s.run.hp = 70;
    s.run.incense[0] = Some(IncenseId::Life);
    assert_eq!(s.incense_row(0, 0), IncenseTry::Refused);
    s.notice = None;
    s.run.hp = 20;
    assert_eq!(s.incense_row(0, 0), IncenseTry::Done);
    assert_eq!((s.run.hp, s.run.incense[0]), (34, None));
}

#[test]
fn burning_does_nothing_in_a_fight() {
    let mut s = in_a_fight();
    s.run.incense[0] = Some(IncenseId::Life);
    s.combat.as_mut().unwrap().combat.incense[0] = Some(IncenseId::Life);
    assert!(s.apply(Command::BurnIncense(0)).is_empty());
    assert_eq!(
        s.combat.as_ref().unwrap().combat.incense[0],
        Some(IncenseId::Life)
    );
}
