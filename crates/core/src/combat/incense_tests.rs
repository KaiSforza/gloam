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

// ---- Censer and Second Breath -------------------------------------------------

fn with_hand(c: &mut Combat, cards: &[CardId]) {
    c.hand.clear();
    for id in cards {
        c.add_to_hand(*id);
    }
    c.player.energy = 3;
}

fn play0(c: &mut Combat, target: Option<usize>) -> Result<Vec<Event>, ActionError> {
    c.apply(Action::PlayCard {
        hand_index: 0,
        target,
    })
}

#[test]
fn censer_gives_a_random_incense_into_a_free_slot() {
    let mut c = fight(Character::Haunter, &[LEECH], &[I::Stone]);
    with_hand(&mut c, &[CardId::Censer]);
    play0(&mut c, None).unwrap();
    assert_eq!(c.incense[0], Some(I::Stone), "the held one stays put");
    assert!(c.incense[1].is_some(), "the first free slot is filled");
    assert!(c.incense[2].is_none(), "only one is given");
    assert_eq!(c.exhaust.len(), 1, "Censer exhausts");
    assert_eq!(c.phase, Phase::PlayerTurn);
}

#[test]
fn censer_cannot_be_played_with_all_three_slots_full() {
    let mut c = fight(
        Character::Haunter,
        &[LEECH],
        &[I::Stone, I::Stone, I::Fervor],
    );
    with_hand(&mut c, &[CardId::Censer]);
    assert!(!c.can_play(0));
    assert_eq!(play0(&mut c, None), Err(ActionError::Unplayable));
    assert_eq!(c.hand.len(), 1);
    assert_eq!(c.player.energy, 3);
    assert_eq!(c.grant_incense(), None);
}

#[test]
fn censer_never_gives_another_characters_incense() {
    for character in [Character::Haunter, Character::Witch] {
        let mut c = fight(character, &[LEECH], &[]);
        for _ in 0..80 {
            c.incense = [None; SLOTS];
            with_hand(&mut c, &[CardId::Censer]);
            play0(&mut c, None).unwrap();
            let id = c.incense[0].expect("one was given");
            assert!(
                id.character().is_none_or(|owner| owner == character),
                "{character:?} was given {id:?}"
            );
        }
    }
}

#[test]
fn censer_upgraded_costs_0() {
    let mut c = fight(Character::Haunter, &[LEECH], &[]);
    with_hand(&mut c, &[CardId::Censer]);
    assert_eq!(c.cost_of(&c.hand[0]), 1);
    c.hand[0].upgraded = true;
    assert_eq!(c.cost_of(&c.hand[0]), 0);
    c.player.energy = 0;
    play0(&mut c, None).unwrap();
    assert!(c.incense[0].is_some());
}

#[test]
fn second_breath_burns_an_incense_and_keeps_it() {
    let mut c = fight(Character::Haunter, &[LEECH], &[I::Stone]);
    with_hand(&mut c, &[CardId::SecondBreath]);
    play0(&mut c, Some(0)).unwrap();
    assert_eq!(c.phase, Phase::PickingIncense);
    assert_eq!(c.player.block, 0, "nothing burns until one is picked");
    let events = c.apply(Action::PickIncense(0)).unwrap();
    assert_eq!(c.phase, Phase::PlayerTurn);
    assert_eq!(c.player.block, 14);
    assert_eq!(c.incense[0], Some(I::Stone), "it is kept");
    assert!(events.contains(&Event::IncenseUsed {
        id: I::Stone,
        slot: 0,
        target: None
    }));
    assert_eq!(c.exhaust.len(), 1, "Second Breath exhausts");
}

#[test]
fn second_breath_throws_a_held_throwing_incense_at_the_enemy_it_was_played_on_and_keeps_it() {
    let mut c = fight(Character::Haunter, &[LEECH, LEECH], &[I::Needle]);
    with_hand(&mut c, &[CardId::SecondBreath]);
    let (a, b) = (c.enemies[0].hp, c.enemies[1].hp);
    play0(&mut c, Some(1)).unwrap();
    c.apply(Action::PickIncense(0)).unwrap();
    assert_eq!(c.enemies[0].hp, a);
    assert_eq!(c.enemies[1].hp, b - 20);
    assert_eq!(c.incense[0], Some(I::Needle), "it is kept");
}

