use super::*;
use crate::map::NodeKind;
use crate::run::Upgraded;

/// A run standing in `id`'s room.
fn at(id: EventId) -> Run {
    let mut r = Run::new("K7QM-X2PA".parse().unwrap());
    r.offers.clear();
    r.room = Some(Room::Event(EventRoom { id, result: None }));
    r
}

fn done(r: &Run) -> Vec<String> {
    r.event().and_then(|e| e.result.clone()).expect("a result")
}

#[test]
fn every_event_has_a_way_out_and_text() {
    for id in EventId::ALL {
        assert!(!id.name().is_empty() && !id.story().is_empty());
        let options = id.options();
        assert!((2..=4).contains(&options.len()), "{id:?}");
        assert!(options.iter().any(|o| o.is_leaving()), "{id:?}");
        let r = at(id);
        for o in &options {
            assert!(!o.description(&r).is_empty(), "{id:?} {}", o.label);
        }
    }
}

#[test]
fn rolling_avoids_events_already_seen() {
    let mut rng = crate::seed::Seed::from_bits(3).stream(Stream::Events);
    let seen: Vec<EventId> = EventId::ALL
        .into_iter()
        .filter(|e| *e != EventId::LampInTheReeds)
        .collect();
    for _ in 0..20 {
        assert_eq!(EventId::roll(&seen, &mut rng), EventId::LampInTheReeds);
    }
    // Having seen everything, any may come again.
    let _ = EventId::roll(&EventId::ALL, &mut rng);
}

#[test]
fn leaving_ends_the_room_at_once() {
    let mut r = at(EventId::KnuckleboneHag);
    let walk = r
        .event_options()
        .iter()
        .position(|(o, _)| o.is_leaving())
        .unwrap();
    r.event_choose(walk).unwrap();
    assert!(r.room.is_none());
}

#[test]
fn a_wager_costs_gold_and_either_pays_out_or_not() {
    let mut won = 0;
    for bits in 0..40 {
        let mut r = at(EventId::KnuckleboneHag);
        r.seed = crate::seed::Seed::from_bits(bits);
        r.gold = 100;
        r.event_choose(0).unwrap();
        let lines = done(&r);
        if r.gold == 100 - 40 + 120 {
            won += 1;
            assert!(lines.iter().any(|l| l.contains("120")), "{lines:?}");
        } else {
            assert_eq!(r.gold, 60, "the stake is lost");
        }
        // Only leaving is left.
        assert_eq!(r.event_choose(0), Err(RunError::WrongRoom));
        r.leave_event().unwrap();
        assert!(r.room.is_none());
    }
    assert!((8..=32).contains(&won), "about half win: {won}");
}

#[test]
fn a_wager_you_cannot_afford_is_refused() {
    let mut r = at(EventId::KnuckleboneHag);
    r.gold = 39;
    assert!(!r.event_options()[0].1);
    assert_eq!(r.event_choose(0), Err(RunError::Unavailable));
    assert_eq!(r.gold, 39);
    assert!(r.event().unwrap().result.is_none(), "still choosing");
}

#[test]
fn blood_is_paid_but_never_kills() {
    let mut r = at(EventId::KnuckleboneHag);
    r.hp = 70;
    r.event_choose(1).unwrap();
    assert_eq!(r.hp, 70 - 10, "15% of 70, rounded down");
    let mut r = at(EventId::KnuckleboneHag);
    r.hp = 10;
    assert!(!r.event_options()[1].1, "can't pay 10 HP at 10 HP");
}

#[test]
fn the_shrine_upgrades_or_removes_a_chosen_card() {
    let mut r = at(EventId::WickShrine);
    assert_eq!(r.event_choose(0), Err(RunError::NeedsCard));
    assert_eq!(r.hp, 70, "nothing is paid until a card is chosen");
    r.event_pick(0, 0).unwrap();
    assert!(r.deck[0].upgraded);
    assert_eq!(r.hp, 70 - 5);
    assert!(done(&r).iter().any(|l| l.contains("upgraded")));

    let mut r = at(EventId::WickShrine);
    let before = r.deck.len();
    r.event_pick(1, 3).unwrap();
    assert_eq!((r.deck.len(), r.gold), (before - 1, 99 - 50));
}

