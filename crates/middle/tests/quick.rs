//! Quick Play's pool and free shop, driven by commands on a bare session.

use gloam_core::card::CardRef;
use gloam_core::quick::{POOL_PICKS, SHOP_PICKS};
use gloam_core::quick_shop::{Offer, OfferKind, QuickShop};
use gloam_core::run::{Room, RunError};
use gloam_core::seed::Seed;
use gloam_middle::command::Command;
use gloam_middle::event::{BuyKind, GameEvent};
use gloam_middle::session::{Pick, Screen, Session};
use gloam_middle::text::run_error_text;

type S = Session;

/// A Quick Play run at its pool.
fn at_the_pool() -> S {
    let seed: Seed = "K7QM-X2PA".parse().unwrap();
    let mut s: S = Session::new(seed);
    s.menu.quick = true;
    s.start_run();
    s.run.offers.clear();
    assert_eq!(s.screen(), Screen::QuickPool);
    s
}

fn offer(kind: OfferKind, card: CardRef) -> Offer {
    Offer {
        kind,
        taken: false,
        relic: None,
        incense: None,
        cards: match kind {
            OfferKind::TwoCards => vec![card, card],
            OfferKind::RareCards => vec![card],
            _ => Vec::new(),
        },
    }
}

/// A Quick Play run in the free shop with these offers.
fn in_the_shop(kinds: &[OfferKind]) -> S {
    let mut s = at_the_pool();
    s.apply(Command::PoolConfirm);
    let card = s.run.deck[0];
    s.run.room = Some(Room::QuickShop(QuickShop {
        offers: kinds.iter().map(|k| offer(*k, card)).collect(),
        taken: 0,
    }));
    assert_eq!(s.screen(), Screen::QuickShop);
    s
}

fn notice_is(s: &S, e: RunError) {
    assert_eq!(s.notice.as_deref(), Some(run_error_text(e)));
}

fn bought(index: usize) -> Vec<GameEvent> {
    vec![GameEvent::Bought {
        kind: BuyKind::Offer,
        index,
    }]
}

// ---- the pool ----

#[test]
fn toggling_selects_and_unselects_in_the_order_picked() {
    let mut s = at_the_pool();
    assert_eq!(
        s.apply(Command::PoolToggle(4)),
        vec![GameEvent::PoolChanged]
    );
    s.apply(Command::PoolToggle(1));
    assert_eq!(s.quick_selected, vec![4, 1]);
    s.apply(Command::PoolToggle(4));
    assert_eq!(s.quick_selected, vec![1]);
    assert!(s.notice.is_none());
    assert_eq!(s.screen(), Screen::QuickPool);
}

#[test]
fn a_fourth_card_is_not_taken_up_but_one_can_be_put_back() {
    let mut s = at_the_pool();
    for i in 0..POOL_PICKS {
        s.apply(Command::PoolToggle(i));
    }
    let events = s.apply(Command::PoolToggle(9));
    assert_eq!(events, vec![GameEvent::PoolChanged]);
    assert_eq!(s.quick_selected, vec![0, 1, 2]);
    assert!(s.notice.is_none());
    s.apply(Command::PoolToggle(1));
    s.apply(Command::PoolToggle(9));
    assert_eq!(s.quick_selected, vec![0, 2, 9]);
}

#[test]
fn confirming_adds_zero_to_three_cards_and_clears_the_picks() {
    for n in 0..=POOL_PICKS {
        let mut s = at_the_pool();
        let deck = s.run.deck.len();
        for i in 0..n {
            s.apply(Command::PoolToggle(i * 2));
        }
        let events = s.apply(Command::PoolConfirm);
        assert_eq!(events, vec![GameEvent::PoolChanged], "{n}");
        assert_eq!(s.run.deck.len(), deck + n, "{n}");
        assert!(s.quick_selected.is_empty(), "{n}");
        assert!(s.notice.is_none(), "{n}");
        assert_eq!(s.screen(), Screen::Map, "{n}");
    }
}

#[test]
fn confirming_with_nothing_left_to_pick_from_is_refused() {
    let mut s = at_the_pool();
    s.apply(Command::PoolConfirm);
    s.notice = None;
    s.quick_selected = vec![0];
    assert!(s.apply(Command::PoolConfirm).is_empty());
    notice_is(&s, RunError::NoPoolPending);
    assert_eq!(s.quick_selected, vec![0], "a refusal keeps the picks");
}

// ---- the free shop ----

#[test]
fn the_free_shop_takes_three_offers_and_refuses_a_fourth() {
    let mut s = in_the_shop(&[
        OfferKind::Heal,
        OfferKind::Vitality,
        OfferKind::RandomUpgrade,
        OfferKind::TwoCards,
    ]);
    let max = s.run.max_hp;
    assert_eq!(s.apply(Command::TakeOffer(1)), bought(1));
    assert_eq!(s.run.max_hp, max + 8);
    assert_eq!(s.apply(Command::TakeOffer(0)), bought(0));
    let events = s.apply(Command::TakeOffer(2));
    assert_eq!(events[..1], bought(2));
    assert!(matches!(events[1..], [GameEvent::CardsUpgraded(_)]));
    assert!(s.notice.is_none());
    let deck = s.run.deck.len();
    assert!(s.apply(Command::TakeOffer(3)).is_empty());
    assert!(s.notice.is_some());
    assert_eq!(s.run.deck.len(), deck);
    let Some(Room::QuickShop(shop)) = &s.run.room else {
        panic!("still in the shop");
    };
    assert_eq!(shop.taken, SHOP_PICKS);
}

