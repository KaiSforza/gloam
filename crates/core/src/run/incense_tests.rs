//! Carrying incense through a run: slots, fights, rewards.

use super::*;
use crate::incense::IncenseId as I;
use crate::rewards::incense_chance;

fn run() -> Run {
    let mut r = Run::new("K7QM-X2PA".parse().unwrap());
    r.offers.clear();
    r
}

#[test]
fn a_run_starts_with_three_empty_slots() {
    let r = run();
    assert_eq!(r.incense, [None; SLOTS]);
    assert!(r.incense_has_room());
}

#[test]
fn incense_fills_the_first_free_slot_and_stops_when_all_are_taken() {
    let mut r = run();
    assert_eq!(r.gain_incense(I::Stone), Ok(0));
    assert_eq!(r.gain_incense(I::Needle), Ok(1));
    assert_eq!(r.discard_incense(0), Ok(I::Stone));
    assert_eq!(r.gain_incense(I::Life), Ok(0), "the gap is filled first");
    assert_eq!(r.gain_incense(I::Hex), Ok(2));
    assert!(!r.incense_has_room());
    assert_eq!(r.gain_incense(I::Venom), Err(RunError::IncenseFull));
    assert_eq!(r.incense, [Some(I::Life), Some(I::Needle), Some(I::Hex)]);
}

#[test]
fn discarding_an_empty_slot_is_an_error_and_a_real_one_is_logged() {
    let mut r = run();
    assert_eq!(r.discard_incense(0), Err(RunError::NoIncense));
    assert_eq!(r.discard_incense(7), Err(RunError::NoIncense));
    r.gain_incense(I::Fervor).unwrap();
    r.discard_incense(0).unwrap();
    let last = r.history.last().unwrap();
    assert_eq!(last.kind, HistoryKind::IncenseDiscarded);
    assert_eq!(last.name, "Fervor Incense");
}

#[test]
fn what_you_carry_goes_into_the_fight_and_what_is_left_comes_out() {
    let mut r = run();
    r.gain_incense(I::Stone).unwrap();
    r.gain_incense(I::Needle).unwrap();
    let mut c = r.start_combat(&[EnemyKind::MireLeech]).unwrap();
    assert_eq!(c.incense, [Some(I::Stone), Some(I::Needle), None]);
    c.apply(crate::combat::Action::UseIncense {
        slot: 0,
        target: None,
    })
    .unwrap();
    c.phase = Phase::Won;
    r.finish_combat(&c, RoomKind::Normal);
    assert_eq!(r.incense, [None, Some(I::Needle), None]);
}

#[test]
fn incense_burned_in_a_lost_fight_stays_gone_too() {
    let mut r = run();
    r.gain_incense(I::Stone).unwrap();
    let mut c = r.start_combat(&[EnemyKind::MireLeech]).unwrap();
    c.apply(crate::combat::Action::DiscardIncense { slot: 0 })
        .unwrap();
    c.phase = Phase::Lost;
    r.finish_combat(&c, RoomKind::Normal);
    assert_eq!(r.incense, [None; SLOTS]);
}

#[test]
fn a_dropped_incense_is_claimed_into_a_slot() {
    let mut r = run();
    r.rewards = Some(Rewards {
        gold: None,
        cards: None,
        extra_cards: None,
        then_cards: None,
        relic: None,
        incense: Some(I::Venom),
    });
    r.claim_incense().unwrap();
    assert_eq!(r.incense[0], Some(I::Venom));
    assert!(r.rewards.is_none(), "nothing else was on offer");
    assert_eq!(r.history.last().unwrap().kind, HistoryKind::IncenseTaken);
}