#[test]
fn an_event_upgrade_is_noted_and_a_removal_is_not() {
    let mut r = at(EventId::WickShrine);
    let before = r.deck[2];
    r.event_pick(0, 2).unwrap();
    assert_eq!(
        r.take_upgraded(),
        vec![Upgraded {
            card: before,
            deck_index: 2,
            by: None
        }]
    );
    let mut r = at(EventId::WickShrine);
    r.gold = 99;
    r.event_pick(1, 3).unwrap();
    assert!(r.take_upgraded().is_empty());
}

#[test]
fn an_upgraded_card_cannot_be_upgraded_again() {
    let mut r = at(EventId::WickShrine);
    r.deck[0].upgraded = true;
    assert_eq!(r.event_pick(0, 0), Err(RunError::AlreadyUpgraded));
    assert_eq!(r.hp, 70);
    assert_eq!(r.event_pick(0, 99), Err(RunError::BadChoice));
}

#[test]
fn the_pool_transforms_a_card_into_a_different_one() {
    let mut r = at(EventId::MirrorPool);
    let old = r.deck[0].id;
    r.event_pick(0, 0).unwrap();
    let new = r.deck[0];
    assert_ne!(new.id, old);
    assert!(CardId::REWARD_POOL.contains(&new.id) && !new.upgraded);
    assert_eq!(r.deck.len(), 12);
}

#[test]
fn drinking_heals_and_needs_something_to_heal() {
    let mut r = at(EventId::MirrorPool);
    assert!(!r.event_options()[1].1, "at full HP");
    r.hp = 20;
    r.event_choose(1).unwrap();
    assert_eq!(r.hp, 20 + 17, "25% of 70");
}

#[test]
fn the_tithe_pays_and_leaves_a_curse() {
    let mut r = at(EventId::PaleTithe);
    r.event_choose(0).unwrap();
    assert_eq!(r.relics.len(), 2);
    assert_eq!(r.deck.last().unwrap().id, CardId::Doubt);

    let mut r = at(EventId::PaleTithe);
    r.event_choose(1).unwrap();
    assert_eq!(r.gold, 99 + 150);
    assert_eq!(r.deck.last().unwrap().id, CardId::Ache);
}

#[test]
fn curses_cannot_be_upgraded_but_can_be_transformed_away() {
    let mut r = at(EventId::WickShrine);
    r.deck = vec![CardRef::new(CardId::Doubt)];
    assert!(!r.event_options()[0].1, "nothing to upgrade");
    let mut r = at(EventId::MirrorPool);
    r.deck = vec![CardRef::new(CardId::Ache)];
    r.event_pick(0, 0).unwrap();
    assert_ne!(r.deck[0].id, CardId::Ache);
}

#[test]
fn the_new_events_pay_and_leave_their_curse() {
    let mut r = at(EventId::FogPeddler);
    r.event_choose(0).unwrap();
    assert_eq!(r.gold, 99 + 100);
    let hazes = r.deck.iter().filter(|c| c.id == CardId::Haze).count();
    assert_eq!(hazes, 2);

    let mut r = at(EventId::FogPeddler);
    r.event_pick(1, 0).unwrap();
    assert!(r.deck[0].upgraded);
    assert_eq!(r.deck.last().unwrap().id, CardId::Haze);

    let mut r = at(EventId::HungryReeds);
    r.event_choose(1).unwrap();
    assert_eq!(r.gold, 99 + 200);
    assert_eq!(r.deck.last().unwrap().id, CardId::Gnaw);

    let mut r = at(EventId::SleepersBed);
    r.hp = 20;
    r.event_choose(0).unwrap();
    assert_eq!(r.hp, 20 + 28, "40% of 70");
    assert_eq!(r.deck.last().unwrap().id, CardId::Torpor);
    let mut r = at(EventId::SleepersBed);
    r.hp = 20;
    r.event_choose(1).unwrap();
    assert_eq!(r.hp, 20 + 10);
    assert!(r.deck.iter().all(|c| c.id != CardId::Torpor));
}