#[test]
fn an_offer_taken_twice_is_refused() {
    let mut s = in_the_shop(&[OfferKind::Vitality, OfferKind::Heal]);
    s.apply(Command::TakeOffer(0));
    let max = s.run.max_hp;
    assert!(s.apply(Command::TakeOffer(0)).is_empty());
    assert!(s.notice.is_some());
    assert_eq!(s.run.max_hp, max);
}

#[test]
fn a_missing_offer_is_refused() {
    let mut s = in_the_shop(&[OfferKind::Heal]);
    assert!(s.apply(Command::TakeOffer(5)).is_empty());
    assert!(s.notice.is_some());
}

#[test]
fn an_offer_that_needs_a_card_opens_the_picker_and_spends_nothing() {
    let mut s = in_the_shop(&[OfferKind::Removal, OfferKind::PickUpgrade]);
    let deck = s.run.deck.len();
    assert!(s.apply(Command::TakeOffer(0)).is_empty());
    assert_eq!(s.picking, Some(Pick::QuickOffer(0)));
    assert!(s.notice.is_none());
    s.apply(Command::BackFromPick);
    assert_eq!(s.picking, None);
    assert_eq!(s.run.deck.len(), deck);
    let Some(Room::QuickShop(shop)) = &s.run.room else {
        panic!("still in the shop");
    };
    assert_eq!(shop.taken, 0);
}

#[test]
fn picking_a_card_for_the_offer_does_it() {
    let mut s = in_the_shop(&[OfferKind::Removal, OfferKind::PickUpgrade]);
    let deck = s.run.deck.len();
    s.apply(Command::TakeOffer(0));
    let events = s.apply(Command::Pick(0));
    assert_eq!(events, vec![GameEvent::Picked]);
    assert_eq!(s.run.deck.len(), deck - 1);
    assert_eq!(s.picking, None);
    assert_eq!(s.screen(), Screen::QuickShop);

    s.apply(Command::TakeOffer(1));
    assert_eq!(s.picking, Some(Pick::QuickOffer(1)));
    assert!(!s.run.deck[1].upgraded);
    let events = s.apply(Command::Pick(1));
    assert_eq!(events[0], GameEvent::Picked);
    assert!(matches!(events[1..], [GameEvent::CardsUpgraded(_)]));
    assert!(s.run.deck[1].upgraded);
}

#[test]
fn a_bad_card_for_the_offer_is_refused_and_the_picker_closes() {
    let mut s = in_the_shop(&[OfferKind::Removal]);
    let deck = s.run.deck.len();
    s.apply(Command::TakeOffer(0));
    assert!(s.apply(Command::Pick(999)).is_empty());
    notice_is(&s, RunError::BadChoice);
    assert_eq!(s.picking, None);
    assert_eq!(s.run.deck.len(), deck);
}

#[test]
fn the_third_pick_of_a_card_offer_goes_straight_through_the_refusal() {
    let mut s = in_the_shop(&[
        OfferKind::Heal,
        OfferKind::Vitality,
        OfferKind::RandomUpgrade,
        OfferKind::Removal,
    ]);
    for i in 0..3 {
        s.apply(Command::TakeOffer(i));
    }
    // The shop is full: no picker opens, the take is refused.
    assert!(s.apply(Command::TakeOffer(3)).is_empty());
    assert_eq!(s.picking, None);
    assert!(s.notice.is_some());
}

#[test]
fn the_rare_choice_opens_the_rewards_and_only_it_does() {
    let mut s = in_the_shop(&[OfferKind::RareCards, OfferKind::Heal]);
    assert_eq!(s.apply(Command::TakeOffer(0)), bought(0));
    assert_eq!(s.screen(), Screen::Rewards);
    assert!(s.rewards_open);

    // Rewards left over from elsewhere are not opened by another offer.
    let mut s = in_the_shop(&[OfferKind::Heal, OfferKind::Vitality]);
    s.run.rewards = Some(gloam_core::rewards::Rewards {
        gold: Some(5),
        cards: None,
        extra_cards: None,
        then_cards: None,
        relic: None,
        incense: None,
    });
    s.rewards_open = false;
    s.apply(Command::TakeOffer(0));
    assert!(!s.rewards_open);
    assert_eq!(s.screen(), Screen::QuickShop);
}

#[test]
fn leaving_works_before_and_after_the_third_pick() {
    let mut s = in_the_shop(&[OfferKind::Heal, OfferKind::Vitality]);
    assert_eq!(s.apply(Command::Leave), vec![GameEvent::Left]);
    assert_eq!(s.screen(), Screen::Map);
    assert!(s.run.room.is_none());

    let mut s = in_the_shop(&[
        OfferKind::Heal,
        OfferKind::Vitality,
        OfferKind::RandomUpgrade,
        OfferKind::TwoCards,
    ]);
    for i in 0..3 {
        s.apply(Command::TakeOffer(i));
    }
    assert_eq!(s.apply(Command::Leave), vec![GameEvent::Left]);
    assert_eq!(s.screen(), Screen::Map);
    assert!(s.notice.is_none());
}

#[test]
fn the_offers_are_not_the_pools_to_take() {
    let mut s = at_the_pool();
    assert!(s.apply(Command::TakeOffer(0)).is_empty());
    assert!(s.notice.is_some());
    assert_eq!(s.screen(), Screen::QuickPool);
}
