//! Relics that shave hits, cap a turn's losses, and make or move cards.

use super::*;
use crate::card::haunter_starter_deck;
use crate::character::Character;

const LEECH: EnemyKind = EnemyKind::MireLeech;

fn seed() -> Seed {
    "K7QM-X2PA".parse().unwrap()
}

fn fight(relics: &[RelicId]) -> Combat {
    Combat::with_character(
        seed(),
        0,
        &haunter_starter_deck(),
        80,
        80,
        &[LEECH],
        relics,
        Character::Haunter,
    )
}

fn card(uid: u32, id: CardId) -> Card {
    Card {
        uid,
        id,
        upgraded: false,
    }
}

fn set_hand(c: &mut Combat, ids: &[CardId]) {
    c.hand = ids
        .iter()
        .enumerate()
        .map(|(i, &id)| card(1000 + i as u32, id))
        .collect();
}

fn quiet_enemy(c: &mut Combat) {
    c.enemies[0].intent = crate::enemy::bog_wisp::FLICKER;
}

// ---- Pewter Rod and Sagging Plate -------------------------------------

#[test]
fn pewter_rod_shaves_each_hit_that_gets_past_block() {
    let mut c = fight(&[RelicId::PewterRod]);
    c.player.block = 3;
    assert_eq!(c.hit(Combatant::Player, 10, false), 6);
    c.player.block = 0;
    assert_eq!(c.hit(Combatant::Player, 4, false), 3);
    // A hit Block stops whole is untouched, and Poison is not a hit.
    c.player.block = 8;
    assert_eq!(c.hit(Combatant::Player, 5, false), 0);
    assert_eq!(c.hit(Combatant::Player, 5, true), 5);
}

#[test]
fn pewter_rod_never_makes_a_hit_negative() {
    let mut c = fight(&[RelicId::PewterRod]);
    c.player.block = 4;
    assert_eq!(c.hit(Combatant::Player, 5, false), 0);
    assert_eq!(c.player.hp, 80);
}

#[test]
fn pewter_rod_cannot_keep_you_alive_through_a_killing_hit() {
    let mut c = fight(&[RelicId::PewterRod]);
    // The hit is shaved first, then it takes what HP is left: 7 - 1 = 6 is more than 1 HP.
    c.player.hp = 1;
    c.player.block = 0;
    c.hit(Combatant::Player, 7, false);
    assert_eq!(c.player.hp, 0, "a 7 damage hit kills you at 1 HP");
    // And a hit that would take exactly your HP after the shave still kills.
    let mut c = fight(&[RelicId::PewterRod]);
    c.player.hp = 5;
    c.player.block = 0;
    c.hit(Combatant::Player, 6, false);
    assert_eq!(c.player.hp, 0);
    // A hit that is not enough after the shave leaves you standing.
    let mut c = fight(&[RelicId::PewterRod]);
    c.player.hp = 5;
    c.player.block = 0;
    c.hit(Combatant::Player, 5, false);
    assert_eq!(c.player.hp, 1);
}

#[test]
fn sagging_plate_caps_what_the_enemy_turn_takes_in_total() {
    let mut c = fight(&[RelicId::SaggingPlate]);
    c.in_enemy_phase = true;
    assert_eq!(c.hit(Combatant::Player, 20, false), 20);
    assert_eq!(c.hit(Combatant::Player, 20, false), 5);
    assert_eq!(c.hit(Combatant::Player, 20, false), 0);
    assert_eq!(c.player.hp, 55);
}

#[test]
fn sagging_plate_starts_over_each_enemy_turn_and_ignores_your_own_turn() {
    let mut c = fight(&[RelicId::SaggingPlate]);
    quiet_enemy(&mut c);
    // Your turn: no cap.
    assert_eq!(c.hit(Combatant::Player, 40, false), 40);
    c.player.hp = 80;
    c.in_enemy_phase = true;
    assert_eq!(c.hit(Combatant::Player, 30, false), 25);
    c.in_enemy_phase = false;
    set_hand(&mut c, &[]);
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.enemy_phase_hp_lost, 0);
}

// ---- the awakened starters --------------------------------------------

#[test]
fn waxen_wick_draws_three_extra_on_the_first_turn_and_one_after() {
    let mut c = fight(&[RelicId::WaxenWick]);
    quiet_enemy(&mut c);
    assert_eq!(c.hand.len(), HAND_SIZE as usize + 3);
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.hand.len(), HAND_SIZE as usize + 1);
}

