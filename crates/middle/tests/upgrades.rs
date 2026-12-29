//! `GameEvent::CardsUpgraded`: one event per command that upgraded cards outside a fight.

use gloam_core::ancient::{Boon, Gain};
use gloam_core::card::{CardId, CardKind, CardRef};
use gloam_core::relic::RelicId;
use gloam_core::rewards::Rewards;
use gloam_core::run::Room;
use gloam_core::seed::Seed;
use gloam_middle::command::{CombatCommand, Command};
use gloam_middle::event::{ClaimKind, GameEvent, UpgradedCard};
use gloam_middle::session::Session;

type S = Session;

fn on_the_map() -> S {
    let seed: Seed = "K7QM-X2PA".parse().unwrap();
    let mut s: S = Session::new(seed);
    s.start_run();
    s.run.offers.clear();
    s
}

fn upgrades(events: &[GameEvent]) -> Vec<&Vec<UpgradedCard>> {
    events
        .iter()
        .filter_map(|e| match e {
            GameEvent::CardsUpgraded(u) => Some(u),
            _ => None,
        })
        .collect()
}

#[test]
fn the_anvil_claimed_from_the_spoils_gives_one_event_of_two_cards_after_the_claim() {
    let mut s = on_the_map();
    s.run.rewards = Some(Rewards {
        gold: None,
        cards: None,
        extra_cards: None,
        then_cards: None,
        relic: Some(RelicId::SmithsAnvil),
        incense: None,
    });
    s.rewards_open = true;
    let before = s.run.deck.clone();
    let events = s.apply(Command::RewardRelic);
    assert_eq!(events.len(), 2);
    assert_eq!(
        events[0],
        GameEvent::Claimed {
            kind: ClaimKind::Relic,
            index: 0
        }
    );
    let GameEvent::CardsUpgraded(cards) = &events[1] else {
        panic!("the claim comes first, then the upgrades: {events:?}");
    };
    assert_eq!(cards.len(), 2);
    for c in cards {
        assert_eq!(c.by, Some(RelicId::SmithsAnvil));
        assert!(!c.before.upgraded && c.after.upgraded);
        assert_eq!(c.before.id, c.after.id);
        assert_eq!(c.before.def().kind, CardKind::Attack);
        assert!(before.contains(&c.before));
    }
    assert_eq!(s.run.deck.iter().filter(|c| c.upgraded).count(), 2);
    assert!(s.run.upgraded.is_empty(), "the notes were taken");
}

#[test]
fn a_rest_pick_gives_one_event_with_no_relic() {
    let mut s = on_the_map();
    s.run.room = Some(Room::Rest);
    s.apply(Command::RestUpgrade);
    let before = s.run.deck[0];
    let events = s.apply(Command::Pick(0));
    let mut after = before;
    after.upgraded = true;
    assert_eq!(
        events,
        vec![
            GameEvent::Picked,
            GameEvent::CardsUpgraded(vec![UpgradedCard {
                before,
                after,
                by: None
            }])
        ]
    );
}

#[test]
fn the_tongs_at_a_rest_give_one_event_naming_them() {
    let mut s = on_the_map();
    s.run.relics.push(RelicId::HearthTongs);
    s.run.room = Some(Room::Rest);
    s.run.hp = 10;
    let events = s.apply(Command::RestHeal);
    let found = upgrades(&events);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].len(), 1);
    assert_eq!(found[0][0].by, Some(RelicId::HearthTongs));
}

#[test]
fn an_ancients_relic_that_upgrades_gives_the_event_too() {
    let mut s = on_the_map();
    s.run.offers = vec![Boon::gift(Gain::Relic(RelicId::MasonsChisel))];
    let events = s.apply(Command::Boon(0));
    let found = upgrades(&events);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].len(), 2);
    assert!(found[0].iter().all(|c| c.by == Some(RelicId::MasonsChisel)));
}

#[test]
fn a_command_that_upgrades_nothing_gives_none() {
    let mut s = on_the_map();
    s.run.room = Some(Room::Rest);
    s.run.hp = 10;
    let events = s.apply(Command::RestHeal);
    assert!(upgrades(&events).is_empty());

    s.run.deck.push(CardRef::from(CardId::Cut));
    s.run.rewards = Some(Rewards {
        gold: Some(5),
        cards: None,
        extra_cards: None,
        then_cards: None,
        relic: None,
        incense: None,
    });
    s.rewards_open = true;
    assert!(upgrades(&s.apply(Command::Gold)).is_empty());
}

#[test]
fn a_fight_command_gives_none() {
    let mut s = on_the_map();
    let node = s.available_nodes()[0];
    s.apply(Command::EnterNode(node));
    assert!(s.combat.is_some(), "the first node is a fight");
    let events = s.apply(Command::Combat(CombatCommand::EndTurn));
    assert!(upgrades(&events).is_empty());
}
