//! Burning, throwing and discarding incense.

use super::*;
use crate::card::{CardKind, haunter_starter_deck};
use crate::character::Character;
use crate::incense::IncenseId as I;

const LEECH: EnemyKind = EnemyKind::MireLeech;

fn seed() -> Seed {
    "K7QM-X2PA".parse().unwrap()
}

fn fight(character: Character, enemies: &[EnemyKind], held: &[IncenseId]) -> Combat {
    let mut c = Combat::with_character(
        seed(),
        0,
        &haunter_starter_deck(),
        80,
        80,
        enemies,
        &[],
        character,
    );
    for (slot, id) in held.iter().enumerate() {
        c.incense[slot] = Some(*id);
    }
    // Sturdy enough to take what is thrown at them, and the opening already seen.
    for e in &mut c.enemies {
        e.hp = 100;
        e.max_hp = 100;
    }
    c.take_events();
    c
}

fn burn(c: &mut Combat, slot: usize) -> Result<Vec<Event>, ActionError> {
    c.apply(Action::UseIncense { slot, target: None })
}

fn throw(c: &mut Combat, slot: usize, enemy: usize) -> Result<Vec<Event>, ActionError> {
    c.apply(Action::UseIncense {
        slot,
        target: Some(enemy),
    })
}

#[test]
fn a_fight_starts_with_empty_slots() {
    let c = fight(Character::Haunter, &[LEECH], &[]);
    assert_eq!(c.incense, [None; SLOTS]);
}

#[test]
fn burning_stone_incense_gives_block_and_is_gone() {
    let mut c = fight(Character::Haunter, &[LEECH], &[I::Stone]);
    let energy = c.player.energy;
    let events = burn(&mut c, 0).unwrap();
    assert_eq!(c.player.block, 14);
    assert_eq!(c.player.energy, energy, "burning is free");
    assert_eq!(c.incense[0], None);
    assert!(events.contains(&Event::IncenseUsed {
        id: I::Stone,
        slot: 0,
        target: None
    }));
    assert_eq!(burn(&mut c, 0), Err(ActionError::NoIncense));
}

#[test]
fn dexterity_adds_to_stone_incense() {
    let mut c = fight(Character::Haunter, &[LEECH], &[I::Stone]);
    c.player.statuses.add(Status::Dexterity, 2);
    burn(&mut c, 0).unwrap();
    assert_eq!(c.player.block, 16);
}

#[test]
fn fervor_incense_gives_strength() {
    let mut c = fight(Character::Haunter, &[LEECH], &[I::Fervor]);
    burn(&mut c, 0).unwrap();
    assert_eq!(c.player.statuses.get(Status::Strength), 3);
}

#[test]
fn life_incense_heals_a_fifth_of_max_hp_and_never_past_it() {
    let mut c = fight(Character::Haunter, &[LEECH], &[I::Life, I::Life]);
    c.player.hp = 40;
    let events = burn(&mut c, 0).unwrap();
    assert_eq!(c.player.hp, 56);
    assert!(events.contains(&Event::Healed { amount: 16 }));
    c.player.hp = 70;
    let events = burn(&mut c, 1).unwrap();
    assert_eq!(c.player.hp, 80);
    assert!(events.contains(&Event::Healed { amount: 10 }));
}

#[test]
fn bloody_incense_hurts_every_enemy_through_nothing_but_their_block() {
    let mut c = fight(Character::Haunter, &[LEECH, LEECH], &[I::Bloody]);
    c.player.statuses.add(Status::Strength, 5);
    c.enemies[1].block = 4;
    let (a, b) = (c.enemies[0].hp, c.enemies[1].hp);
    burn(&mut c, 0).unwrap();
    assert_eq!(c.enemies[0].hp, a - 10, "Strength does not change it");
    assert_eq!(c.enemies[1].hp, b - 6, "Block does");
}