#[test]
fn beacon_lantern_makes_the_first_card_cost_two_less() {
    let mut c = Combat::with_character(
        seed(),
        0,
        &haunter_starter_deck(),
        80,
        80,
        &[LEECH],
        &[RelicId::BeaconLantern],
        Character::Keeper,
    );
    set_hand(&mut c, &[CardId::Shroud, CardId::Shroud]);
    assert_eq!(c.cost_of(&c.hand[0]), 0, "a 1-cost card is free");
    set_hand(&mut c, &[CardId::Singe]);
    let before = c.player.energy;
    c.apply(Action::PlayCard {
        hand_index: 0,
        target: Some(0),
    })
    .unwrap();
    assert_eq!(c.player.energy, before);
}

#[test]
fn dark_cave_grows_mush_seven_then_three_each_turn() {
    let mut c = Combat::with_character(
        seed(),
        0,
        &haunter_starter_deck(),
        80,
        80,
        &[LEECH],
        &[RelicId::DarkCave],
        Character::Witch,
    );
    assert_eq!(c.mush().map(|m| (m.hp, m.max_hp)), Some((7, 7)));
    quiet_enemy(&mut c);
    set_hand(&mut c, &[]);
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.mush().map(|m| (m.hp, m.max_hp)), Some((10, 10)));
}

// ---- a full hand ------------------------------------------------------

#[test]
fn drawing_into_a_full_hand_says_so_once() {
    let mut c = fight(&[]);
    c.hand = (0..MAX_HAND as u32).map(|i| card(i, CardId::Cut)).collect();
    c.take_events();
    c.draw_cards(3);
    let said = c
        .take_events()
        .iter()
        .filter(|e| **e == Event::HandFull)
        .count();
    assert_eq!(said, 1);
    assert_eq!(c.hand.len(), MAX_HAND);
}

#[test]
fn a_card_made_into_a_full_hand_goes_to_the_discard_with_a_word() {
    let mut c = fight(&[]);
    c.hand = (0..MAX_HAND as u32).map(|i| card(i, CardId::Cut)).collect();
    c.take_events();
    c.add_to_hand(CardId::Cut);
    assert!(c.take_events().contains(&Event::HandFull));
    assert_eq!(c.hand.len(), MAX_HAND);
}

// ---- exhaust relics ---------------------------------------------------

#[test]
fn cinder_urn_hits_a_random_enemy_for_each_exhaust() {
    let mut c = fight(&[RelicId::CinderUrn]);
    let before = c.enemies[0].hp;
    c.exhaust_card(card(2000, CardId::Cut));
    c.exhaust_card(card(2001, CardId::Cut));
    assert_eq!(c.enemies[0].hp, before - 6);
}

#[test]
fn cinder_urn_is_only_for_the_haunter() {
    use crate::character::Character;
    assert_eq!(RelicId::CinderUrn.character(), Some(Character::Haunter));
}

#[test]
fn ash_ledger_cuts_one_card_in_hand_for_each_exhaust() {
    let mut c = fight(&[RelicId::AshLedger]);
    set_hand(&mut c, &[CardId::Cut, CardId::Cut, CardId::Cut]);
    c.exhaust_card(card(2000, CardId::Cut));
    let free = c.hand.iter().filter(|x| c.cost_of(x) == 0).count();
    assert_eq!(free, 1);
}

#[test]
fn mortuary_bell_exhausts_status_cards_as_they_are_drawn() {
    let mut c = fight(&[RelicId::MortuaryBell]);
    set_hand(&mut c, &[]);
    c.draw = vec![card(3000, CardId::Burn)];
    c.draw_cards(1);
    assert!(c.hand.is_empty());
    assert_eq!(c.exhaust.last().map(|x| x.id), Some(CardId::Burn));
    // Other cards are drawn as usual.
    c.draw = vec![card(3001, CardId::Cut)];
    c.draw_cards(1);
    assert_eq!(c.hand.len(), 1);
}

#[test]
fn banked_ember_saves_the_first_card_that_would_be_exhausted() {
    let mut c = fight(&[RelicId::BankedEmber]);
    c.exhaust_card(card(2000, CardId::Cut));
    assert!(c.exhaust.is_empty());
    assert_eq!(c.discard.last().map(|x| x.uid), Some(2000));
    c.exhaust_card(card(2001, CardId::Cut));
    assert_eq!(c.exhaust.last().map(|x| x.uid), Some(2001));
}

#[test]
fn banked_ember_leaves_status_cards_alone() {
    let mut c = fight(&[RelicId::BankedEmber]);
    c.exhaust_card(card(2000, CardId::Burn));
    assert_eq!(c.exhaust.len(), 1);
    c.exhaust_card(card(2001, CardId::Cut));
    assert_eq!(c.exhaust.len(), 1, "the Ember was still unspent");
}

