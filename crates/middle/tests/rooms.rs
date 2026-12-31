//! The rest site, shop, events and deck picks, driven by commands on a bare session.

use gloam_core::card::{CardId, CardRef};
use gloam_core::event_room::{EventId, EventRoom};
use gloam_core::incense::{IncenseId, SLOTS};
use gloam_core::relic::RelicId;
use gloam_core::run::{Room, RunError};
use gloam_core::seed::Seed;
use gloam_core::shop::{Shop, ShopItem};
use gloam_middle::command::Command;
use gloam_middle::event::{BuyKind, GameEvent};
use gloam_middle::session::{Pick, Screen, Session};
use gloam_middle::text::run_error_text;

type S = Session;

/// A run on the map, with nothing on offer.
fn on_the_map() -> S {
    let seed: Seed = "K7QM-X2PA".parse().unwrap();
    let mut s: S = Session::new(seed);
    s.start_run();
    s.run.offers.clear();
    s
}

fn notice_is(s: &S, e: RunError) {
    assert_eq!(s.notice.as_deref(), Some(run_error_text(e)));
}

fn at_rest() -> S {
    let mut s = on_the_map();
    s.run.room = Some(Room::Rest);
    assert_eq!(s.screen(), Screen::Rest);
    s
}

fn item<T>(item: T, price: i32, sold: bool) -> ShopItem<T> {
    ShopItem {
        item,
        price,
        was: None,
        sold,
    }
}

/// A shop with 200 gold and one of everything for 40 (one card already sold); removal is 75.
fn in_the_shop() -> S {
    let mut s = on_the_map();
    let cut = CardRef::from(CardId::Cut);
    s.run.gold = 200;
    s.run.room = Some(Room::Shop(Shop {
        cards: vec![item(cut, 40, false), item(cut, 40, true)],
        relics: vec![item(RelicId::PaleWick, 40, false)],
        incense: vec![item(IncenseId::Stone, 40, false)],
        gray: vec![item(cut, 40, false)],
        removal_price: 75,
        removal_used: false,
    }));
    assert_eq!(s.screen(), Screen::Shop);
    s
}

fn at_event(id: EventId) -> S {
    let mut s = on_the_map();
    s.run.room = Some(Room::Event(EventRoom { id, result: None }));
    assert_eq!(s.screen(), Screen::Event);
    s
}

// ---- rest ----

#[test]
fn resting_heals_and_closes_the_room() {
    let mut s = at_rest();
    s.run.hp = s.run.max_hp - 10;
    let hp = s.run.hp;
    let events = s.apply(Command::RestHeal);
    assert!(events.is_empty());
    assert!(s.run.hp > hp);
    assert!(s.run.room.is_none());
    assert!(s.notice.is_none());
}

#[test]
fn resting_is_refused_under_the_chalice_and_outside_a_rest_site() {
    let mut s = at_rest();
    s.run.relics.push(RelicId::ChaliceOfRot);
    s.run.hp = s.run.max_hp - 10;
    let hp = s.run.hp;
    assert!(s.apply(Command::RestHeal).is_empty());
    notice_is(&s, RunError::CannotHeal);
    assert_eq!((s.run.hp, s.run.room.is_some()), (hp, true));

    let mut s = on_the_map();
    s.apply(Command::RestHeal);
    notice_is(&s, RunError::WrongRoom);
}

#[test]
fn the_upgrade_opens_the_picker_and_a_pick_upgrades_the_card() {
    let mut s = at_rest();
    assert!(s.apply(Command::RestUpgrade).is_empty());
    assert_eq!(s.picking, Some(Pick::RestUpgrade));
    s.ui.pick_preview = Some(0);
    let events = s.apply(Command::Pick(0));
    assert_eq!(events[0], GameEvent::Picked);
    assert!(matches!(events[1..], [GameEvent::CardsUpgraded(_)]));
    assert!(s.run.deck[0].upgraded);
    assert_eq!(s.picking, None);
    assert_eq!(s.ui.pick_preview, None);
    assert!(s.run.room.is_none());
}

#[test]
fn nothing_to_upgrade_is_refused_and_the_picker_closes() {
    let mut s = at_rest();
    s.run.deck = vec![CardRef::from(CardId::Brand)];
    s.apply(Command::RestUpgrade);
    let events = s.apply(Command::Pick(0));
    assert!(events.is_empty());
    notice_is(&s, RunError::AlreadyUpgraded);
    assert_eq!(s.picking, None);
    assert!(matches!(s.run.room, Some(Room::Rest)));
}

#[test]
fn a_pick_out_of_range_is_refused() {
    let mut s = at_rest();
    s.apply(Command::RestUpgrade);
    assert!(s.apply(Command::Pick(999)).is_empty());
    notice_is(&s, RunError::BadChoice);
    assert!(matches!(s.run.room, Some(Room::Rest)));
}