#[test]
fn the_smith_gives_two_relics_and_a_brand_that_never_leaves() {
    let mut r = at(EventId::FacelessSmith);
    r.event_choose(0).unwrap();
    assert_eq!(r.relics.len(), 3, "the starter and two more");
    assert_eq!(r.deck.last().unwrap().id, CardId::Brand);

    // Nothing can take it out: not a shrine, a pool or a shop.
    r.deck = vec![CardRef::new(CardId::Brand), CardRef::new(CardId::Cut)];
    r.room = Some(Room::Event(EventRoom {
        id: EventId::WickShrine,
        result: None,
    }));
    assert!(r.event_options()[1].1, "the Cut can go");
    assert_eq!(r.event_pick(1, 0), Err(RunError::Eternal));
    r.room = Some(Room::Event(EventRoom {
        id: EventId::MirrorPool,
        result: None,
    }));
    assert_eq!(r.event_pick(0, 0), Err(RunError::Eternal));
    assert_eq!(r.deck.len(), 2);
    // With only the Brand left, the options that need a card are grayed out.
    r.deck.truncate(1);
    r.room = Some(Room::Event(EventRoom {
        id: EventId::WickShrine,
        result: None,
    }));
    assert!(!r.event_options()[1].1, "nothing removable");

    let mut r = at(EventId::FacelessSmith);
    r.event_choose(1).unwrap();
    assert_eq!((r.max_hp, r.relics.len()), (63, 2));
    assert!(r.deck.iter().all(|c| c.id != CardId::Brand));
}

#[test]
fn the_smith_is_rarer_than_the_rest() {
    let mut rng = crate::seed::Seed::from_bits(9).stream(Stream::Events);
    let smiths = (0..2000)
        .filter(|_| EventId::roll(&[], &mut rng) == EventId::FacelessSmith)
        .count();
    assert!((10..=100).contains(&smiths), "about 2.4%: {smiths}");
}

#[test]
fn the_lamp_turns_the_room_into_an_elite_fight() {
    let mut r = at(EventId::LampInTheReeds);
    r.event_choose(0).unwrap();
    assert_eq!(r.room, Some(Room::Elite));
    let (combat, kind, _) = r.start_room_combat().unwrap();
    assert_eq!(kind, RoomKind::Elite);
    assert!(!combat.enemies.is_empty());
}

#[test]
fn events_are_remembered_in_the_history() {
    let mut r = at(EventId::PaleTithe);
    r.event_choose(1).unwrap();
    let e = r.history.last().unwrap();
    assert_eq!(e.kind, HistoryKind::Event);
    assert_eq!(
        (e.name.as_str(), e.note.as_str()),
        ("The Pale Tithe", "Take the coin")
    );
}

#[test]
fn entering_an_event_node_picks_an_event_that_blocks_the_map() {
    let mut r = Run::new("K7QM-X2PA".parse().unwrap());
    r.offers.clear();
    let start = r.map.start_nodes()[0];
    r.map.nodes[start].kind = NodeKind::Event;
    assert_eq!(r.enter_node(start), Ok(NodeKind::Event));
    assert!(r.event().is_some());
    assert_eq!(r.events_seen.len(), 1);
    assert!(r.available_nodes().is_empty(), "finish the event first");
}

// ---- gray card events --------------------------------------------------------

fn gray_cards(r: &Run) -> Vec<CardId> {
    r.deck
        .iter()
        .map(|c| c.id)
        .filter(|id| CardId::GRAY.contains(id))
        .collect()
}

fn distinct(ids: &[CardId]) -> bool {
    ids.iter()
        .enumerate()
        .all(|(i, a)| ids[i + 1..].iter().all(|b| a != b))
}

fn pending_gray_choice(r: &Run) -> Vec<CardId> {
    let rw = r.rewards.as_ref().expect("a reward");
    assert!(rw.gold.is_none() && rw.relic.is_none() && rw.incense.is_none());
    let cards = rw.cards.clone().expect("a card choice");
    assert_eq!(cards.len(), 3);
    let ids: Vec<CardId> = cards.iter().map(|c| c.id).collect();
    assert!(ids.iter().all(|id| CardId::GRAY.contains(id)), "{ids:?}");
    assert!(distinct(&ids), "three distinct cards: {ids:?}");
    ids
}

#[test]
fn tinkers_cart_60_gold_offers_three_gray_cards() {
    let mut r = at(EventId::TinkersCart);
    r.event_choose(0).unwrap();
    assert_eq!(r.gold, 99 - 60);
    pending_gray_choice(&r);
    assert_eq!(r.deck.len(), 12, "nothing joins until one is chosen");
    assert!(
        done(&r).iter().any(|l| l.contains("gray")),
        "{:?}",
        done(&r)
    );
}

