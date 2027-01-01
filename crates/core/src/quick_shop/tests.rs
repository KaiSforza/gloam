use super::*;
use crate::card::{CardId, CardRarity};
use crate::character::Character;
use crate::incense::{IncenseId, SLOTS};
use crate::run::{Room, Run, RunError, RunMode};
use crate::seed::{Seed, Stream};

fn quick_run(seed: &str) -> Run {
    let mut r = Run::with_mode(seed.parse().unwrap(), Character::Haunter, RunMode::Quick);
    r.offers.clear();
    r.quick_pool.clear();
    r
}

fn rng(n: u64) -> Rng {
    Seed::from_bits(n).stream(Stream::Shop)
}

/// A shop with exactly these offers, rolled for `r`, standing in the room.
fn stand_in(r: &mut Run, kinds: &[OfferKind]) {
    let mut offers = Vec::new();
    for &kind in kinds {
        let mut offer = roll_offer(r, kind, &mut rng(9)).expect("usable");
        offer.taken = false;
        offers.push(offer);
    }
    r.room = Some(Room::QuickShop(QuickShop { offers, taken: 0 }));
}

fn shop(r: &Run) -> &QuickShop {
    match &r.room {
        Some(Room::QuickShop(s)) => s,
        other => panic!("not in the quick shop: {other:?}"),
    }
}

#[test]
fn six_different_kinds_are_offered() {
    let r = quick_run("K7QM-X2PA");
    for n in 0..40 {
        let s = QuickShop::roll(&r, &mut rng(n));
        assert_eq!(s.offers.len(), SHOP_OFFERS);
        assert_eq!(s.taken, 0);
        let mut kinds: Vec<_> = s.offers.iter().map(|o| o.kind).collect();
        kinds.dedup();
        for (i, k) in kinds.iter().enumerate() {
            assert!(!kinds[..i].contains(k), "{k:?} twice for seed {n}");
        }
        assert!(s.offers.iter().all(|o| !o.taken));
    }
}

#[test]
fn offers_carry_what_their_kind_rolled() {
    let r = quick_run("K7QM-X2PA");
    for n in 0..40 {
        for o in QuickShop::roll(&r, &mut rng(n)).offers {
            match o.kind {
                OfferKind::Relic => {
                    let relic = o.relic.expect("a relic");
                    assert!(matches!(relic.rarity(), Rarity::Uncommon | Rarity::Rare));
                    assert!(!r.relics.contains(&relic));
                }
                OfferKind::RareCards => {
                    assert_eq!(o.cards.len(), 3);
                    assert!(o.cards.iter().all(|c| c.id.rarity() == CardRarity::Rare));
                }
                OfferKind::TwoCards => {
                    assert_eq!(o.cards.len(), 2);
                    assert!(
                        o.cards
                            .iter()
                            .all(|c| c.id.rarity() == CardRarity::Uncommon)
                    );
                }
                OfferKind::Incense => assert!(o.incense.is_some()),
                _ => {}
            }
        }
    }
}

#[test]
fn the_same_seed_gives_the_same_offers() {
    let r = quick_run("K7QM-X2PA");
    assert_eq!(
        QuickShop::roll(&r, &mut rng(3)),
        QuickShop::roll(&r, &mut rng(3))
    );
    let differs =
        (0..20).any(|n| QuickShop::roll(&r, &mut rng(n)) != QuickShop::roll(&r, &mut rng(3)));
    assert!(differs, "different seeds should differ");
}

#[test]
fn entering_the_quick_shop_node_rolls_it_from_the_run_seed() {
    let mut r = quick_run("K7QM-X2PA");
    r.position = Some(1);
    r.room = None;
    assert_eq!(r.enter_node(2), Ok(crate::map::NodeKind::Shop));
    let want = QuickShop::roll(
        &r,
        &mut r.seed.stream_n(
            Stream::Shop,
            crate::seed::keys::QUICK_SHOP + r.act * crate::seed::keys::ACT_STRIDE + 2,
        ),
    );
    assert_eq!(shop(&r), &want);
}

#[test]
fn unusable_offers_are_not_drawn() {
    // Nothing to upgrade, no free incense slot, only Eternal cards to remove.
    let mut r = quick_run("K7QM-X2PA");
    for c in &mut r.deck {
        c.upgraded = true;
    }
    r.incense = [Some(IncenseId::roll(Character::Haunter, &mut rng(1))); SLOTS];
    let eternal = r.deck.iter().filter(|c| !c.removable()).count();
    if eternal == 0 {
        // The starter deck may have none: swap in cards that cannot be removed.
        r.deck = CardId::ALL
            .into_iter()
            .map(CardRef::new)
            .filter(|c| !c.removable())
            .collect();
        for c in &mut r.deck {
            c.upgraded = true;
        }
    } else {
        r.deck.retain(|c| !c.removable());
    }
    assert!(!r.deck.is_empty(), "the test needs an Eternal card");
    assert!(!r.has_upgradable_card());
    for n in 0..40 {
        let s = QuickShop::roll(&r, &mut rng(n));
        let kinds: Vec<_> = s.offers.iter().map(|o| o.kind).collect();
        for banned in [
            OfferKind::RandomUpgrade,
            OfferKind::PickUpgrade,
            OfferKind::Incense,
            OfferKind::Removal,
        ] {
            assert!(!kinds.contains(&banned), "{banned:?} drawn for seed {n}");
        }
        assert_eq!(s.offers.len(), 5, "9 kinds minus the 4 unusable ones");
    }
}

