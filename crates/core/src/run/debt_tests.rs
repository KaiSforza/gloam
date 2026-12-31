//! Debt: owed gold is settled when a fight is won, and never otherwise.

use super::*;

fn ready() -> Run {
    let mut r = Run::new("K7QM-X2PA".parse().unwrap());
    r.offers.clear();
    r
}

/// A fight of `r` with `debt` owed and `extra` gold earned in it, ended as `phase`.
fn fought(r: &mut Run, debt: i32, extra: i32, phase: Phase) -> (Combat, Option<DebtPaid>) {
    let mut c = r.start_combat(&[EnemyKind::MireLeech]).unwrap();
    c.player.statuses.add(Status::Debt, debt);
    c.gold_gained = extra;
    c.phase = phase;
    let paid = r.finish_combat(&c, RoomKind::Normal);
    (c, paid)
}

/// What the fight's own gold would be without any debt.
fn plain_reward(r: &Run) -> i32 {
    let mut r = r.clone();
    let (_, paid) = fought(&mut r, 0, 0, Phase::Won);
    assert_eq!(paid, None);
    r.rewards.unwrap().gold.unwrap()
}

#[test]
fn debt_is_paid_from_the_fights_gold_first() {
    let mut r = ready();
    let reward = plain_reward(&r);
    let purse = r.gold;
    let (_, paid) = fought(&mut r, reward - 1, 0, Phase::Won);
    assert_eq!(
        paid,
        Some(DebtPaid {
            from_reward: reward - 1,
            from_purse: 0,
            forgiven: 0
        })
    );
    assert_eq!(r.rewards.as_ref().unwrap().gold, Some(1));
    assert_eq!(r.gold, purse, "the purse is not touched");
}

#[test]
fn the_gold_earned_in_the_fight_pays_too() {
    let mut r = ready();
    let reward = plain_reward(&r);
    let (_, paid) = fought(&mut r, reward + 10, 25, Phase::Won);
    assert_eq!(paid.unwrap().from_reward, reward + 10);
    assert_eq!(r.rewards.as_ref().unwrap().gold, Some(15));
}

#[test]
fn what_the_reward_cannot_cover_comes_out_of_the_purse() {
    let mut r = ready();
    let reward = plain_reward(&r);
    let purse = r.gold;
    let (_, paid) = fought(&mut r, reward + 12, 0, Phase::Won);
    assert_eq!(
        paid,
        Some(DebtPaid {
            from_reward: reward,
            from_purse: 12,
            forgiven: 0
        })
    );
    assert_eq!(
        r.rewards.as_ref().unwrap().gold,
        None,
        "nothing is left to claim"
    );
    assert_eq!(r.gold, purse - 12);
}

#[test]
fn the_unpaid_rest_is_forgiven_and_gold_never_goes_below_zero() {
    let mut r = ready();
    let reward = plain_reward(&r);
    r.gold = 5;
    let (_, paid) = fought(&mut r, reward + 5 + 40, 0, Phase::Won);
    let paid = paid.unwrap();
    assert_eq!(
        (paid.from_reward, paid.from_purse, paid.forgiven),
        (reward, 5, 40)
    );
    assert_eq!(paid.total(), reward + 45);
    assert_eq!(r.gold, 0);
    // It costs no HP, and the next fight starts clean.
    let hp = r.hp;
    let max = r.max_hp;
    r.rewards = None;
    let next = r.start_combat(&[EnemyKind::MireLeech]).unwrap();
    assert_eq!(next.player.statuses.get(Status::Debt), 0);
    assert_eq!((r.hp, r.max_hp), (hp, max));
}

#[test]
fn a_lost_fight_pays_nothing() {
    let mut r = ready();
    let purse = r.gold;
    let (_, paid) = fought(&mut r, 30, 0, Phase::Lost);
    assert_eq!(paid, None);
    assert_eq!(r.gold, purse);
}

#[test]
fn an_unfinished_fight_pays_nothing() {
    let mut r = ready();
    let purse = r.gold;
    let (_, paid) = fought(&mut r, 30, 0, Phase::PlayerTurn);
    assert_eq!(paid, None);
    assert_eq!(r.gold, purse);
}

#[test]
fn no_debt_changes_nothing() {
    let mut r = ready();
    let reward = plain_reward(&r);
    let purse = r.gold;
    let (_, paid) = fought(&mut r, 0, 0, Phase::Won);
    assert_eq!(paid, None);
    assert_eq!(r.rewards.as_ref().unwrap().gold, Some(reward));
    assert_eq!(r.gold, purse);
}

#[test]
fn quick_play_has_no_gold_so_nothing_is_paid() {
    let mut q = Run::with_mode(Seed::from_bits(1), Character::Haunter, RunMode::Quick);
    q.offers.clear();
    let purse = q.gold;
    let (_, paid) = fought(&mut q, 30, 0, Phase::Won);
    assert_eq!(paid, None);
    assert_eq!(q.gold, purse);
}

#[test]
fn paying_a_debt_is_deterministic_and_leaves_the_log_alone() {
    let (mut a, mut b) = (ready(), ready());
    let (_, with) = fought(&mut a, 20, 0, Phase::Won);
    let (_, without) = fought(&mut b, 0, 0, Phase::Won);
    assert!(with.is_some() && without.is_none());
    // The fight log holds only the actions, so the debt leaves no trace in it, and the
    // history and the score read the same.
    assert_eq!(a.log, b.log);
    assert_eq!(a.history.len(), b.history.len());
    assert_eq!(a.stats, b.stats);
    // The same fight gives the same payment.
    let mut c = ready();
    let (_, again) = fought(&mut c, 20, 0, Phase::Won);
    assert_eq!(with, again);
    assert_eq!(a.gold, c.gold);
}