#[test]
fn the_card_incense_offer_three_cards_of_their_kind_and_you_take_one() {
    for character in Character::ALL {
        for (id, kind) in [
            (I::Talon, CardKind::Attack),
            (I::Mantle, CardKind::Skill),
            (I::Sigil, CardKind::Power),
        ] {
            let mut c = fight(character, &[LEECH], &[id]);
            c.hand.clear();
            burn(&mut c, 0).unwrap();
            let Phase::Choosing { choices } = c.phase else {
                panic!("{character:?} {id:?} offered nothing");
            };
            assert!(choices.iter().all(|x| x.def().kind == kind));
            assert!(
                choices[0] != choices[1] && choices[1] != choices[2] && choices[0] != choices[2]
            );
            assert_eq!(c.apply(Action::EndTurn), Err(ActionError::WrongPhase));
            assert_eq!(
                c.apply(Action::ChooseCard { index: 3 }),
                Err(ActionError::BadHandIndex)
            );
            c.apply(Action::ChooseCard { index: 1 }).unwrap();
            assert_eq!(c.phase, Phase::PlayerTurn);
            assert_eq!(c.hand.len(), 1);
            assert_eq!(c.hand[0].id, choices[1]);
        }
    }
}

#[test]
fn grace_incense_gives_3_dexterity() {
    let mut c = fight(Character::Keeper, &[LEECH], &[I::Grace]);
    burn(&mut c, 0).unwrap();
    assert_eq!(c.player.statuses.get(Status::Dexterity), 3);
}

#[test]
fn kindred_incense_heals_you_and_mush() {
    let mut c = fight(Character::Witch, &[LEECH], &[I::Kindred]);
    c.plant_mush(10);
    c.hurt_mush(7);
    c.player.hp = 50;
    burn(&mut c, 0).unwrap();
    assert_eq!(c.player.hp, 58);
    assert_eq!(c.mush().map(|m| m.hp), Some(10), "healed to his max");
}

#[test]
fn kindred_incense_heals_just_you_when_mush_is_not_out() {
    let mut c = fight(Character::Haunter, &[LEECH], &[I::Kindred]);
    c.player.hp = 50;
    burn(&mut c, 0).unwrap();
    assert_eq!(c.player.hp, 58);
}

#[test]
fn wildfire_incense_burns_everyone() {
    let mut c = fight(Character::Witch, &[LEECH, LEECH], &[I::Wildfire]);
    c.plant_mush(10);
    c.player.block = 2;
    let hp = c.enemies.iter().map(|e| e.hp).collect::<Vec<_>>();
    burn(&mut c, 0).unwrap();
    assert_eq!(c.enemies[0].hp, hp[0] - 14);
    assert_eq!(c.enemies[1].hp, hp[1] - 14);
    assert_eq!(c.player.hp, 80 - 5, "Block took 2 of the 7");
    assert_eq!(c.mush().map(|m| m.hp), Some(3));
}

#[test]
fn wildfire_can_kill_mush() {
    let mut c = fight(Character::Witch, &[LEECH], &[I::Wildfire]);
    c.plant_mush(5);
    burn(&mut c, 0).unwrap();
    assert!(c.mush().is_none());
}

#[test]
fn a_thrown_incense_needs_a_living_enemy_and_is_kept_otherwise() {
    let mut c = fight(Character::Haunter, &[LEECH, LEECH], &[I::Needle]);
    assert_eq!(burn(&mut c, 0), Err(ActionError::NeedsTarget));
    assert_eq!(throw(&mut c, 0, 7), Err(ActionError::BadTarget));
    c.enemies[1].hp = 0;
    assert_eq!(throw(&mut c, 0, 1), Err(ActionError::BadTarget));
    assert_eq!(c.incense[0], Some(I::Needle));
}

#[test]
fn needle_incense_hits_the_one_enemy_for_twenty() {
    let mut c = fight(Character::Haunter, &[LEECH, LEECH], &[I::Needle]);
    let (a, b) = (c.enemies[0].hp, c.enemies[1].hp);
    let events = throw(&mut c, 0, 1).unwrap();
    assert_eq!(c.enemies[0].hp, a);
    assert_eq!(c.enemies[1].hp, b - 20);
    assert!(events.contains(&Event::IncenseUsed {
        id: I::Needle,
        slot: 0,
        target: Some(1)
    }));
}

