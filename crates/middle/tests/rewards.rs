//! The ancient's offer and the spoils, driven by commands on a bare session.

use gloam_core::ancient::{Boon, Gain};
use gloam_core::card::CardRef;
use gloam_core::incense::IncenseId;
use gloam_core::quick_shop::QuickShop;
use gloam_core::relic::RelicId;
use gloam_core::rewards::Rewards;
use gloam_core::run::Room;
use gloam_core::run::RunError;
use gloam_core::seed::Seed;
use gloam_middle::command::Command;
use gloam_middle::entry::IconKind;
use gloam_middle::event::{ClaimKind, GameEvent};
use gloam_middle::session::{Screen, Session};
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

fn spoils(gold: Option<i32>, cards: Option<Vec<CardRef>>) -> Rewards {
    Rewards {
        gold,
        cards,
        extra_cards: None,
        then_cards: None,
        relic: None,
        incense: None,
    }
}

/// A run showing the rewards screen over `rewards`.
fn with_spoils(rewards: Rewards) -> S {
    let mut s = on_the_map();
    s.run.rewards = Some(rewards);
    s.rewards_open = true;
    assert_eq!(s.screen(), Screen::Rewards);
    s
}

fn two_cards(s: &S) -> Vec<CardRef> {
    vec![
        CardRef::from(s.run.deck[0].id),
        CardRef::from(s.run.deck[5].id),
    ]
}

fn notice_is(s: &S, e: RunError) {
    assert_eq!(s.notice.as_deref(), Some(run_error_text(e)));
}

#[test]
fn taking_a_boon_applies_it_and_closes_the_offer() {
    let mut s = on_the_map();
    s.run.offers = vec![Boon::gift(Gain::Gold(40))];
    assert_eq!(s.screen(), Screen::Ancient);
    let gold = s.run.gold;
    let events = s.apply(Command::Boon(0));
    assert!(events.is_empty());
    assert_eq!(s.run.gold, gold + 40);
    assert!(s.run.offers.is_empty());
    assert_eq!(s.screen(), Screen::Map);
    assert!(s.notice.is_none());
}

#[test]
fn a_boon_that_is_a_card_choice_opens_the_rewards() {
    let mut s = on_the_map();
    s.run.offers = vec![Boon::gift(Gain::CardChoice(None))];
    s.apply(Command::Boon(0));
    assert!(s.run.rewards.is_some());
    assert!(s.rewards_open);
    assert_eq!(s.screen(), Screen::Rewards);
}

#[test]
fn a_boon_that_is_not_offered_leaves_a_notice_and_the_offer() {
    let mut s = on_the_map();
    s.run.offers = vec![Boon::gift(Gain::Gold(40))];
    let events = s.apply(Command::Boon(3));
    assert!(events.is_empty());
    notice_is(&s, RunError::BadChoice);
    assert_eq!(s.run.offers.len(), 1);
    assert_eq!(s.screen(), Screen::Ancient);
}

#[test]
fn claiming_the_gold_reports_it_and_a_second_try_is_refused() {
    let mut s = with_spoils(spoils(
        Some(15),
        Some(vec![CardRef::from(gloam_core::card::CardId::ALL[0])]),
    ));
    let gold = s.run.gold;
    let events = s.apply(Command::Gold);
    assert_eq!(
        events,
        [GameEvent::Claimed {
            kind: ClaimKind::Gold(15),
            index: 0
        }]
    );
    assert_eq!(s.run.gold, gold + 15);
    assert_eq!(s.screen(), Screen::Rewards, "the cards are still there");
    let events = s.apply(Command::Gold);
    assert!(events.is_empty());
    notice_is(&s, RunError::NothingToClaim);
    assert_eq!(s.run.gold, gold + 15);
}

#[test]
fn claiming_the_last_reward_empties_the_screen() {
    let mut s = with_spoils(spoils(Some(15), None));
    s.apply(Command::Gold);
    assert!(s.run.rewards.is_none());
    assert_eq!(s.screen(), Screen::Map);
}

#[test]
fn the_card_picker_opens_and_closes() {
    let mut s = with_spoils(spoils(
        None,
        Some(vec![CardRef::from(gloam_core::card::CardId::ALL[0])]),
    ));
    assert!(!s.cards_open());
    assert!(s.apply(Command::RewardCards).is_empty());
    assert!(s.reward_cards_open && s.cards_open());
    assert!(s.apply(Command::CloseCards).is_empty());
    assert!(!s.reward_cards_open && !s.cards_open());
    assert_eq!(s.screen(), Screen::Rewards);
}