#[test]
fn tinkers_cart_trade_removes_a_card_and_gives_a_random_gray_card() {
    let mut r = at(EventId::TinkersCart);
    assert_eq!(r.event_choose(1), Err(RunError::NeedsCard));
    let gone = r.deck[3].id;
    let before = r.deck.iter().filter(|c| c.id == gone).count();
    r.event_pick(1, 3).unwrap();
    assert_eq!(r.gold, 99, "the trade is free");
    assert_eq!(r.deck.len(), 12, "one out, one in");
    assert_eq!(r.deck.iter().filter(|c| c.id == gone).count(), before - 1);
    assert_eq!(gray_cards(&r).len(), 1);
    assert!(CardId::GRAY.contains(&r.deck.last().unwrap().id));
    assert!(r.rewards.is_none(), "it goes straight into the deck");
}

#[test]
fn lost_and_found_rummage_gives_a_gray_card_half_the_time_for_a_seed() {
    let mut found = 0;
    for bits in 0..60 {
        let mut r = at(EventId::LostAndFound);
        r.seed = crate::seed::Seed::from_bits(bits);
        r.event_choose(0).unwrap();
        assert_eq!((r.gold, r.hp), (99, 70), "rummaging is free");
        let grays = gray_cards(&r).len();
        assert_eq!(r.deck.len(), 12 + grays);
        assert!(grays <= 1);
        found += grays;
    }
    assert!((15..=45).contains(&found), "about half find one: {found}");
}

#[test]
fn lost_and_found_pays_10_percent_hp_for_a_choice_of_three() {
    let mut r = at(EventId::LostAndFound);
    r.event_choose(1).unwrap();
    assert_eq!((r.hp, r.max_hp), (70 - 7, 70));
    pending_gray_choice(&r);
    assert_eq!(r.deck.len(), 12);
}

#[test]
fn strangers_ledger_gives_a_gray_choice_and_a_doubt_or_two_gray_cards_and_a_gnaw() {
    let mut r = at(EventId::StrangersLedger);
    r.event_choose(0).unwrap();
    pending_gray_choice(&r);
    assert_eq!(r.deck.len(), 13);
    assert_eq!(r.deck.last().unwrap().id, CardId::Doubt);
    assert!(gray_cards(&r).is_empty());

    let mut r = at(EventId::StrangersLedger);
    r.event_choose(1).unwrap();
    assert!(r.rewards.is_none());
    assert_eq!(r.deck.len(), 12 + 2 + 1);
    assert_eq!(r.deck.last().unwrap().id, CardId::Gnaw);
    let grays = gray_cards(&r);
    assert_eq!(grays.len(), 2);
    assert!(distinct(&grays));
}

#[test]
fn auction_gives_two_random_gray_cards_for_120_gold_or_one_rare_for_20_percent_max_hp() {
    let mut r = at(EventId::Auction);
    r.gold = 200;
    r.event_choose(0).unwrap();
    assert_eq!(r.gold, 80);
    assert_eq!(r.deck.len(), 14);
    let grays = gray_cards(&r);
    assert_eq!(grays.len(), 2);
    assert!(distinct(&grays));

    for bits in 0..40 {
        let mut r = at(EventId::Auction);
        r.seed = crate::seed::Seed::from_bits(bits);
        r.event_choose(1).unwrap();
        assert_eq!((r.max_hp, r.gold), (70 - 14, 99));
        assert!(r.hp <= r.max_hp);
        let grays = gray_cards(&r);
        assert_eq!(grays.len(), 1);
        assert_eq!(
            grays[0].rarity(),
            crate::card::CardRarity::Rare,
            "{grays:?}"
        );
        assert_eq!(r.deck.len(), 13);
    }
}