#[test]
fn a_thrown_needle_can_end_the_fight() {
    let mut c = fight(Character::Haunter, &[LEECH], &[I::Needle]);
    c.enemies[0].hp = 5;
    throw(&mut c, 0, 0).unwrap();
    assert_eq!(c.phase, Phase::Won);
}

#[test]
fn venom_incense_poisons_and_adder_fang_adds_to_it() {
    let mut c = fight(Character::Haunter, &[LEECH], &[I::Venom, I::Venom]);
    throw(&mut c, 0, 0).unwrap();
    assert_eq!(c.enemies[0].statuses.get(Status::Poison), 10);
    c.relics.push(RelicId::AdderFang);
    throw(&mut c, 1, 0).unwrap();
    assert_eq!(c.enemies[0].statuses.get(Status::Poison), 21);
}

#[test]
fn hex_incense_weakens_and_exposes_one_enemy() {
    let mut c = fight(Character::Haunter, &[LEECH, LEECH], &[I::Hex]);
    throw(&mut c, 0, 0).unwrap();
    assert_eq!(c.enemies[0].statuses.get(Status::Weak), 3);
    assert_eq!(c.enemies[0].statuses.get(Status::Vulnerable), 3);
    assert_eq!(c.enemies[1].statuses.get(Status::Weak), 0);
}

#[test]
fn seedling_incense_needs_mush_and_grows_him() {
    let mut c = fight(Character::Witch, &[LEECH], &[I::Seedling]);
    assert_eq!(burn(&mut c, 0), Err(ActionError::NoMush));
    assert_eq!(c.incense[0], Some(I::Seedling), "not spent");
    c.plant_mush(5);
    burn(&mut c, 0).unwrap();
    assert_eq!(c.mush().map(|m| (m.hp, m.max_hp)), Some((13, 13)));
}

#[test]
fn incense_works_on_your_turn_only() {
    let mut c = fight(Character::Haunter, &[LEECH], &[I::Stone]);
    c.phase = Phase::Lost;
    assert_eq!(burn(&mut c, 0), Err(ActionError::WrongPhase));
    let mut c = fight(Character::Haunter, &[LEECH], &[I::Stone]);
    c.phase = Phase::Discarding { count: 1 };
    assert_eq!(burn(&mut c, 0), Err(ActionError::WrongPhase));
}

#[test]
fn a_slot_that_is_not_there_is_not_incense() {
    let mut c = fight(Character::Haunter, &[LEECH], &[]);
    assert_eq!(burn(&mut c, 0), Err(ActionError::NoIncense));
    assert_eq!(burn(&mut c, 9), Err(ActionError::NoIncense));
    assert_eq!(
        c.apply(Action::DiscardIncense { slot: 9 }),
        Err(ActionError::NoIncense)
    );
}

#[test]
fn discarding_clears_the_slot_and_does_nothing_else() {
    let mut c = fight(Character::Haunter, &[LEECH], &[I::Stone, I::Needle]);
    let events = c.apply(Action::DiscardIncense { slot: 0 }).unwrap();
    assert_eq!(c.incense, [None, Some(I::Needle), None]);
    assert_eq!(c.player.block, 0);
    assert_eq!(
        events,
        vec![Event::IncenseDiscarded {
            id: I::Stone,
            slot: 0
        }]
    );
}

#[test]
fn discarding_works_while_choosing_cards_to_discard_but_not_after_the_fight() {
    let mut c = fight(Character::Haunter, &[LEECH], &[I::Stone]);
    c.phase = Phase::Discarding { count: 1 };
    c.apply(Action::DiscardIncense { slot: 0 }).unwrap();
    let mut c = fight(Character::Haunter, &[LEECH], &[I::Stone]);
    c.phase = Phase::Won;
    assert_eq!(
        c.apply(Action::DiscardIncense { slot: 0 }),
        Err(ActionError::WrongPhase)
    );
}