#[test]
fn the_picker_counts_as_open_only_over_cards() {
    let mut s = with_spoils(spoils(Some(5), None));
    s.apply(Command::RewardCards);
    assert!(s.reward_cards_open);
    assert!(!s.cards_open(), "no cards to pick from");
}

#[test]
fn taking_a_card_adds_it_to_the_deck_and_shuts_the_picker() {
    let mut s = with_spoils(spoils(None, None));
    let cards = two_cards(&s);
    s.run.rewards = Some(spoils(None, Some(cards.clone())));
    s.apply(Command::RewardCards);
    let deck = s.run.deck.len();
    let events = s.apply(Command::RewardCard(1));
    assert_eq!(
        events,
        [GameEvent::Claimed {
            kind: ClaimKind::Card(cards[1]),
            index: 1
        }]
    );
    assert_eq!(s.run.deck.len(), deck + 1);
    assert_eq!(s.run.deck.last().copied(), Some(cards[1]));
    assert!(!s.reward_cards_open);
    assert!(s.run.rewards.is_none());
}

#[test]
fn a_card_that_is_not_on_offer_is_refused_and_the_picker_still_closes() {
    let mut s = with_spoils(spoils(None, None));
    let cards = two_cards(&s);
    s.run.rewards = Some(spoils(None, Some(cards)));
    s.apply(Command::RewardCards);
    let deck = s.run.deck.len();
    let events = s.apply(Command::RewardCard(7));
    assert!(events.is_empty());
    notice_is(&s, RunError::BadChoice);
    assert_eq!(s.run.deck.len(), deck);
    assert!(!s.reward_cards_open, "shut before the claim is tried");
    assert!(s.run.rewards.is_some());
}

#[test]
fn gold_instead_of_a_card_needs_the_relic_that_pays_it() {
    let mut s = with_spoils(spoils(None, None));
    let cards = two_cards(&s);
    s.run.rewards = Some(spoils(None, Some(cards)));
    let gold = s.run.gold;
    let events = s.apply(Command::RewardGoldInstead);
    assert!(events.is_empty());
    notice_is(&s, RunError::BadChoice);
    assert_eq!(s.run.gold, gold);

    s.run.relics.push(RelicId::ThriftyScribe);
    let pay = s.run.gold_for_skipping_cards();
    assert!(pay > 0);
    s.notice = None;
    let events = s.apply(Command::RewardGoldInstead);
    assert_eq!(
        events,
        [GameEvent::Claimed {
            kind: ClaimKind::Gold(pay),
            index: 0
        }]
    );
    assert_eq!(s.run.gold, gold + pay);
    assert!(s.run.rewards.is_none());
    assert!(s.notice.is_none());
}

#[test]
fn claiming_the_relic_gives_it_and_a_second_try_is_refused() {
    let mut s = with_spoils(Rewards {
        relic: Some(RelicId::ThriftyScribe),
        ..spoils(Some(9), None)
    });
    let events = s.apply(Command::RewardRelic);
    assert_eq!(
        events,
        [GameEvent::Claimed {
            kind: ClaimKind::Relic,
            index: 0
        }]
    );
    assert!(s.run.relics.contains(&RelicId::ThriftyScribe));
    assert!(s.run.rewards.as_ref().unwrap().relic.is_none());
    let events = s.apply(Command::RewardRelic);
    assert!(events.is_empty());
    notice_is(&s, RunError::NothingToClaim);
}

#[test]
fn claiming_the_incense_fills_a_slot_and_a_full_belt_refuses() {
    let mut s = with_spoils(Rewards {
        incense: Some(IncenseId::Venom),
        ..spoils(Some(9), None)
    });
    let events = s.apply(Command::RewardIncense);
    assert_eq!(
        events,
        [GameEvent::Claimed {
            kind: ClaimKind::Incense,
            index: 0
        }]
    );
    assert_eq!(s.run.incense[0], Some(IncenseId::Venom));

    let mut full = with_spoils(Rewards {
        incense: Some(IncenseId::Venom),
        ..spoils(Some(9), None)
    });
    for id in [IncenseId::Stone, IncenseId::Life, IncenseId::Hex] {
        full.run.gain_incense(id).unwrap();
    }
    let events = full.apply(Command::RewardIncense);
    assert!(events.is_empty());
    assert!(full.notice.is_some());
    assert_eq!(
        full.run.rewards.as_ref().unwrap().incense,
        Some(IncenseId::Venom)
    );
}