#[test]
fn a_pick_with_no_picker_open_does_nothing() {
    let mut s = at_rest();
    let deck = s.run.deck.clone();
    assert!(s.apply(Command::Pick(0)).is_empty());
    assert!(s.notice.is_none());
    assert_eq!(s.run.deck, deck);
}

// ---- backing out and the Locket ----

#[test]
fn backing_out_closes_the_picker_and_the_preview() {
    let mut s = at_rest();
    s.apply(Command::RestUpgrade);
    s.ui.pick_preview = Some(2);
    assert!(s.apply(Command::BackFromPick).is_empty());
    assert_eq!((s.picking, s.ui.pick_preview), (None, None));
    assert!(s.notice.is_none());
}

#[test]
fn the_locket_pick_cannot_be_put_off() {
    let mut s = on_the_map();
    s.run.innate_pending = 1;
    s.picking = Some(Pick::Innate);
    assert!(s.apply(Command::BackFromPick).is_empty());
    assert_eq!(s.picking, Some(Pick::Innate));
    notice_is(&s, RunError::InnatePending);
}

#[test]
fn the_locket_pick_makes_a_card_innate() {
    let mut s = on_the_map();
    s.run.innate_pending = 1;
    s.picking = Some(Pick::Innate);
    let events = s.apply(Command::Pick(0));
    assert_eq!(events, vec![GameEvent::Picked]);
    assert!(s.run.deck[0].innate);
    assert_eq!(s.run.innate_pending, 0);
    assert_eq!(s.picking, None);
}

// ---- shop ----

#[test]
fn buying_a_card_relic_incense_or_gray_card_pays_and_says_what() {
    let mut s = in_the_shop();
    let deck = s.run.deck.len();
    assert_eq!(
        s.apply(Command::BuyCard(0)),
        vec![GameEvent::Bought {
            kind: BuyKind::Card,
            index: 0
        }]
    );
    assert_eq!((s.run.deck.len(), s.run.gold), (deck + 1, 160));
    assert_eq!(
        s.apply(Command::BuyRelic(0)),
        vec![GameEvent::Bought {
            kind: BuyKind::Relic,
            index: 0
        }]
    );
    assert!(s.run.relics.contains(&RelicId::PaleWick));
    assert_eq!(
        s.apply(Command::BuyIncense(0)),
        vec![GameEvent::Bought {
            kind: BuyKind::Incense,
            index: 0
        }]
    );
    assert!(s.run.incense.contains(&Some(IncenseId::Stone)));
    assert_eq!(s.run.gold, 200 - 120);
    assert_eq!(
        s.apply(Command::BuyGray(0)),
        vec![GameEvent::Bought {
            kind: BuyKind::Gray,
            index: 0
        }]
    );
    assert_eq!((s.run.deck.len(), s.run.gold), (deck + 2, 40));
    assert!(s.notice.is_none());
    assert_eq!(s.screen(), Screen::Shop);
}

#[test]
fn a_sale_that_cannot_be_made_leaves_a_notice_and_no_event() {
    let mut s = in_the_shop();
    // Sold out.
    assert!(s.apply(Command::BuyCard(1)).is_empty());
    notice_is(&s, RunError::AlreadySold);
    // Not on the shelf.
    assert!(s.apply(Command::BuyRelic(9)).is_empty());
    notice_is(&s, RunError::BadChoice);
    // Too dear.
    s.run.gold = 10;
    assert!(s.apply(Command::BuyGray(0)).is_empty());
    notice_is(&s, RunError::NotEnoughGold);
    assert_eq!(s.run.gold, 10);
    // No free slot for the incense.
    s.run.gold = 200;
    s.run.incense = [Some(IncenseId::Fervor); SLOTS];
    assert!(s.apply(Command::BuyIncense(0)).is_empty());
    notice_is(&s, RunError::IncenseFull);
    assert_eq!(s.run.gold, 200);
}

#[test]
fn buying_outside_a_shop_is_refused() {
    let mut s = at_rest();
    assert!(s.apply(Command::BuyCard(0)).is_empty());
    notice_is(&s, RunError::WrongRoom);
}

#[test]
fn the_removal_opens_the_picker_and_a_pick_removes_the_card() {
    let mut s = in_the_shop();
    assert!(s.apply(Command::ShopRemoval).is_empty());
    assert_eq!(s.picking, Some(Pick::ShopRemoval));
    let deck = s.run.deck.len();
    let events = s.apply(Command::Pick(0));
    assert_eq!(events, vec![GameEvent::Picked]);
    assert_eq!((s.run.deck.len(), s.run.gold), (deck - 1, 200 - 75));
    assert_eq!(s.picking, None);
    // Once per shop.
    s.apply(Command::ShopRemoval);
    assert!(s.apply(Command::Pick(0)).is_empty());
    notice_is(&s, RunError::AlreadySold);
    assert_eq!(s.run.deck.len(), deck - 1);
}