#[test]
fn second_breath_cannot_pick_seedling_incense() {
    let mut c = fight(Character::Witch, &[LEECH], &[I::Seedling, I::Stone]);
    c.plant_mush(5);
    with_hand(&mut c, &[CardId::SecondBreath]);
    play0(&mut c, Some(0)).unwrap();
    assert_eq!(c.phase, Phase::PickingIncense);
    assert!(c.apply(Action::PickIncense(0)).is_err());
    assert_eq!(c.phase, Phase::PickingIncense, "still picking");
    assert_eq!(c.mush().map(|m| m.max_hp), Some(5), "Mush was not grown");
    c.apply(Action::PickIncense(1)).unwrap();
    assert_eq!(c.incense, [Some(I::Seedling), Some(I::Stone), None]);
}

#[test]
fn second_breath_cannot_be_played_with_no_valid_incense() {
    let mut c = fight(Character::Witch, &[LEECH], &[]);
    with_hand(&mut c, &[CardId::SecondBreath]);
    assert!(!c.can_play(0), "no incense");
    c.incense[0] = Some(I::Seedling);
    c.plant_mush(5);
    assert!(!c.can_play(0), "only Seedling");
    assert_eq!(play0(&mut c, Some(0)), Err(ActionError::Unplayable));
    assert_eq!(c.hand.len(), 1);
    assert_eq!(c.phase, Phase::PlayerTurn);
    c.incense[2] = Some(I::Stone);
    assert!(c.can_play(0));
}

#[test]
fn second_breath_with_a_pick_screen_up_refuses_other_actions() {
    let mut c = fight(Character::Haunter, &[LEECH], &[I::Stone]);
    with_hand(&mut c, &[CardId::SecondBreath, CardId::Cut, CardId::Cut]);
    play0(&mut c, Some(0)).unwrap();
    let before = (c.hand.clone(), c.player.energy, c.enemies[0].hp, c.incense);
    for action in [
        Action::PlayCard {
            hand_index: 0,
            target: Some(0),
        },
        Action::Discard { hand_index: 0 },
        Action::EndTurn,
        Action::ChooseCard { index: 0 },
        Action::PickCard(0),
        Action::UseIncense {
            slot: 0,
            target: None,
        },
        Action::DiscardIncense { slot: 0 },
    ] {
        assert!(c.apply(action).is_err(), "{action:?}");
        assert_eq!(c.phase, Phase::PickingIncense, "{action:?}");
    }
    assert_eq!(c.apply(Action::PickIncense(2)), Err(ActionError::NoIncense));
    assert_eq!(c.apply(Action::PickIncense(9)), Err(ActionError::NoIncense));
    assert_eq!(c.phase, Phase::PickingIncense);
    assert_eq!(
        (c.hand.clone(), c.player.energy, c.enemies[0].hp, c.incense),
        before
    );
    c.apply(Action::PickIncense(0)).unwrap();
    assert_eq!(
        c.apply(Action::PickIncense(0)),
        Err(ActionError::WrongPhase)
    );
}

#[test]
fn a_kept_incense_use_does_not_clear_the_slot_but_a_normal_one_does() {
    let mut c = fight(Character::Haunter, &[LEECH], &[I::Stone, I::Stone]);
    c.use_incense_kept(0, None).unwrap();
    assert_eq!(c.player.block, 14);
    assert_eq!(c.incense[0], Some(I::Stone));
    burn(&mut c, 1).unwrap();
    assert_eq!(c.incense[1], None);
}

#[test]
fn second_breath_whose_target_dies_to_cinder_urn_still_throws_at_the_other_enemy() {
    let mut reached = false;
    for advance in 0..40 {
        let mut c = fight(Character::Haunter, &[LEECH, LEECH], &[I::Venom]);
        c.relics.push(RelicId::CinderUrn);
        c.enemies[0].hp = 3;
        for _ in 0..advance {
            c.random_living_enemy();
        }
        with_hand(&mut c, &[CardId::SecondBreath]);
        play0(&mut c, Some(0)).unwrap();
        if c.enemies[0].is_alive() {
            continue;
        }
        reached = true;
        assert_eq!(c.phase, Phase::PickingIncense);
        c.apply(Action::PickIncense(0)).unwrap();
        assert_eq!(c.phase, Phase::PlayerTurn);
        assert_eq!(c.enemies[1].statuses.get(Status::Poison), 10);
        assert_eq!(c.incense[0], Some(I::Venom), "kept");
        break;
    }
    assert!(reached, "Cinder Urn never killed the played-on enemy");
}