#[test]
fn proceeding_walks_away_from_the_spoils() {
    let mut s = with_spoils(spoils(Some(9), None));
    s.reward_cards_open = true;
    assert!(s.apply(Command::Proceed).is_empty());
    assert!(!s.rewards_open && !s.reward_cards_open);
    assert!(s.run.rewards.is_some(), "kept for later on the map");
    assert_eq!(s.screen(), Screen::Map);
}

#[test]
fn proceeding_from_the_quick_shop_spends_what_was_left() {
    let mut s = with_spoils(spoils(Some(9), None));
    s.run.room = Some(Room::QuickShop(QuickShop {
        offers: Vec::new(),
        taken: 1,
    }));
    s.apply(Command::Proceed);
    assert!(!s.rewards_open);
    assert!(s.run.rewards.is_none());
    assert_eq!(s.screen(), Screen::QuickShop);
}

#[test]
fn reviewing_the_rewards_opens_them_again_with_the_picker_shut() {
    let mut s = with_spoils(spoils(Some(9), None));
    s.apply(Command::Proceed);
    s.reward_cards_open = true;
    assert!(s.apply(Command::ReviewRewards).is_empty());
    assert!(s.rewards_open && !s.reward_cards_open);
    assert_eq!(s.screen(), Screen::Rewards);

    // With nothing left there is nothing to review.
    s.run.rewards = None;
    s.apply(Command::ReviewRewards);
    assert!(!s.rewards_open);
}

#[test]
fn other_commands_are_left_alone() {
    let mut s = with_spoils(spoils(Some(9), None));
    let (gold, hp, rewards) = (s.run.gold, s.run.hp, s.run.rewards.clone());
    // The settings are a screen's own: the session does nothing.
    assert!(s.apply(Command::OpenSettings).is_empty());
    assert_eq!(
        (s.run.gold, s.run.hp, s.run.rewards.clone()),
        (gold, hp, rewards)
    );
    assert!(s.rewards_open && s.notice.is_none());
}

#[test]
fn the_rewards_and_victory_screens_offer_these_entries() {
    let mut s = with_spoils(Rewards {
        relic: Some(RelicId::ThriftyScribe),
        incense: Some(IncenseId::Venom),
        ..spoils(Some(15), None)
    });
    let cards = two_cards(&s);
    s.run.rewards.as_mut().unwrap().cards = Some(cards);
    let mut got = Vec::new();
    let mut note = |label: &str, s: &S| {
        let titles: Vec<String> = s
            .entries()
            .into_iter()
            .map(|e| e.full_title(&|_| '*'))
            .collect();
        got.push(format!("{label}: {}", titles.join(" | ")));
    };
    note("rewards", &s);
    let icons: Vec<_> = s.entries().into_iter().filter_map(|e| e.icon).collect();
    assert_eq!(
        icons,
        [
            IconKind::Gold,
            IconKind::Deck,
            IconKind::Incense(IncenseId::Venom),
            IconKind::Relic(RelicId::ThriftyScribe)
        ]
    );
    s.apply(Command::RewardCards);
    note("picker", &s);
    s.apply(Command::CloseCards);
    s.run.rewards = None;
    s.run.won = true;
    s.run.act_complete = true;
    s.run.room = None;
    assert_eq!(s.screen(), Screen::Victory);
    note("victory", &s);
    assert_eq!(got.join("\n"), EXPECTED_ENTRIES);
}

/// The titles as the app gave them before the entries moved here (every lead icon
/// is a *, for the front end draws them; a relic's or incense's own icon is a `*`, for the
/// front end draws that one).
const EXPECTED_ENTRIES: &str = "rewards: * 15 gold | * Add a card to your deck | \
* Venom Incense | * Relic: Thrifty Scribe | Continue to the map\n\
picker: Cut  [1] | Shroud  [1] | Back\n\
victory: Finish the run";