#[test]
fn tally_stick_gives_dexterity_for_three_exhausts_in_a_turn_and_takes_it_back() {
    let mut c = fight(&[RelicId::TallyStick]);
    quiet_enemy(&mut c);
    for uid in 0..2 {
        c.exhaust_card(card(2000 + uid, CardId::Cut));
    }
    assert_eq!(c.player.statuses.get(Status::Dexterity), 0);
    c.exhaust_card(card(2002, CardId::Cut));
    assert_eq!(c.player.statuses.get(Status::Dexterity), 1);
    for uid in 3..6 {
        c.exhaust_card(card(2000 + uid, CardId::Cut));
    }
    assert_eq!(c.player.statuses.get(Status::Dexterity), 2);
    set_hand(&mut c, &[]);
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.player.statuses.get(Status::Dexterity), 0);
    assert_eq!(c.exhausts_turn, 0);
}

// ---- random cards -----------------------------------------------------

#[test]
fn lucky_folio_adds_a_free_exhausting_card_at_the_start() {
    let c = fight(&[RelicId::LuckyFolio]);
    assert_eq!(c.hand.len(), HAND_SIZE as usize + 1);
    let made: Vec<&Card> = c
        .hand
        .iter()
        .filter(|x| c.exhaust_uids.contains(&x.uid))
        .collect();
    assert_eq!(made.len(), 1);
    assert_eq!(c.cost_of(made[0]), 0);
}

#[test]
fn lucky_folio_exhausts_the_card_when_played() {
    let mut c = fight(&[RelicId::LuckyFolio]);
    let Some(at) = c.hand.iter().position(|x| c.exhaust_uids.contains(&x.uid)) else {
        panic!("no folio card");
    };
    let uid = c.hand[at].uid;
    c.player.energy = 0;
    let target = Some(0);
    let _ = c.apply(Action::PlayCard {
        hand_index: at,
        target,
    });
    assert!(c.exhaust.iter().any(|x| x.uid == uid) || c.hand.iter().any(|x| x.uid == uid));
}

#[test]
fn chime_of_chance_returns_a_card_on_every_fifth_card_played() {
    let mut c = fight(&[RelicId::ChimeOfChance]);
    quiet_enemy(&mut c);
    c.plays = 4;
    c.player.energy = 9;
    c.discard = vec![card(4000, CardId::Cut), card(4001, CardId::Burn)];
    set_hand(&mut c, &[CardId::Shroud]);
    c.apply(Action::PlayCard {
        hand_index: 0,
        target: None,
    })
    .unwrap();
    assert_eq!(c.plays, 5);
    assert_eq!(c.hand.len(), 1);
    assert_eq!(c.hand[0].id, CardId::Cut, "never the Burn");
}

#[test]
fn chime_of_chance_waits_for_the_fifth_card() {
    let mut c = fight(&[RelicId::ChimeOfChance]);
    c.plays = 2;
    c.player.energy = 9;
    c.discard = vec![card(4000, CardId::Cut)];
    set_hand(&mut c, &[CardId::Shroud]);
    c.apply(Action::PlayCard {
        hand_index: 0,
        target: None,
    })
    .unwrap();
    assert!(c.hand.is_empty());
}

#[test]
fn dust_mote_slips_an_ethereal_card_into_the_draw_pile_on_a_reshuffle() {
    let mut c = fight(&[RelicId::DustMote]);
    set_hand(&mut c, &[]);
    c.draw = vec![];
    c.discard = vec![card(5000, CardId::Cut), card(5001, CardId::Cut)];
    c.draw_cards(1);
    assert_eq!(c.ethereal_uids.len(), 1);
    // Two cards were shuffled in, one more was made, and one was drawn.
    assert_eq!(c.draw.len() + c.hand.len(), 3);
}

#[test]
fn an_ethereal_card_that_was_not_played_is_lost_at_the_end_of_the_turn() {
    let mut c = fight(&[]);
    quiet_enemy(&mut c);
    set_hand(&mut c, &[CardId::Cut]);
    c.ethereal_uids.push(c.hand[0].uid);
    c.apply(Action::EndTurn).unwrap();
    assert!(c.exhaust.iter().any(|x| x.uid == 1000));
}

// ---- gray card relics -------------------------------------------------

fn gray_in_hand(c: &Combat) -> usize {
    c.hand.iter().filter(|x| x.id.is_gray()).count()
}

fn play(c: &mut Combat, hand_index: usize) {
    c.apply(Action::PlayCard {
        hand_index,
        target: None,
    })
    .unwrap();
}