#[test]
fn an_empty_deck_still_makes_a_shop() {
    let mut r = quick_run("K7QM-X2PA");
    r.deck.clear();
    let s = QuickShop::roll(&r, &mut rng(1));
    assert_eq!(s.offers.len(), 6, "the 6 kinds that need no deck card");
    assert!(s.offers.iter().all(|o| !o.kind.needs_deck_card()));
    assert!(s.offers.iter().all(|o| o.kind != OfferKind::RandomUpgrade));
}

#[test]
fn taking_a_relic_adds_it() {
    let mut r = quick_run("K7QM-X2PA");
    stand_in(&mut r, &[OfferKind::Relic]);
    let relic = shop(&r).offers[0].relic.unwrap();
    assert!(!r.relics.contains(&relic));
    r.take_offer(0, None).unwrap();
    assert!(r.relics.contains(&relic));
    assert!(shop(&r).offers[0].taken);
    assert_eq!(shop(&r).taken, 1);
}

#[test]
fn two_cards_adds_both() {
    let mut r = quick_run("K7QM-X2PA");
    stand_in(&mut r, &[OfferKind::TwoCards]);
    let cards = shop(&r).offers[0].cards.clone();
    let before = r.deck.len();
    r.take_offer(0, None).unwrap();
    assert_eq!(r.deck.len(), before + 2);
    assert_eq!(&r.deck[before..], &cards[..]);
}

#[test]
fn rare_cards_opens_a_card_choice() {
    let mut r = quick_run("K7QM-X2PA");
    stand_in(&mut r, &[OfferKind::RareCards, OfferKind::RareCards]);
    let cards = shop(&r).offers[0].cards.clone();
    assert_eq!(cards.len(), 3);
    r.take_offer(0, None).unwrap();
    let rw = r.rewards.clone().expect("a card choice");
    assert_eq!(rw.cards.as_deref(), Some(&cards[..]));
    assert!(rw.gold.is_none() && rw.relic.is_none());
    assert_eq!(shop(&r).taken, 1, "counted as soon as it is opened");

    // Claiming one adds it.
    let before = r.deck.len();
    r.claim_card(1).unwrap();
    assert_eq!(r.deck.len(), before + 1);
    assert_eq!(r.deck[before], cards[1]);
    assert!(r.rewards.is_none());

    // Skipping spends the offer: it does not come back.
    r.take_offer(1, None).unwrap();
    r.skip_cards().unwrap();
    assert!(r.rewards.is_none());
    assert!(shop(&r).offers[1].taken);
    assert_eq!(shop(&r).taken, 2);
    assert_eq!(r.take_offer(1, None), Err(RunError::OfferTaken));
}

#[test]
fn random_upgrade_upgrades_one_card() {
    let mut r = quick_run("K7QM-X2PA");
    stand_in(&mut r, &[OfferKind::RandomUpgrade]);
    let before = r.deck.iter().filter(|c| c.upgraded).count();
    r.take_offer(0, None).unwrap();
    assert_eq!(r.deck.iter().filter(|c| c.upgraded).count(), before + 1);
    assert_eq!(shop(&r).taken, 1);
}

#[test]
fn an_upgrade_with_nothing_to_upgrade_is_not_spent() {
    let mut r = quick_run("K7QM-X2PA");
    stand_in(&mut r, &[OfferKind::RandomUpgrade]);
    for c in &mut r.deck {
        c.upgraded = true;
    }
    let rolls = r.rolls;
    assert_eq!(r.take_offer(0, None), Err(RunError::Unavailable));
    assert_eq!(
        r.rolls, rolls,
        "a refusal is not logged, so it takes no roll"
    );
    assert_eq!(shop(&r).taken, 0);
    assert!(!shop(&r).offers[0].taken);
}