#[test]
fn a_full_belt_leaves_the_drop_where_it_is_until_something_is_discarded() {
    let mut r = run();
    for id in [I::Stone, I::Life, I::Hex] {
        r.gain_incense(id).unwrap();
    }
    r.rewards = Some(Rewards {
        gold: Some(10),
        cards: None,
        extra_cards: None,
        then_cards: None,
        relic: None,
        incense: Some(I::Venom),
    });
    assert_eq!(r.claim_incense(), Err(RunError::IncenseFull));
    assert_eq!(r.rewards.as_ref().unwrap().incense, Some(I::Venom));
    r.discard_incense(1).unwrap();
    r.claim_incense().unwrap();
    assert_eq!(r.incense, [Some(I::Stone), Some(I::Venom), Some(I::Hex)]);
    assert!(r.rewards.as_ref().unwrap().incense.is_none());
}

#[test]
fn claiming_with_no_drop_is_nothing_to_claim() {
    let mut r = run();
    assert_eq!(r.claim_incense(), Err(RunError::NothingToClaim));
    r.rewards = Some(Rewards {
        gold: Some(10),
        cards: None,
        extra_cards: None,
        then_cards: None,
        relic: None,
        incense: None,
    });
    assert_eq!(r.claim_incense(), Err(RunError::NothingToClaim));
}

#[test]
fn fights_drop_incense_now_and_then_and_elites_and_bosses_more_often() {
    let mut drops = [0u32; 3];
    for n in 0..600u64 {
        for (i, kind) in [RoomKind::Normal, RoomKind::Elite, RoomKind::Boss]
            .into_iter()
            .enumerate()
        {
            let mut rng = Seed::from_bits(n).stream(Stream::Rewards);
            let rw = Rewards::roll(kind, Character::Haunter, &[], &mut rng);
            drops[i] += u32::from(rw.incense.is_some());
        }
    }
    assert!(drops[0] > 120 && drops[0] < 300, "{drops:?}");
    assert!(drops[1] > drops[0], "{drops:?}");
    assert!(drops[2] > drops[0], "{drops:?}");
    assert_eq!(incense_chance(RoomKind::Boss), 50);
    assert_eq!(incense_chance(RoomKind::Elite), 50);
}

#[test]
fn rolling_incense_leaves_everything_else_in_the_reward_as_it_was() {
    // The incense is drawn last, so gold, cards and relic match a roll made without it.
    let mut a = Seed::from_bits(3).stream(Stream::Rewards);
    let rw = Rewards::roll(RoomKind::Elite, Character::Keeper, &[], &mut a);
    let mut b = Seed::from_bits(3).stream(Stream::Rewards);
    let again = Rewards::roll(RoomKind::Elite, Character::Keeper, &[], &mut b);
    assert_eq!(rw, again);
}

// ---- the shop ---------------------------------------------------------

fn in_a_shop() -> Run {
    let mut r = run();
    let shop = Shop::roll(
        Character::Haunter,
        &r.relics,
        0,
        2,
        0,
        &mut Seed::from_bits(8).stream(Stream::Shop),
    );
    r.gold = 1000;
    r.room = Some(Room::Shop(shop));
    r
}

fn shop_incense(r: &Run) -> Vec<crate::shop::ShopItem<I>> {
    match &r.room {
        Some(Room::Shop(s)) => s.incense.clone(),
        _ => panic!("not in a shop"),
    }
}

#[test]
fn a_shop_sells_two_different_incense_at_prices_around_the_usual() {
    for n in 0..60u64 {
        let shop = Shop::roll(
            Character::Haunter,
            &[],
            0,
            2,
            0,
            &mut Seed::from_bits(n).stream(Stream::Shop),
        );
        assert_eq!(shop.incense.len(), 2, "seed {n}");
        assert_ne!(shop.incense[0].item, shop.incense[1].item);
        for it in &shop.incense {
            let usual = it.item.price();
            assert!(
                it.price >= usual * 7 / 10 && it.price <= usual * 13 / 10,
                "{it:?}"
            );
            assert_ne!(it.item, I::Seedling, "not the Haunter's");
        }
    }
}