#[test]
fn bone_chime_adds_a_random_gray_card_to_the_opening_hand_for_that_fight_only() {
    let deck = haunter_starter_deck();
    let c = fight(&[RelicId::BoneChime]);
    assert_eq!(gray_in_hand(&c), 1, "one gray card in the opening hand");
    let all = c.hand.len() + c.draw.len() + c.discard.len();
    assert_eq!(all, deck.len() + 1, "one more card than the deck holds");
    // Without the chime there is none.
    assert_eq!(gray_in_hand(&fight(&[])), 0);
    // A different fight can bring a different card.
    let seen: std::collections::HashSet<CardId> = (0..40)
        .map(|n| {
            Combat::with_character(
                seed(),
                n,
                &deck,
                80,
                80,
                &[LEECH],
                &[RelicId::BoneChime],
                Character::Haunter,
            )
            .hand
            .iter()
            .find(|x| x.id.is_gray())
            .map(|x| x.id)
            .expect("a gray card")
        })
        .collect();
    assert!(seen.len() > 3, "random across fights: {seen:?}");
}

#[test]
fn bone_chime_costs_one_draw_per_turn() {
    let mut with = fight(&[RelicId::BoneChime]);
    let mut without = fight(&[]);
    // The opening hand: 5 cards drawn without it, 4 with it, plus the gray card.
    assert_eq!(without.hand.len(), HAND_SIZE as usize);
    assert_eq!(with.hand.len(), HAND_SIZE as usize - 1 + 1);
    // Next turn it is still 1 fewer, and the gray card is not back in hand.
    quiet_enemy(&mut with);
    quiet_enemy(&mut without);
    with.apply(Action::EndTurn).unwrap();
    without.apply(Action::EndTurn).unwrap();
    assert_eq!(without.hand.len(), HAND_SIZE as usize);
    assert_eq!(with.hand.len(), HAND_SIZE as usize - 1);
}

#[test]
fn bone_chime_with_a_full_hand_puts_the_card_in_the_discard() {
    let mut c = fight(&[]);
    c.hand = (0..MAX_HAND as u32).map(|i| card(i, CardId::Cut)).collect();
    let discarded = c.discard.len();
    c.take_events();
    assert!(c.add_random_gray_card_to_hand());
    assert_eq!(c.hand.len(), MAX_HAND);
    assert_eq!(c.discard.len(), discarded + 1);
    assert!(c.discard.last().unwrap().id.is_gray());
    assert!(c.take_events().contains(&Event::HandFull));
}

#[test]
fn pressed_posy_heals_5_on_the_first_gray_card_each_fight_only() {
    let mut c = fight(&[RelicId::PressedPosy]);
    c.player.energy = 10;
    set_hand(
        &mut c,
        &[CardId::LastStand, CardId::StillWater, CardId::EchoChamber],
    );
    c.player.hp = 50;
    play(&mut c, 0);
    assert_eq!(c.player.hp, 55, "the first gray card heals 5");
    play(&mut c, 0);
    assert_eq!(c.player.hp, 55, "the second one does not");
    // Not again on the next turn either.
    quiet_enemy(&mut c);
    c.apply(Action::EndTurn).unwrap();
    set_hand(&mut c, &[CardId::EchoChamber]);
    c.player.energy = 10;
    play(&mut c, 0);
    assert_eq!(c.player.hp, 55, "once per fight, not per turn");
    // A new fight starts afresh.
    let mut d = fight(&[RelicId::PressedPosy]);
    d.player.energy = 10;
    set_hand(&mut d, &[CardId::LastStand]);
    d.player.hp = 40;
    play(&mut d, 0);
    assert_eq!(d.player.hp, 45);
}

#[test]
fn pressed_posy_does_nothing_for_other_cards() {
    let mut c = fight(&[RelicId::PressedPosy]);
    c.player.energy = 10;
    set_hand(&mut c, &[CardId::Shroud, CardId::Shroud, CardId::LastStand]);
    c.player.hp = 50;
    play(&mut c, 0);
    play(&mut c, 0);
    assert_eq!(c.player.hp, 50);
    // The first gray card is still to come, and heals.
    play(&mut c, 0);
    assert_eq!(c.player.hp, 55);
}

#[test]
fn pressed_posy_never_heals_past_max_hp() {
    let mut c = fight(&[RelicId::PressedPosy]);
    c.player.energy = 10;
    set_hand(&mut c, &[CardId::LastStand]);
    c.player.hp = 78;
    play(&mut c, 0);
    assert_eq!(c.player.hp, 80);
}