#[test]
fn the_removal_refuses_an_eternal_card_an_empty_deck_and_a_short_purse() {
    let mut s = in_the_shop();
    s.run.deck = vec![CardRef::from(CardId::Brand)];
    s.apply(Command::ShopRemoval);
    assert!(s.apply(Command::Pick(0)).is_empty());
    notice_is(&s, RunError::Eternal);
    assert_eq!(s.run.deck.len(), 1);

    s.run.deck.clear();
    s.apply(Command::ShopRemoval);
    assert!(s.apply(Command::Pick(0)).is_empty());
    notice_is(&s, RunError::BadChoice);

    s.run.deck = vec![CardRef::from(CardId::Cut)];
    s.run.gold = 10;
    s.apply(Command::ShopRemoval);
    assert!(s.apply(Command::Pick(0)).is_empty());
    notice_is(&s, RunError::NotEnoughGold);
    assert_eq!((s.run.deck.len(), s.run.gold), (1, 10));
    assert_eq!(s.picking, None);
}

#[test]
fn leaving_a_shop_or_a_rest_site_says_so_and_keeps_the_room_to_return_to() {
    let mut s = in_the_shop();
    assert_eq!(s.apply(Command::Leave), vec![GameEvent::Left]);
    assert!(s.run.room.is_none());
    assert!(s.run.left_room.is_some());
    assert_eq!(s.screen(), Screen::Map);

    let mut s = at_rest();
    assert_eq!(s.apply(Command::Leave), vec![GameEvent::Left]);
}

#[test]
fn leaving_where_there_is_no_room_is_refused() {
    let mut s = on_the_map();
    assert!(s.apply(Command::Leave).is_empty());
    notice_is(&s, RunError::WrongRoom);
}

#[test]
fn the_register_does_nothing() {
    let mut s = in_the_shop();
    let gold = s.run.gold;
    assert!(s.apply(Command::Register).is_empty());
    assert!(s.notice.is_none());
    assert_eq!(s.run.gold, gold);
}

// ---- events ----

#[test]
fn an_option_that_needs_a_card_opens_the_picker_then_a_pick_resolves_it() {
    let mut s = at_event(EventId::WickShrine);
    s.run.gold = 100;
    assert!(s.apply(Command::EventOption(1)).is_empty());
    assert_eq!(s.picking, Some(Pick::Event(1)));
    let deck = s.run.deck.len();
    assert_eq!(s.apply(Command::Pick(0)), vec![GameEvent::Picked]);
    assert_eq!((s.run.deck.len(), s.run.gold), (deck - 1, 50));
    assert_eq!(s.picking, None);
    assert!(s.run.event().is_some_and(|e| e.result.is_some()));
}

#[test]
fn an_option_with_nothing_to_pick_resolves_at_once() {
    // "Walk on" ends the event on the spot.
    let mut s = at_event(EventId::WickShrine);
    assert!(s.apply(Command::EventOption(2)).is_empty());
    assert_eq!(s.picking, None);
    assert!(s.notice.is_none());
    assert!(s.run.room.is_none());
}

#[test]
fn a_played_event_can_be_left() {
    let mut s = at_event(EventId::WickShrine);
    s.run.room = Some(Room::Event(EventRoom {
        id: EventId::WickShrine,
        result: Some(vec!["Done.".to_string()]),
    }));
    assert_eq!(s.apply(Command::Leave), vec![GameEvent::Left]);
    assert!(s.run.room.is_none());
}

#[test]
fn an_event_cannot_be_left_before_it_is_played() {
    let mut s = at_event(EventId::WickShrine);
    assert!(s.apply(Command::Leave).is_empty());
    notice_is(&s, RunError::WrongRoom);
    assert!(s.run.event().is_some());
}

#[test]
fn an_option_that_is_unavailable_or_missing_is_refused() {
    let mut s = at_event(EventId::WickShrine);
    s.run.gold = 10;
    assert!(s.apply(Command::EventOption(1)).is_empty());
    notice_is(&s, RunError::Unavailable);
    assert_eq!(s.picking, None);
    assert!(s.run.event().is_some_and(|e| e.result.is_none()));

    assert!(s.apply(Command::EventOption(9)).is_empty());
    notice_is(&s, RunError::BadChoice);
}

#[test]
fn an_option_that_offers_a_card_choice_opens_the_rewards() {
    let mut s = at_event(EventId::TinkersCart);
    let gray = s
        .run
        .event_options()
        .iter()
        .position(|(o, ok)| *ok && o.gains.contains(&gloam_core::event_room::Gain::GrayChoice))
        .expect("a gray choice option");
    s.run.gold = 1000;
    s.apply(Command::EventOption(gray));
    assert!(s.run.rewards.is_some());
    assert!(s.rewards_open);
    assert_eq!(s.screen(), Screen::Rewards);
}

#[test]
fn an_unrelated_command_is_left_alone() {
    let mut s = at_rest();
    // The settings are a screen's own: the session does nothing.
    assert!(s.apply(Command::OpenSettings).is_empty());
    assert_eq!(s.mode, gloam_middle::session::Mode::Run);
    assert!(s.notice.is_none());
}