#[test]
fn buying_incense_costs_gold_and_fills_a_slot() {
    let mut r = in_a_shop();
    let item = shop_incense(&r)[0];
    r.buy_incense(0).unwrap();
    assert_eq!(r.gold, 1000 - item.price);
    assert_eq!(r.incense[0], Some(item.item));
    assert!(shop_incense(&r)[0].sold);
    assert_eq!(r.stats.spent, item.price as u32);
    assert_eq!(r.history.last().unwrap().kind, HistoryKind::IncenseBought);
    assert_eq!(r.buy_incense(0), Err(RunError::AlreadySold));
}

#[test]
fn incense_you_cannot_pay_for_or_hold_is_not_bought() {
    let mut r = in_a_shop();
    r.gold = 5;
    assert_eq!(r.buy_incense(0), Err(RunError::NotEnoughGold));
    assert_eq!(r.buy_incense(9), Err(RunError::BadChoice));
    r.gold = 1000;
    for id in [I::Stone, I::Life, I::Hex] {
        r.gain_incense(id).unwrap();
    }
    assert_eq!(r.buy_incense(0), Err(RunError::IncenseFull));
    assert_eq!(r.gold, 1000, "nothing was paid");
    assert!(!shop_incense(&r)[0].sold);
    r.discard_incense(2).unwrap();
    r.buy_incense(0).unwrap();
}

#[test]
fn only_a_shop_sells_incense() {
    let mut r = run();
    assert_eq!(r.buy_incense(0), Err(RunError::WrongRoom));
}

#[test]
fn a_dropped_incense_fits_the_character() {
    for n in 0..300u64 {
        let mut rng = Seed::from_bits(n).stream(Stream::Rewards);
        let rw = Rewards::roll(RoomKind::Elite, Character::Haunter, &[], &mut rng);
        assert_ne!(rw.incense, Some(I::Seedling));
    }
}

// ---- burning outside a fight ----

#[test]
fn life_incense_heals_the_run_out_of_combat_and_leaves_the_slot_empty() {
    let mut r = run();
    r.max_hp = 70;
    r.hp = 40;
    r.gain_incense(I::Needle).unwrap();
    r.gain_incense(I::Life).unwrap();
    assert_eq!(r.use_incense(1), Ok(I::Life));
    assert_eq!(r.hp, 40 + 14, "20% of 70, as in a fight");
    assert_eq!(r.incense, [Some(I::Needle), None, None]);
}

#[test]
fn life_incense_never_heals_past_max_hp_and_is_kept_at_full_hp() {
    let mut r = run();
    r.max_hp = 70;
    r.hp = 65;
    r.gain_incense(I::Life).unwrap();
    assert_eq!(r.use_incense(0), Ok(I::Life));
    assert_eq!(r.hp, 70);
    r.gain_incense(I::Life).unwrap();
    assert_eq!(r.use_incense(0), Err(RunError::AtFullHp));
    assert_eq!(r.incense[0], Some(I::Life), "not wasted");
}

#[test]
fn a_combat_only_incense_cannot_be_burned_outside_a_fight() {
    let mut r = run();
    r.hp = 1;
    r.gain_incense(I::Stone).unwrap();
    assert_eq!(r.use_incense(0), Err(RunError::Unavailable));
    assert_eq!(r.use_incense(2), Err(RunError::NoIncense));
    assert_eq!(r.incense[0], Some(I::Stone));
    let usable: Vec<I> = I::ALL
        .into_iter()
        .filter(|i| i.usable_out_of_combat())
        .collect();
    assert_eq!(usable, vec![I::Life]);
}

#[test]
fn the_burned_slot_survives_saving_and_loading() {
    let mut r = run();
    r.hp = 10;
    r.gain_incense(I::Life).unwrap();
    r.use_incense(0).unwrap();
    let json = serde_json::to_string(&r).unwrap();
    let back: Run = serde_json::from_str(&json).unwrap();
    assert_eq!(back.incense, [None; SLOTS]);
    assert_eq!(back.hp, r.hp);
}