#[test]
fn gray_events_are_grayed_out_when_you_cannot_pay() {
    let mut r = at(EventId::TinkersCart);
    r.gold = 59;
    assert!(!r.event_options()[0].1);
    assert_eq!(r.event_choose(0), Err(RunError::Unavailable));
    assert_eq!((r.gold, r.rewards.is_none()), (59, true));
    assert!(r.event_options()[2].1, "walking on is always possible");
    r.deck = vec![CardRef::new(CardId::Brand)];
    assert!(!r.event_options()[1].1, "nothing to remove but a Brand");

    let mut r = at(EventId::LostAndFound);
    r.hp = 7;
    assert!(!r.event_options()[1].1);
    assert!(r.event_options()[0].1, "rummaging is free");

    let mut r = at(EventId::Auction);
    r.gold = 119;
    assert!(!r.event_options()[0].1);
    assert!(r.event_options()[1].1);
    assert_eq!(r.event_choose(0), Err(RunError::Unavailable));
    assert_eq!(r.deck.len(), 12);
}

#[test]
fn gray_random_never_repeats_a_card() {
    for bits in 0..50 {
        let mut rng = crate::seed::Seed::from_bits(bits).stream(Stream::Events);
        let two = gray_random(&mut rng, 2, false);
        assert_eq!(two.len(), 2);
        assert!(distinct(&two), "seed {bits}");
    }
    let mut rng = crate::seed::Seed::from_bits(1).stream(Stream::Events);
    // More than there are: everything once, no panic.
    let all = gray_random(&mut rng, 40, false);
    assert_eq!(all.len(), CardId::GRAY.len());
    assert!(distinct(&all));
    let rare = gray_random(&mut rng, 40, true);
    assert!(!rare.is_empty() && rare.len() < CardId::GRAY.len());
    assert!(distinct(&rare));
    assert!(
        rare.iter()
            .all(|c| c.rarity() == crate::card::CardRarity::Rare)
    );
}

#[test]
fn the_auction_is_rarer_and_the_other_gray_events_are_common() {
    assert_eq!(EventId::Auction.weight(), 2);
    for id in [
        EventId::TinkersCart,
        EventId::LostAndFound,
        EventId::StrangersLedger,
    ] {
        assert_eq!(id.weight(), 10);
    }
}

#[test]
fn a_gray_choice_from_an_event_can_be_claimed_or_left_behind() {
    let mut r = at(EventId::LostAndFound);
    r.event_choose(1).unwrap();
    let ids = pending_gray_choice(&r);
    r.claim_card(1).unwrap();
    assert_eq!(r.deck.last().unwrap().id, ids[1]);
    assert!(r.rewards.is_none());
    r.leave_event().unwrap();
    assert!(r.room.is_none());

    // Skipping: the price is paid, nothing joins, and the run walks on.
    let mut r = at(EventId::LostAndFound);
    r.event_choose(1).unwrap();
    r.leave_rewards();
    r.leave_event().unwrap();
    assert_eq!((r.deck.len(), r.hp), (12, 63));
    assert!(r.rewards.is_none() && r.room.is_none());
}

/// How many variants the enum has besides the test-only probes. Update with `ordinal`.
const VARIANT_COUNT: usize = 13;

/// Position of `id` among the real variants. The match is exhaustive, so the compiler
/// asks for an arm when a variant is added; add it to `ALL` too.
fn ordinal(id: EventId) -> Option<usize> {
    match id {
        EventId::KnuckleboneHag => Some(0),
        EventId::WickShrine => Some(1),
        EventId::MirrorPool => Some(2),
        EventId::PaleTithe => Some(3),
        EventId::LampInTheReeds => Some(4),
        EventId::FogPeddler => Some(5),
        EventId::HungryReeds => Some(6),
        EventId::SleepersBed => Some(7),
        EventId::FacelessSmith => Some(8),
        EventId::TinkersCart => Some(9),
        EventId::LostAndFound => Some(10),
        EventId::StrangersLedger => Some(11),
        EventId::Auction => Some(12),
    }
}

#[test]
fn every_variant_is_in_all_once() {
    assert_eq!(
        EventId::ALL.len(),
        VARIANT_COUNT,
        "ALL and the variants differ in number"
    );
    let mut seen: Vec<usize> = EventId::ALL
        .iter()
        .map(|id| ordinal(*id).unwrap_or_else(|| panic!("{id:?} is a test-only variant in ALL")))
        .collect();
    seen.sort_unstable();
    assert_eq!(
        seen,
        (0..VARIANT_COUNT).collect::<Vec<_>>(),
        "a variant is missing or doubled in ALL"
    );
}
