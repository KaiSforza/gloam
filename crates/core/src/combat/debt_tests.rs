//! The Debt status and the effects that give it. Paying it is the run's job (see
//! `run/debt_tests.rs`).

use super::*;
use crate::card::haunter_starter_deck;
use crate::effect::Script;

fn fight() -> Combat {
    let seed: Seed = "K7QM-X2PA".parse().unwrap();
    Combat::new(
        seed,
        0,
        &haunter_starter_deck(),
        80,
        80,
        &[EnemyKind::MireLeech],
    )
}

fn run_script(c: &mut Combat, build: impl FnOnce(&mut Script)) {
    let mut s = Script::default();
    build(&mut s);
    for e in s.into_effects() {
        c.resolve_effect(e, &[]);
    }
}

#[test]
fn borrow_gives_energy_now_and_debt() {
    let mut c = fight();
    let before = c.player.energy;
    run_script(&mut c, |s| {
        s.borrow(1, 12);
    });
    assert_eq!(c.player.energy, before + 1);
    assert_eq!(c.player.statuses.get(Status::Debt), 12);
    assert!(
        c.events
            .iter()
            .any(|e| matches!(e, Event::EnergyChanged { energy } if *energy == before + 1))
    );
    assert!(c.events.iter().any(|e| matches!(
        e,
        Event::StatusChanged {
            who: Combatant::Player,
            status: Status::Debt,
            delta: 12,
            total: 12
        }
    )));
}

#[test]
fn owe_gives_only_debt() {
    let mut c = fight();
    let before = c.player.energy;
    run_script(&mut c, |s| {
        s.owe(7);
    });
    assert_eq!(c.player.energy, before);
    assert_eq!(c.player.statuses.get(Status::Debt), 7);
}

#[test]
fn debts_stack() {
    let mut c = fight();
    run_script(&mut c, |s| {
        s.borrow(1, 12).borrow(2, 8).owe(5);
    });
    assert_eq!(c.player.statuses.get(Status::Debt), 25);
}

#[test]
fn debt_does_nothing_during_the_fight() {
    let mut c = fight();
    let (hp, block, gold) = (c.player.hp, c.player.block, c.gold_gained);
    c.player.statuses.add(Status::Debt, 40);
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.player.statuses.get(Status::Debt), 40, "it does not decay");
    assert!(c.player.hp <= hp, "it never heals or costs HP by itself");
    assert_eq!((c.player.block, c.gold_gained), (block, gold));
}

#[test]
fn debt_is_listed_among_the_statuses() {
    let mut c = fight();
    c.player.statuses.add(Status::Debt, 9);
    assert!(c.player.statuses.iter().any(|x| x == (Status::Debt, 9)));
    assert!(Status::ALL.contains(&Status::Debt));
    assert!(Status::Debt.is_debuff());
    assert!(Status::Debt.describe(9).contains("9 gold"));
}

#[test]
fn a_relic_script_can_start_the_fight_in_debt() {
    let mut c = fight();
    // What a relic's `Trigger::CombatStart` script does (the Almoner's relics).
    let mut s = Script::default();
    s.apply_self(Status::Debt, 12);
    c.run_relic_script(RelicId::TinCandle, s);
    assert_eq!(c.player.statuses.get(Status::Debt), 12);
}