#[test]
fn pick_upgrade_and_removal_need_a_deck_card() {
    let mut r = quick_run("K7QM-X2PA");
    stand_in(&mut r, &[OfferKind::PickUpgrade, OfferKind::Removal]);
    assert_eq!(r.take_offer(0, None), Err(RunError::NeedsCard));
    assert_eq!(r.take_offer(1, None), Err(RunError::NeedsCard));
    assert_eq!(shop(&r).taken, 0, "a refusal spends nothing");

    let up = r.deck.iter().position(|c| c.upgradable()).unwrap();
    r.take_offer(0, Some(up)).unwrap();
    assert!(r.deck[up].upgraded);

    let gone = r.deck.iter().position(|c| c.removable()).unwrap();
    let card = r.deck[gone];
    let before = r.deck.len();
    r.take_offer(1, Some(gone)).unwrap();
    assert_eq!(r.deck.len(), before - 1);
    let _ = card;
    assert_eq!(shop(&r).taken, 2);
}

#[test]
fn bad_deck_choices_are_refused_without_spending_the_offer() {
    let mut r = quick_run("K7QM-X2PA");
    stand_in(&mut r, &[OfferKind::PickUpgrade, OfferKind::Removal]);
    assert_eq!(r.take_offer(0, Some(999)), Err(RunError::BadChoice));
    assert_eq!(r.take_offer(1, Some(999)), Err(RunError::BadChoice));
    r.deck[0].upgraded = true;
    assert_eq!(r.take_offer(0, Some(0)), Err(RunError::AlreadyUpgraded));
    assert_eq!(shop(&r).taken, 0);
}

#[test]
fn heal_fills_hp_and_vitality_adds_8_max_and_heals_8() {
    let mut r = quick_run("K7QM-X2PA");
    stand_in(&mut r, &[OfferKind::Heal, OfferKind::Vitality]);
    r.hp = 5;
    r.take_offer(0, None).unwrap();
    assert_eq!(r.hp, r.max_hp);

    r.hp = 10;
    let max = r.max_hp;
    r.take_offer(1, None).unwrap();
    assert_eq!(r.max_hp, max + 8);
    assert_eq!(r.hp, 18);
}

#[test]
fn incense_goes_in_a_slot() {
    let mut r = quick_run("K7QM-X2PA");
    stand_in(&mut r, &[OfferKind::Incense]);
    let id = shop(&r).offers[0].incense.unwrap();
    r.take_offer(0, None).unwrap();
    assert!(r.incense.contains(&Some(id)));
    // Full slots at the time of taking refuse it, and do not spend it.
    let mut r = quick_run("K7QM-X2PA");
    stand_in(&mut r, &[OfferKind::Incense]);
    r.incense = [Some(id); SLOTS];
    assert_eq!(r.take_offer(0, None), Err(RunError::IncenseFull));
    assert_eq!(shop(&r).taken, 0);
}

#[test]
fn a_fourth_offer_is_refused() {
    let mut r = quick_run("K7QM-X2PA");
    stand_in(
        &mut r,
        &[
            OfferKind::Heal,
            OfferKind::Vitality,
            OfferKind::TwoCards,
            OfferKind::Relic,
        ],
    );
    for i in 0..3 {
        r.take_offer(i, None).unwrap();
    }
    assert_eq!(r.take_offer(3, None), Err(RunError::ShopFull));
    assert_eq!(shop(&r).taken, 3);
    // The shop stays open until the player leaves it.
    assert!(matches!(r.room, Some(Room::QuickShop(_))));
    r.leave_room().unwrap();
    assert!(r.room.is_none());
    r.return_to_room().unwrap();
    assert_eq!(shop(&r).taken, 3);
}

#[test]
fn an_offer_cannot_be_taken_twice() {
    let mut r = quick_run("K7QM-X2PA");
    stand_in(&mut r, &[OfferKind::Heal, OfferKind::Vitality]);
    r.take_offer(0, None).unwrap();
    assert_eq!(r.take_offer(0, None), Err(RunError::OfferTaken));
    assert_eq!(r.take_offer(7, None), Err(RunError::BadChoice));
}

#[test]
fn taking_an_offer_outside_the_shop_is_refused() {
    let mut r = quick_run("K7QM-X2PA");
    assert_eq!(r.take_offer(0, None), Err(RunError::NoQuickShop));
}

#[test]
fn a_shop_saved_mid_way_resumes_exactly() {
    let mut r = quick_run("K7QM-X2PA");
    stand_in(
        &mut r,
        &[OfferKind::Heal, OfferKind::RareCards, OfferKind::Relic],
    );
    r.take_offer(0, None).unwrap();
    r.take_offer(1, None).unwrap();
    let json = serde_json::to_string(&r).unwrap();
    let mut back: Run = serde_json::from_str(&json).unwrap();
    assert_eq!(back.room, r.room);
    assert_eq!(back.rewards, r.rewards);
    back.claim_card(0).unwrap();
    back.take_offer(2, None).unwrap();
    assert_eq!(back.take_offer(0, None), Err(RunError::OfferTaken));
}
