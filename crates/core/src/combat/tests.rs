use super::*;
use crate::card::haunter_starter_deck;
use crate::encounter::EncounterId;
use crate::relic::stillwater_pearl::KEPT_BLOCK;

fn seed() -> Seed {
    "K7QM-X2PA".parse().unwrap()
}

fn fight(enemies: &[EnemyKind]) -> Combat {
    Combat::new(seed(), 0, &haunter_starter_deck(), 80, 80, enemies)
}

/// Replace the hand with exactly these cards.
fn set_hand(c: &mut Combat, cards: &[CardId]) {
    c.hand = cards
        .iter()
        .enumerate()
        .map(|(i, &id)| Card {
            uid: 1000 + i as u32,
            id,
            upgraded: false,
        })
        .collect();
}

fn play(c: &mut Combat, hand_index: usize, target: Option<usize>) -> Vec<Event> {
    c.apply(Action::PlayCard { hand_index, target }).unwrap()
}

/// Pick the first held incense that can be chosen (anything but Seedling).
fn pick_any_incense(c: &Combat) -> Action {
    let slot = c
        .incense
        .iter()
        .position(|i| i.is_some_and(|i| i.reach() != crate::incense::Reach::Ally))
        .expect("Second Breath is only played with one to pick");
    Action::PickIncense(slot)
}

const LEECH: EnemyKind = EnemyKind::MireLeech;

#[test]
fn witch_starts_with_mush_and_her_own_cards() {
    let witch = crate::character::Character::ALL
        .into_iter()
        .find(|character| character.name().contains("Witch"))
        .expect("Witch is playable");
    let run = crate::run::Run::with_character(seed(), witch);
    assert_eq!((run.hp, run.max_hp), (64, 64));
    assert_eq!(run.deck.len(), 12);
    assert_eq!(run.deck[0].id.def().name, "Stem");
    assert!(
        run.deck
            .iter()
            .all(|card| card.id.character() == Some(witch))
    );
}

#[test]
fn the_terrarium_grows_a_living_mush_and_grows_a_dead_one_back_at_3_3() {
    let mut c = fight(&[LEECH]);
    c.relics = vec![RelicId::TinTerrarium];
    c.plant_mush(5);
    c.start_player_turn();
    assert_eq!(c.mush().map(|mush| (mush.hp, mush.max_hp)), Some((6, 6)));
    c.remove_mush();
    c.start_player_turn();
    assert_eq!(c.mush().map(|mush| (mush.hp, mush.max_hp)), Some((3, 3)));
}

#[test]
fn seed_bed_plants_at_its_growth_amount_and_preserves_missing_hp() {
    let mut c = fight(&[LEECH]);
    set_hand(&mut c, &[CardId::SeedBed]);
    play(&mut c, 0, None);
    assert_eq!(c.mush().map(|mush| (mush.hp, mush.max_hp)), Some((3, 3)));
    c.remove_mush();
    c.plant_mush(5);
    set_hand(&mut c, &[CardId::SeedBed]);
    play(&mut c, 0, None);
    assert_eq!(c.mush().map(|mush| (mush.hp, mush.max_hp)), Some((8, 8)));
    c.remove_mush();
    c.plant_mush(5);
    c.enemy_attack_hit(0, 4);
    c.apply_status(Combatant::Player, Status::RingOfRot, 2);
    set_hand(&mut c, &[CardId::SeedBed]);
    play(&mut c, 0, None);
    assert_eq!(c.mush().map(|mush| (mush.hp, mush.max_hp)), Some((4, 8)));
    assert_eq!(c.enemies[0].statuses.get(Status::Spore), 0);
}

#[test]
fn mush_spends_spore_per_hit_and_target_even_through_block() {
    let mut c = fight(&[LEECH, LEECH]);
    c.plant_mush(5);
    c.enemies[0].block = 30;
    c.enemies[1].block = 30;
    c.apply_spore(0, 4);
    c.apply_spore(1, 3);
    c.resolve_effect(
        Effect::MushAttack {
            amount: 6,
            hp_multiplier: 0,
            hits: 2,
        },
        &[0, 1],
    );
    assert_eq!(c.enemies[0].block, 12); // 10, then 8
    assert_eq!(c.enemies[1].block, 14); // 9, then 7
    assert_eq!(c.enemies[0].statuses.get(Status::Spore), 1);
    assert_eq!(c.enemies[1].statuses.get(Status::Spore), 0);
}

#[test]
fn stem_leaves_spore_and_sporeglass_reapplies_it_after_damage() {
    let mut c = fight(&[LEECH]);
    c.plant_mush(5);
    c.enemies[0].block = 30;
    c.apply_spore(0, 4);
    set_hand(&mut c, &[CardId::Stem, CardId::Sporeglass]);
    play(&mut c, 0, Some(0));
    assert_eq!(c.enemies[0].block, 20); // 6 + 4 Spore
    assert_eq!(c.enemies[0].statuses.get(Status::Spore), 2);
    play(&mut c, 0, Some(0));
    assert_eq!(c.enemies[0].block, 13); // Sporeglass: Mush hits for 5 + 2 Spore
    assert_eq!(c.enemies[0].statuses.get(Status::Spore), 4); // half of 2, then +3
}

#[test]
fn stem_adds_the_spore_and_halves_it_once() {
    let mut c = fight(&[LEECH]);
    c.apply_status(Combatant::Enemy(0), Status::Spore, 6);
    c.enemies[0].hp = 100;
    let hp = c.enemies[0].hp;
    set_hand(&mut c, &[CardId::Stem]);
    play(&mut c, 0, Some(0));
    assert_eq!(c.enemies[0].hp, hp - 12);
    assert_eq!(c.enemies[0].statuses.get(Status::Spore), 3);
}

#[test]
fn a_two_hit_card_gives_every_hit_the_full_spore_and_halves_once() {
    let mut c = fight(&[LEECH]);
    c.apply_status(Combatant::Enemy(0), Status::Spore, 5);
    c.enemies[0].hp = 100;
    let hp = c.enemies[0].hp;
    set_hand(&mut c, &[CardId::NeedleRot]);
    play(&mut c, 0, Some(0));
    assert_eq!(c.enemies[0].hp, hp - 18); // two hits of 4 + 5
    // Halved once (5 -> 2), then the card's own 4.
    assert_eq!(c.enemies[0].statuses.get(Status::Spore), 6);
}

#[test]
fn spore_shot_uses_the_old_spore_then_adds_its_own() {
    let mut c = fight(&[LEECH]);
    c.apply_status(Combatant::Enemy(0), Status::Spore, 4);
    c.enemies[0].hp = 100;
    let hp = c.enemies[0].hp;
    set_hand(&mut c, &[CardId::SporeShot]);
    play(&mut c, 0, Some(0));
    let spore = c.enemies[0].statuses.get(Status::Spore);
    let dealt = hp - c.enemies[0].hp;
    let base = CardId::SporeShot
        .def()
        .damage_preview(&Statuses::default(), &Statuses::default());
    let base = base.map_or(0, |(_, b, _)| b);
    assert_eq!(dealt, base + 4);
    assert!(
        spore > 2,
        "the old 4 halved to 2, then the card's own went on"
    );
}

#[test]
fn puffball_hits_every_enemy_with_its_own_spore() {
    let mut c = fight(&[LEECH, LEECH]);
    c.apply_status(Combatant::Enemy(0), Status::Spore, 4);
    c.apply_status(Combatant::Enemy(1), Status::Spore, 8);
    c.enemies[0].hp = 100;
    c.enemies[1].hp = 100;
    let hp = (c.enemies[0].hp, c.enemies[1].hp);
    set_hand(&mut c, &[CardId::Puffball]);
    play(&mut c, 0, None);
    let base = CardId::Puffball
        .def()
        .damage_preview(&Statuses::default(), &Statuses::default());
    let base = base.map_or(0, |(_, b, _)| b);
    assert_eq!(hp.0 - c.enemies[0].hp, base + 4);
    assert_eq!(hp.1 - c.enemies[1].hp, base + 8);
}

#[test]
fn spore_goes_in_before_strength_and_vulnerable() {
    let mut c = fight(&[LEECH]);
    c.apply_status(Combatant::Enemy(0), Status::Spore, 6);
    c.apply_status(Combatant::Enemy(0), Status::Vulnerable, 2);
    c.apply_status(Combatant::Player, Status::Strength, 2);
    c.enemies[0].hp = 100;
    let hp = c.enemies[0].hp;
    set_hand(&mut c, &[CardId::Stem]);
    play(&mut c, 0, Some(0));
    assert_eq!(hp - c.enemies[0].hp, (6 + 6 + 2) * 3 / 2);
}

#[test]
fn a_card_preview_shows_the_spore() {
    let mut target = Statuses::default();
    target.add(Status::Spore, 6);
    assert_eq!(
        CardId::Stem
            .def()
            .damage_preview(&Statuses::default(), &target),
        Some((12, 6, 1))
    );
}

#[test]
fn lethal_overflow_resolves_before_cap_hook_and_subsequent_hits_skip_mush() {
    let mut c = fight(&[LEECH]);
    c.relics = vec![RelicId::CapHook, RelicId::HollowAcorn];
    c.plant_mush(5);
    c.player.block = 5;
    c.enemy_attack_hit(0, 12);
    assert_eq!((c.player.hp, c.player.block), (78, 4));
    assert!(c.mush().is_none());
    let seed = c
        .hand
        .iter()
        .find(|card| card.id == CardId::AcornSeedBed)
        .unwrap();
    assert!(seed.def().exhaust);
    c.enemy_attack_hit(0, 6);
    assert_eq!((c.player.hp, c.player.block), (76, 0));
}

#[test]
fn attacks_hit_block_first_then_mush_then_you() {
    let mut c = fight(&[LEECH]);
    c.plant_mush(5);
    c.player.block = 4;
    c.enemy_attack_hit(0, 3);
    assert_eq!(
        (c.player.block, c.mush().unwrap().hp, c.player.hp),
        (1, 5, 80)
    );
    c.enemy_attack_hit(0, 4);
    assert_eq!(
        (c.player.block, c.mush().unwrap().hp, c.player.hp),
        (0, 2, 80)
    );
    c.enemy_attack_hit(0, 6);
    assert!(c.mush().is_none());
    assert_eq!(c.player.hp, 76, "Block, then Mush, then the overflow");
}

#[test]
fn mushrooms_do_not_intercept_poison_or_attack_on_their_own() {
    let mut c = fight(&[LEECH]);
    c.plant_mush(5);
    let enemy_hp = c.enemies[0].hp;
    c.apply_spore(0, 4);
    c.apply_status(Combatant::Player, Status::Poison, 3);
    c.tick_poison(Combatant::Player);
    assert_eq!(c.player.hp, 77);
    assert_eq!(c.mush().unwrap().hp, 5);
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.enemies[0].hp, enemy_hp);
    assert_eq!(c.enemies[0].statuses.get(Status::Spore), 4);
}

#[test]
fn mushroom_milk_triggers_ring_of_rot_and_spindle_only_for_their_share() {
    let mut c = fight(&[LEECH]);
    c.relics = vec![RelicId::RootSpindle, RelicId::SporeSieve];
    c.apply_status(Combatant::Player, Status::RingOfRot, 2);
    c.plant_mush(5);
    c.enemy_attack_hit(0, 1);
    set_hand(&mut c, &[CardId::MushroomMilk, CardId::MushroomMilk]);
    play(&mut c, 0, None);
    assert_eq!((c.mush().map(|mush| mush.hp), c.player.block), (Some(5), 2));
    assert_eq!(c.enemies[0].statuses.get(Status::Spore), 4);
    play(&mut c, 0, None);
    assert_eq!(c.player.block, 5);
    assert_eq!(c.enemies[0].statuses.get(Status::Spore), 4);
}

#[test]
fn witch_relics_apply_to_the_right_plant_and_hit() {
    let mut c = Combat::with_relics(
        seed(),
        0,
        &[CardId::SeedBed],
        64,
        64,
        &[LEECH],
        &[
            RelicId::TinTerrarium,
            RelicId::DewVial,
            RelicId::CorkWaterer,
            RelicId::RainCatcher,
            RelicId::AmberGills,
        ],
    );
    assert_eq!(c.mush().map(|m| (m.hp, m.max_hp)), Some((5, 5)));
    assert_eq!(c.player.block, 3);
    c.enemy_attack_hit(0, 2);
    assert_eq!(c.enemies[0].statuses.get(Status::Spore), 3);
    c.enemy_attack_hit(0, 1);
    c.enemy_attack_hit(0, 3);
    assert_eq!(c.mush().unwrap().hp, 2);
    c.player.block = 2;
    c.start_player_turn();
    assert_eq!(c.mush().map(|m| (m.hp, m.max_hp)), Some((6, 6)));
    assert_eq!(c.player.block, 2);
    c.enemy_attack_hit(0, 8);
    set_hand(&mut c, &[CardId::SeedBed]);
    play(&mut c, 0, None);
    assert_eq!(c.mush().map(|m| (m.hp, m.max_hp)), Some((3, 3)));
    assert_eq!(c.player.block, 3);
    assert_eq!(c.enemies[0].statuses.get(Status::Spore), 6);
}

#[test]
fn black_morel_sacrifice_does_not_trigger_acorn_or_cap_hook() {
    let mut c = fight(&[LEECH, LEECH]);
    c.relics = vec![RelicId::HollowAcorn, RelicId::CapHook];
    c.plant_mush(5);
    set_hand(&mut c, &[CardId::BlackMorel]);
    play(&mut c, 0, Some(0));
    assert!(c.mush().is_none());
    assert!(c.hand.is_empty());
    assert_eq!(c.player.block, 0);
}

#[test]
fn deep_roots_saves_mush_once_at_3_hp_and_nothing_spills() {
    let mut c = fight(&[LEECH]);
    c.relics = vec![RelicId::HollowAcorn, RelicId::CapHook];
    c.plant_mush(5);
    set_hand(&mut c, &[CardId::DeepRoots]);
    play(&mut c, 0, None);
    assert_eq!(c.player.statuses.get(Status::DeepRoots), 1);
    let hp = c.player.hp;
    c.take_events();
    c.enemy_attack_hit(0, 20);
    assert_eq!(c.mush().map(|m| (m.hp, m.max_hp)), Some((3, 5)));
    assert_eq!(c.player.hp, hp);
    assert_eq!(c.player.statuses.get(Status::DeepRoots), 0);
    assert!(c.hand.is_empty());
    assert!(c.take_events().contains(&Event::PowerTriggered {
        status: Status::DeepRoots
    }));
    c.enemy_attack_hit(0, 20);
    assert!(c.mush().is_none());
    assert_eq!(c.player.hp, hp - 17);
}

#[test]
fn deep_roots_raises_a_small_max_hp_and_saves_from_incense_fire() {
    let mut c = fight(&[LEECH]);
    c.plant_mush(1);
    c.apply_status(Combatant::Player, Status::DeepRoots, 1);
    c.hurt_mush(5);
    assert_eq!(c.mush().map(|m| (m.hp, m.max_hp)), Some((3, 3)));
    assert_eq!(c.player.statuses.get(Status::DeepRoots), 0);
}

#[test]
fn deep_roots_does_not_stop_black_morel() {
    let mut c = fight(&[LEECH]);
    c.plant_mush(5);
    c.apply_status(Combatant::Player, Status::DeepRoots, 1);
    set_hand(&mut c, &[CardId::BlackMorel]);
    play(&mut c, 0, Some(0));
    assert!(c.mush().is_none());
    assert_eq!(c.player.statuses.get(Status::DeepRoots), 1);
}

#[test]
fn deep_roots_upgrade_keeps_its_cost_and_saves_mush_twice() {
    let def = CardId::DeepRoots.def();
    assert_eq!((def.cost, def.kind), (2, CardKind::Power));
    assert!(def.description().ends_with("Once."));
    let up = CardId::DeepRoots.upgraded_def();
    assert_eq!(up.cost, 2);
    assert!(up.description().ends_with("Twice."));

    let mut c = fight(&[LEECH]);
    c.plant_mush(5);
    set_hand(&mut c, &[CardId::DeepRoots]);
    c.hand[0].upgraded = true;
    play(&mut c, 0, None);
    assert_eq!(c.player.statuses.get(Status::DeepRoots), 2);
    c.enemy_attack_hit(0, 20);
    assert_eq!(c.mush().map(|m| m.hp), Some(3));
    assert_eq!(c.player.statuses.get(Status::DeepRoots), 1);
    c.enemy_attack_hit(0, 20);
    assert_eq!(c.mush().map(|m| m.hp), Some(3));
    assert_eq!(c.player.statuses.get(Status::DeepRoots), 0);
    c.enemy_attack_hit(0, 20);
    assert!(c.mush().is_none());
}

#[test]
fn needle_rot_hits_twice_then_applies_spore() {
    let mut c = fight(&[LEECH]);
    let hp = c.enemies[0].hp;
    set_hand(&mut c, &[CardId::NeedleRot]);
    play(&mut c, 0, Some(0));
    assert_eq!(c.enemies[0].hp, hp - 8);
    assert_eq!(c.enemies[0].statuses.get(Status::Spore), 4);
    assert_eq!(c.player.energy, 2);
}

#[test]
fn needle_rot_upgraded_is_5_twice_and_5_spore() {
    let mut c = fight(&[LEECH]);
    let hp = c.enemies[0].hp;
    set_hand(&mut c, &[CardId::NeedleRot]);
    c.hand[0].upgraded = true;
    play(&mut c, 0, Some(0));
    assert_eq!(c.enemies[0].hp, hp - 10);
    assert_eq!(c.enemies[0].statuses.get(Status::Spore), 5);
}

#[test]
fn pustule_hits_for_spore_plus_4_and_halves_the_spore() {
    let mut c = fight(&[LEECH]);
    c.apply_status(Combatant::Enemy(0), Status::Spore, 6);
    let hp = c.enemies[0].hp;
    set_hand(&mut c, &[CardId::Pustule]);
    play(&mut c, 0, Some(0));
    assert_eq!(c.enemies[0].hp, hp - 10);
    assert_eq!(c.enemies[0].statuses.get(Status::Spore), 3);
}

#[test]
fn pustule_without_spore_still_hits_for_its_base() {
    let mut c = fight(&[LEECH]);
    let hp = c.enemies[0].hp;
    set_hand(&mut c, &[CardId::Pustule]);
    play(&mut c, 0, Some(0));
    assert_eq!(c.enemies[0].hp, hp - 4);
    assert_eq!(c.enemies[0].statuses.get(Status::Spore), 0);
}

#[test]
fn pustule_upgraded_adds_6_and_odd_spore_rounds_down() {
    let mut c = fight(&[LEECH]);
    c.apply_status(Combatant::Enemy(0), Status::Spore, 5);
    let hp = c.enemies[0].hp;
    set_hand(&mut c, &[CardId::Pustule]);
    c.hand[0].upgraded = true;
    play(&mut c, 0, Some(0));
    assert_eq!(c.enemies[0].hp, hp - 11);
    assert_eq!(c.enemies[0].statuses.get(Status::Spore), 2);
}

#[test]
fn pustule_preview_includes_the_flat_damage() {
    let mut target = Statuses::default();
    target.add(Status::Spore, 6);
    let def = CardId::Pustule.def();
    assert_eq!(
        def.damage_preview(&Statuses::default(), &target),
        Some((10, 10, 1))
    );
}

#[test]
fn moss_shield_blocks_for_all_spore_on_all_enemies() {
    let mut c = fight(&[LEECH, LEECH]);
    c.apply_status(Combatant::Enemy(0), Status::Spore, 7);
    c.apply_status(Combatant::Enemy(1), Status::Spore, 9);
    set_hand(&mut c, &[CardId::MossShield]);
    play(&mut c, 0, None);
    assert_eq!(c.player.block, 16);
}

#[test]
fn moss_shield_with_no_spore_is_zero_and_upgrade_adds_4() {
    let mut c = fight(&[LEECH, LEECH]);
    set_hand(&mut c, &[CardId::MossShield]);
    play(&mut c, 0, None);
    assert_eq!(c.player.block, 0);
    c.apply_status(Combatant::Enemy(1), Status::Spore, 3);
    set_hand(&mut c, &[CardId::MossShield]);
    c.hand[0].upgraded = true;
    play(&mut c, 0, None);
    assert_eq!(c.player.block, 7);
}

#[test]
fn hollow_acorn_sends_its_seed_to_discard_when_the_hand_is_full() {
    let mut c = fight(&[LEECH]);
    c.relics.push(RelicId::HollowAcorn);
    c.plant_mush(2);
    set_hand(&mut c, &[CardId::Stem; MAX_HAND]);
    c.enemy_attack_hit(0, 3);
    assert_eq!(c.hand.len(), MAX_HAND);
    let card = c.discard.last().unwrap();
    assert_eq!(card.id, CardId::AcornSeedBed);
    assert!(card.def().exhaust);
}

#[test]
fn opening_state() {
    let mut c = fight(&[LEECH, LEECH]);
    assert_eq!(c.hand.len(), 5);
    assert_eq!(c.draw.len(), 7);
    assert_eq!(c.player.energy, 3);
    assert_eq!(c.turn, 1);
    assert_eq!(c.phase, Phase::PlayerTurn);
    let events = c.take_events();
    assert_eq!(
        events
            .iter()
            .filter(|e| matches!(e, Event::CardDrawn { .. }))
            .count(),
        5
    );
}

#[test]
fn same_seed_same_fight() {
    let a = fight(&[LEECH, EnemyKind::RotHound]);
    let b = fight(&[LEECH, EnemyKind::RotHound]);
    assert_eq!(a.hand, b.hand);
    assert_eq!(a.draw, b.draw);
    assert_eq!(a.enemies[0].hp, b.enemies[0].hp);
    assert_eq!(a.enemies[1].intent, b.enemies[1].intent);
}

#[test]
fn different_fight_index_differs() {
    let a = Combat::new(seed(), 0, &haunter_starter_deck(), 80, 80, &[LEECH]);
    let b = Combat::new(seed(), 1, &haunter_starter_deck(), 80, 80, &[LEECH]);
    assert_ne!(a.hand, b.hand);
}

#[test]
fn cut_deals_damage_and_spends_energy() {
    let mut c = fight(&[LEECH]);
    set_hand(&mut c, &[CardId::Cut]);
    let hp = c.enemies[0].hp;
    play(&mut c, 0, Some(0));
    assert_eq!(c.enemies[0].hp, hp - 6);
    assert_eq!(c.player.energy, 2);
    assert!(c.hand.is_empty());
    assert_eq!(c.discard.len(), 1);
}

#[test]
fn block_absorbs_damage() {
    let mut c = fight(&[LEECH]);
    c.enemies[0].intent = crate::enemy::mire_leech::BITE; // 5 damage
    set_hand(&mut c, &[CardId::Shroud]);
    play(&mut c, 0, None);
    assert_eq!(c.player.block, 5);
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.player.hp, 80);
}

#[test]
fn partial_block_lets_rest_through() {
    let mut c = fight(&[LEECH]);
    c.enemies[0].intent = crate::enemy::mire_leech::BITE;
    c.player.block = 2;
    c.apply(Action::EndTurn).unwrap();
    // Block clears at the start of the player's turn, after the attack.
    assert_eq!(c.player.hp, 77);
}

#[test]
fn weak_reduces_and_vulnerable_increases_damage() {
    let mut weak = Statuses::default();
    weak.add(Status::Weak, 1);
    let mut vuln = Statuses::default();
    vuln.add(Status::Vulnerable, 1);
    let none = Statuses::default();
    assert_eq!(calc_attack(6, &weak, &none), 4);
    assert_eq!(calc_attack(6, &none, &vuln), 9);
    assert_eq!(calc_attack(6, &weak, &vuln), 6);
    let mut strong = Statuses::default();
    strong.add(Status::Strength, 2);
    assert_eq!(calc_attack(6, &strong, &none), 8);
    let mut feeble = Statuses::default();
    feeble.add(Status::Strength, -10);
    assert_eq!(calc_attack(6, &feeble, &none), 0);
}

#[test]
fn frail_and_dexterity_change_block() {
    let mut s = Statuses::default();
    s.add(Status::Dexterity, 2);
    assert_eq!(calc_block(5, &s), 7);
    s.add(Status::Frail, 1);
    assert_eq!(calc_block(5, &s), 5);
}

#[test]
fn sting_is_free_and_applies_weak() {
    let mut c = fight(&[LEECH]);
    set_hand(&mut c, &[CardId::Sting]);
    play(&mut c, 0, Some(0));
    assert_eq!(c.player.energy, 3);
    assert_eq!(c.enemies[0].statuses.get(Status::Weak), 1);
}

#[test]
fn weak_enemy_hits_softer_then_decays() {
    let mut c = fight(&[LEECH]);
    c.enemies[0].intent = crate::enemy::mire_leech::BITE;
    set_hand(&mut c, &[CardId::Sting]);
    play(&mut c, 0, Some(0));
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.player.hp, 80 - 3); // 5 * 0.75 = 3
    assert_eq!(c.enemies[0].statuses.get(Status::Weak), 0);
}

#[test]
fn poison_ticks_then_shrinks() {
    let mut c = fight(&[LEECH]);
    c.enemies[0].hp = 30;
    c.enemies[0].max_hp = 30;
    set_hand(&mut c, &[CardId::VenomKiss]);
    play(&mut c, 0, Some(0));
    assert_eq!(c.enemies[0].statuses.get(Status::Poison), 5);
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.enemies[0].hp, 25);
    assert_eq!(c.enemies[0].statuses.get(Status::Poison), 4);
}

#[test]
fn poison_ignores_block() {
    let mut c = fight(&[EnemyKind::BogWisp]);
    c.enemies[0].hp = 30;
    c.enemies[0].block = 99;
    c.enemies[0].statuses.add(Status::Poison, 3);
    // The wisp's block resets at the start of its turn, then poison hits.
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.enemies[0].hp, 27);
}

#[test]
fn poison_can_win_the_fight() {
    let mut c = fight(&[LEECH]);
    c.enemies[0].hp = 3;
    c.enemies[0].statuses.add(Status::Poison, 3);
    let events = c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.phase, Phase::Won);
    assert!(events.contains(&Event::EnemyDied { enemy: 0 }));
    assert_eq!(events.last(), Some(&Event::Victory));
}

#[test]
fn multi_hit_stops_when_target_dies() {
    let mut c = fight(&[LEECH, LEECH]);
    c.enemies[0].hp = 4;
    set_hand(&mut c, &[CardId::Flurry]);
    let events = play(&mut c, 0, Some(0));
    let hits = events
        .iter()
        .filter(|e| matches!(e, Event::Damage { .. }))
        .count();
    assert_eq!(hits, 2); // 3 damage, then the killing blow; no third
    assert!(!c.enemies[0].is_alive());
    assert!(c.enemies[1].is_alive());
    assert_ne!(c.phase, Phase::Won);
}

#[test]
fn gale_hits_every_living_enemy() {
    let mut c = fight(&[LEECH, LEECH, LEECH]);
    c.enemies[1].hp = 0; // already dead
    let hp0 = c.enemies[0].hp;
    let hp2 = c.enemies[2].hp;
    set_hand(&mut c, &[CardId::Gale]);
    let events = play(&mut c, 0, None);
    assert_eq!(c.enemies[0].hp, hp0 - 4);
    assert_eq!(c.enemies[2].hp, hp2 - 4);
    assert_eq!(
        events
            .iter()
            .filter(|e| matches!(e, Event::Damage { .. }))
            .count(),
        2
    );
}

#[test]
fn fade_makes_the_player_discard() {
    let mut c = fight(&[LEECH]);
    set_hand(&mut c, &[CardId::Fade, CardId::Cut, CardId::Shroud]);
    play(&mut c, 0, None);
    assert_eq!(c.player.block, 7);
    assert_eq!(c.phase, Phase::Discarding { count: 1 });
    // Other actions are refused while a discard is pending.
    assert_eq!(c.apply(Action::EndTurn), Err(ActionError::WrongPhase));
    assert_eq!(
        c.apply(Action::PlayCard {
            hand_index: 0,
            target: Some(0)
        }),
        Err(ActionError::WrongPhase)
    );
    let events = c.apply(Action::Discard { hand_index: 1 }).unwrap();
    assert_eq!(c.phase, Phase::PlayerTurn);
    assert_eq!(c.hand.len(), 1);
    assert!(matches!(events[0], Event::CardDiscarded { card } if card.id == CardId::Shroud));
}

#[test]
fn fade_with_empty_hand_just_gives_block() {
    let mut c = fight(&[LEECH]);
    set_hand(&mut c, &[CardId::Fade]);
    play(&mut c, 0, None);
    assert_eq!(c.phase, Phase::PlayerTurn);
}

#[test]
fn fade_with_one_other_card_discards_it_automatically() {
    let mut c = fight(&[LEECH]);
    set_hand(&mut c, &[CardId::Fade, CardId::Cut]);
    play(&mut c, 0, None);
    assert_eq!(c.phase, Phase::PlayerTurn);
    assert!(c.hand.is_empty());
}

#[test]
fn exhausted_cards_leave_the_game() {
    let mut c = fight(&[LEECH]);
    set_hand(&mut c, &[CardId::Siphon]);
    let before_draw = c.draw.len();
    let events = play(&mut c, 0, None);
    assert_eq!(c.hand.len(), 2);
    assert_eq!(c.draw.len(), before_draw - 2);
    assert_eq!(c.exhaust.len(), 1);
    assert!(c.discard.is_empty());
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::CardExhausted { .. }))
    );
}

#[test]
fn errors_leave_state_untouched() {
    let mut c = fight(&[LEECH]);
    set_hand(&mut c, &[CardId::Cut]);
    c.player.energy = 0;
    assert_eq!(
        c.apply(Action::PlayCard {
            hand_index: 0,
            target: Some(0)
        }),
        Err(ActionError::NotEnoughEnergy)
    );
    c.player.energy = 3;
    assert_eq!(
        c.apply(Action::PlayCard {
            hand_index: 0,
            target: None
        }),
        Err(ActionError::NeedsTarget)
    );
    assert_eq!(
        c.apply(Action::PlayCard {
            hand_index: 0,
            target: Some(7)
        }),
        Err(ActionError::BadTarget)
    );
    assert_eq!(
        c.apply(Action::PlayCard {
            hand_index: 9,
            target: Some(0)
        }),
        Err(ActionError::BadHandIndex)
    );
    assert_eq!(c.hand.len(), 1);
    assert_eq!(c.player.energy, 3);
}

#[test]
fn cannot_target_a_dead_enemy() {
    let mut c = fight(&[LEECH, LEECH]);
    c.enemies[0].hp = 0;
    set_hand(&mut c, &[CardId::Cut]);
    assert_eq!(
        c.apply(Action::PlayCard {
            hand_index: 0,
            target: Some(0)
        }),
        Err(ActionError::BadTarget)
    );
}

#[test]
fn end_turn_cycles_hand_energy_and_block() {
    let mut c = fight(&[LEECH]);
    c.player.energy = 0;
    c.player.block = 9;
    let events = c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.turn, 2);
    assert_eq!(c.hand.len(), 5);
    assert_eq!(c.player.energy, 3);
    assert_eq!(c.player.block, 0);
    assert!(events.contains(&Event::TurnStarted { turn: 2 }));
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::EnemyActed { enemy: 0, .. }))
    );
}

#[test]
fn enemy_picks_a_new_intent_each_turn() {
    let mut c = fight(&[LEECH]);
    let events = c.apply(Action::EndTurn).unwrap();
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::EnemyIntent { enemy: 0, .. }))
    );
}

#[test]
fn discard_pile_reshuffles_when_draw_runs_out() {
    let mut c = fight(&[LEECH]);
    c.draw.truncate(2);
    let total = c.hand.len() + c.draw.len() + c.discard.len();
    let events = c.apply(Action::EndTurn).unwrap();
    assert!(events.contains(&Event::Shuffled));
    assert_eq!(c.hand.len(), 5);
    assert_eq!(c.hand.len() + c.draw.len() + c.discard.len(), total);
}

#[test]
fn drawing_with_nothing_left_is_fine() {
    let mut c = fight(&[LEECH]);
    c.draw.clear();
    c.discard.clear();
    set_hand(&mut c, &[CardId::Siphon]);
    play(&mut c, 0, None);
    assert!(c.hand.is_empty());
}

#[test]
fn hand_is_capped() {
    let mut c = fight(&[LEECH]);
    set_hand(&mut c, &[CardId::Siphon; 10]);
    play(&mut c, 0, None);
    assert_eq!(c.hand.len(), MAX_HAND);
}

#[test]
fn victory_ends_the_fight() {
    let mut c = fight(&[LEECH]);
    c.enemies[0].hp = 1;
    set_hand(&mut c, &[CardId::Cut, CardId::Cut]);
    let events = play(&mut c, 0, Some(0));
    assert_eq!(events.last(), Some(&Event::Victory));
    assert_eq!(c.phase, Phase::Won);
    assert_eq!(c.apply(Action::EndTurn), Err(ActionError::WrongPhase));
    assert_eq!(
        c.apply(Action::PlayCard {
            hand_index: 0,
            target: Some(0)
        }),
        Err(ActionError::WrongPhase)
    );
}

#[test]
fn defeat_when_player_hp_hits_zero() {
    let mut c = fight(&[EnemyKind::RotHound]);
    c.player.hp = 4;
    c.enemies[0].intent = crate::enemy::rot_hound::LUNGE; // 3 x 2
    let events = c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.phase, Phase::Lost);
    assert_eq!(c.player.hp, 0);
    assert_eq!(events.last(), Some(&Event::Defeat));
}

#[test]
fn howl_buffs_the_hound_and_weakens_the_player() {
    let mut c = fight(&[EnemyKind::RotHound]);
    c.enemies[0].intent = crate::enemy::rot_hound::HOWL;
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.enemies[0].statuses.get(Status::Strength), 1);
    // Vulnerable applied during the enemy turn lasts through the player's.
    assert_eq!(c.player.statuses.get(Status::Vulnerable), 1);
}

#[test]
fn wisp_block_protects_it_through_the_players_turn() {
    let mut c = fight(&[EnemyKind::BogWisp]);
    c.enemies[0].intent = crate::enemy::bog_wisp::FLICKER;
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.enemies[0].block, 6);
    let hp = c.enemies[0].hp;
    set_hand(&mut c, &[CardId::Cut]);
    play(&mut c, 0, Some(0));
    assert_eq!(c.enemies[0].hp, hp); // 6 damage fully blocked
    assert_eq!(c.enemies[0].block, 0);
}

#[test]
fn intent_reflects_current_statuses() {
    let mut c = fight(&[LEECH]);
    c.enemies[0].intent = crate::enemy::mire_leech::BITE;
    assert_eq!(c.intent(0).attack, Some((5, 1)));
    c.player.statuses.add(Status::Vulnerable, 1);
    c.touch();
    assert_eq!(c.intent(0).attack, Some((7, 1)));
    c.enemies[0].intent = crate::enemy::mire_leech::LATCH;
    c.touch();
    assert!(c.intent(0).debuff);
}

#[test]
fn full_scripted_fight_is_reproducible() {
    // A trivial policy: play every affordable card at the first living
    // enemy, then end turn. Two runs must produce identical event logs.
    fn run() -> (Vec<Event>, Phase) {
        let mut c = fight(&[LEECH, EnemyKind::BogWisp]);
        let mut log = c.take_events();
        for _ in 0..60 {
            if c.is_over() {
                break;
            }
            let mut acted = false;
            if c.phase == Phase::PlayerTurn {
                for i in 0..c.hand.len() {
                    if c.can_play(i) {
                        let t = c.living_enemies().first().copied();
                        log.extend(
                            c.apply(Action::PlayCard {
                                hand_index: i,
                                target: t,
                            })
                            .unwrap(),
                        );
                        acted = true;
                        break;
                    }
                }
            }
            if !acted {
                let a = match c.phase {
                    Phase::Discarding { .. } => Action::Discard { hand_index: 0 },
                    _ => Action::EndTurn,
                };
                log.extend(c.apply(a).unwrap());
            }
        }
        (log, c.phase)
    }
    let (a, pa) = run();
    let (b, pb) = run();
    assert_eq!(a, b);
    assert_eq!(pa, pb);
    assert!(
        matches!(pa, Phase::Won | Phase::Lost),
        "fight should finish"
    );
}

// ---- new cards, keywords and powers ----------------------------------

fn poison_of(c: &Combat, i: usize) -> i32 {
    c.enemies[i].statuses.get(Status::Poison)
}

fn count_events(events: &[Event], f: impl Fn(&Event) -> bool) -> usize {
    events.iter().filter(|e| f(e)).count()
}

#[test]
fn curdle_doubles_poison_and_does_nothing_without_any() {
    let mut c = fight(&[LEECH]);
    c.enemies[0].statuses.add(Status::Poison, 5);
    set_hand(&mut c, &[CardId::Curdle]);
    play(&mut c, 0, Some(0));
    assert_eq!(poison_of(&c, 0), 10);
    assert_eq!(c.exhaust.len(), 1);

    let mut c = fight(&[LEECH]);
    set_hand(&mut c, &[CardId::Curdle]);
    let events = play(&mut c, 0, Some(0));
    assert_eq!(poison_of(&c, 0), 0);
    assert_eq!(
        count_events(&events, |e| matches!(e, Event::StatusChanged { .. })),
        0
    );
}

#[test]
fn wither_hits_for_twice_the_poison_and_respects_vulnerable() {
    let mut c = fight(&[LEECH]);
    c.enemies[0].hp = 60;
    c.enemies[0].statuses.add(Status::Poison, 6);
    set_hand(&mut c, &[CardId::Wither]);
    play(&mut c, 0, Some(0));
    assert_eq!(c.enemies[0].hp, 48);

    let mut c = fight(&[LEECH]);
    c.enemies[0].hp = 60;
    c.enemies[0].statuses.add(Status::Poison, 6);
    c.enemies[0].statuses.add(Status::Vulnerable, 1);
    set_hand(&mut c, &[CardId::Wither]);
    play(&mut c, 0, Some(0));
    assert_eq!(c.enemies[0].hp, 42, "12 * 1.5 = 18");
}

#[test]
fn wither_with_no_poison_deals_nothing() {
    let mut c = fight(&[LEECH]);
    let hp = c.enemies[0].hp;
    set_hand(&mut c, &[CardId::Wither]);
    let events = play(&mut c, 0, Some(0));
    assert_eq!(c.enemies[0].hp, hp);
    assert_eq!(
        count_events(&events, |e| matches!(e, Event::Damage { .. })),
        0
    );
}

#[test]
fn wither_preview_matches_the_real_hit() {
    let mut c = fight(&[LEECH]);
    c.enemies[0].hp = 99;
    c.enemies[0].statuses.add(Status::Poison, 4);
    c.player.statuses.add(Status::Strength, 1);
    let def = CardId::Wither.def();
    let (shown, _, _) = def
        .damage_preview(&c.player.statuses, &c.enemies[0].statuses)
        .unwrap();
    set_hand(&mut c, &[CardId::Wither]);
    play(&mut c, 0, Some(0));
    assert_eq!(c.enemies[0].hp, 99 - shown);
}

#[test]
fn plague_cloud_poisons_every_living_enemy() {
    let mut c = fight(&[LEECH, LEECH, LEECH]);
    c.enemies[1].hp = 0;
    set_hand(&mut c, &[CardId::PlagueCloud]);
    play(&mut c, 0, None);
    assert_eq!(poison_of(&c, 0), 3);
    assert_eq!(poison_of(&c, 1), 0, "the dead are left alone");
    assert_eq!(poison_of(&c, 2), 3);
}

#[test]
fn creeping_rot_and_festering_cut_combine_effects() {
    let mut c = fight(&[LEECH]);
    let hp = c.enemies[0].hp;
    set_hand(&mut c, &[CardId::CreepingRot, CardId::FesteringCut]);
    play(&mut c, 0, Some(0));
    assert_eq!(poison_of(&c, 0), 4);
    assert_eq!(c.enemies[0].statuses.get(Status::Weak), 1);
    play(&mut c, 0, Some(0));
    assert_eq!(c.enemies[0].hp, hp - 4);
    assert_eq!(poison_of(&c, 0), 7);
}

#[test]
fn sliver_storm_creates_three_playable_slivers() {
    let mut c = fight(&[LEECH]);
    set_hand(&mut c, &[CardId::SliverStorm]);
    let events = play(&mut c, 0, None);
    assert_eq!(c.hand.len(), 3);
    assert!(c.hand.iter().all(|x| x.id == CardId::Sliver));
    assert_eq!(
        count_events(&events, |e| matches!(e, Event::CardAdded { .. })),
        3
    );
    assert_eq!(c.exhaust.len(), 1, "the storm itself exhausts");
    // Created cards have unique ids that don't clash with the deck's.
    let mut uids: Vec<u32> = c.hand.iter().map(|x| x.uid).collect();
    uids.extend(c.draw.iter().map(|x| x.uid));
    uids.extend(c.exhaust.iter().map(|x| x.uid));
    uids.sort();
    let n = uids.len();
    uids.dedup();
    assert_eq!(uids.len(), n);

    // They are free, hit for 4 and exhaust.
    let hp = c.enemies[0].hp;
    play(&mut c, 0, Some(0));
    assert_eq!(c.enemies[0].hp, hp - 4);
    assert_eq!(c.player.energy, 2, "storm cost 1, sliver cost 0");
    assert_eq!(c.exhaust.len(), 2);
}

#[test]
fn created_cards_go_to_the_discard_pile_when_the_hand_is_full() {
    let mut c = fight(&[LEECH]);
    let mut hand = vec![CardId::SliverStorm];
    hand.extend([CardId::Cut; 9]);
    set_hand(&mut c, &hand);
    play(&mut c, 0, None);
    assert_eq!(c.hand.len(), MAX_HAND);
    assert_eq!(c.hand.iter().filter(|x| x.id == CardId::Sliver).count(), 1);
    assert_eq!(
        c.discard.iter().filter(|x| x.id == CardId::Sliver).count(),
        2
    );
}

#[test]
fn small_attacks_hit_the_right_number_of_times() {
    let mut c = fight(&[LEECH]);
    set_hand(&mut c, &[CardId::Skitter]);
    let events = play(&mut c, 0, Some(0));
    assert_eq!(
        count_events(&events, |e| matches!(e, Event::Damage { .. })),
        2
    );

    let mut c = fight(&[LEECH, LEECH]);
    set_hand(&mut c, &[CardId::NeedleStorm]);
    let events = play(&mut c, 0, None);
    assert_eq!(
        count_events(&events, |e| matches!(e, Event::Damage { .. })),
        4
    );
}

#[test]
fn shuffle_step_draws_then_asks_for_a_discard() {
    let mut c = fight(&[LEECH]);
    set_hand(&mut c, &[CardId::ShuffleStep, CardId::Cut]);
    play(&mut c, 0, None);
    assert_eq!(c.hand.len(), 3);
    assert_eq!(c.phase, Phase::Discarding { count: 1 });
    assert_eq!(c.player.energy, 3, "it was free");
}

#[test]
fn a_discarded_lullaby_pays_out_energy() {
    let mut c = fight(&[LEECH]);
    set_hand(&mut c, &[CardId::Fade, CardId::LostLullaby, CardId::Cut]);
    play(&mut c, 0, None); // Fade costs 1
    assert_eq!(c.player.energy, 2);
    assert_eq!(c.phase, Phase::Discarding { count: 1 });
    c.apply(Action::Discard { hand_index: 0 }).unwrap(); // the Lullaby
    assert_eq!(c.player.energy, 3, "+1 from being discarded");
    assert_eq!(c.player.block, 7, "but its block never happens");
}

#[test]
fn a_discarded_deep_sleep_draws_two() {
    let mut c = fight(&[LEECH]);
    set_hand(&mut c, &[CardId::Fade, CardId::DeepSleep]);
    c.draw = (0..6)
        .map(|i| Card {
            uid: 700 + i,
            id: CardId::Cut,
            upgraded: false,
        })
        .collect();
    play(&mut c, 0, None); // only card left is discarded automatically
    assert_eq!(c.hand.len(), 2);
    assert_eq!(c.discard.len(), 2, "Fade and Deep Sleep");
}

#[test]
fn end_of_turn_discards_trigger_nothing() {
    let mut c = fight(&[LEECH]);
    c.player.statuses.add(Status::Spite, 5);
    set_hand(&mut c, &[CardId::LostLullaby, CardId::DeepSleep]);
    let hp = c.enemies[0].hp;
    c.take_events();
    let events = c.apply(Action::EndTurn).unwrap();
    // Energy is reset once for the new turn and nothing else changes it.
    assert_eq!(
        count_events(&events, |e| matches!(e, Event::EnergyChanged { .. })),
        1
    );
    assert_eq!(
        count_events(&events, |e| matches!(e, Event::PowerTriggered { .. })),
        0
    );
    assert_eq!(c.enemies[0].hp, hp);
}

#[test]
fn reckless_dash_discards_random_cards_deterministically() {
    let run = || {
        let mut c = fight(&[LEECH]);
        set_hand(&mut c, &[CardId::RecklessDash, CardId::Cut, CardId::Shroud]);
        play(&mut c, 0, None);
        (c.hand.clone(), c.discard.clone())
    };
    let (hand, discard) = run();
    assert_eq!(run(), (hand.clone(), discard.clone()));
    // 2 other cards + 3 drawn - 2 discarded = 3 in hand.
    assert_eq!(hand.len(), 3);
    assert_eq!(
        discard.len(),
        2,
        "the two discarded cards; the dash exhausts"
    );
}

#[test]
fn random_discards_trigger_discard_effects() {
    for n in 0..20 {
        let mut c = Combat::new(
            Seed::from_bits(n),
            0,
            &haunter_starter_deck(),
            80,
            80,
            &[LEECH],
        );
        c.draw = (0..3)
            .map(|i| Card {
                uid: 800 + i,
                id: CardId::Cut,
                upgraded: false,
            })
            .collect();
        set_hand(&mut c, &[CardId::RecklessDash, CardId::LostLullaby]);
        play(&mut c, 0, None);
        let lullaby_gone = c.discard.iter().any(|x| x.id == CardId::LostLullaby);
        assert_eq!(
            c.player.energy,
            if lullaby_gone { 3 } else { 2 },
            "seed {n}"
        );
    }
}

#[test]
fn reckless_dash_with_a_small_hand_discards_what_it_can() {
    let mut c = fight(&[LEECH]);
    c.draw.clear();
    c.discard.clear();
    set_hand(&mut c, &[CardId::RecklessDash, CardId::Cut]);
    play(&mut c, 0, None);
    assert!(c.hand.is_empty());
    assert_eq!(c.discard.len(), 1);
}

#[test]
fn grudge_punishes_every_discard_and_leaves_play_for_good() {
    let mut c = fight(&[LEECH, LEECH]);
    set_hand(
        &mut c,
        &[CardId::Grudge, CardId::Fade, CardId::Cut, CardId::Cut],
    );
    play(&mut c, 0, None);
    assert_eq!(c.in_play.len(), 1);
    assert!(
        c.discard.is_empty() && c.exhaust.is_empty(),
        "powers use no pile"
    );
    let hp: Vec<i32> = c.enemies.iter().map(|e| e.hp).collect();
    play(&mut c, 0, None); // Fade
    c.apply(Action::Discard { hand_index: 0 }).unwrap();
    for (i, e) in c.enemies.iter().enumerate() {
        assert_eq!(e.hp, hp[i] - 3, "enemy {i}");
    }
}

#[test]
fn grudge_can_win_the_fight() {
    let mut c = fight(&[LEECH]);
    c.player.statuses.add(Status::Spite, 3);
    c.enemies[0].hp = 3;
    set_hand(&mut c, &[CardId::Fade, CardId::Cut, CardId::Cut]);
    play(&mut c, 0, None);
    let events = c.apply(Action::Discard { hand_index: 0 }).unwrap();
    assert_eq!(c.phase, Phase::Won);
    assert_eq!(events.last(), Some(&Event::Victory));
}

#[test]
fn miasma_poisons_everyone_at_the_start_of_each_turn() {
    let mut c = fight(&[LEECH, LEECH]);
    c.enemies[0].hp = 50;
    c.enemies[1].hp = 50;
    set_hand(&mut c, &[CardId::Miasma]);
    play(&mut c, 0, None);
    assert_eq!(poison_of(&c, 0), 0, "it works from next turn");
    c.apply(Action::EndTurn).unwrap();
    assert_eq!((poison_of(&c, 0), poison_of(&c, 1)), (1, 1));
    assert_eq!(c.enemies[0].hp, 50);
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.enemies[0].hp, 49, "one tick of poison");
    assert_eq!(poison_of(&c, 0), 1, "ticked down, then Miasma added one");
    c.apply(Action::EndTurn).unwrap();
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.enemies[0].hp, 47, "powers last the whole fight");
}

#[test]
fn adder_fang_adds_one_to_poison_from_powers_too() {
    // Miasma: 1 a turn becomes 2 on each enemy, however many there are.
    let mut c = fight(&[LEECH, LEECH]);
    c.relics.push(RelicId::AdderFang);
    c.player.statuses.add(Status::Miasma, 1);
    c.apply(Action::EndTurn).unwrap();
    assert_eq!((poison_of(&c, 0), poison_of(&c, 1)), (2, 2));

    // Fangs: each hit that gets through.
    let mut c = fight(&[LEECH]);
    c.relics.push(RelicId::AdderFang);
    c.player.statuses.add(Status::Fangs, 1);
    c.enemies[0].hp = 99;
    set_hand(&mut c, &[CardId::Cut]);
    play(&mut c, 0, Some(0));
    assert_eq!(poison_of(&c, 0), 2);

    // Without the relic, as before.
    let mut c = fight(&[LEECH]);
    c.player.statuses.add(Status::Miasma, 1);
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(poison_of(&c, 0), 1);
}

#[test]
fn miasma_stacks() {
    let mut c = fight(&[LEECH]);
    c.player.energy = 9;
    set_hand(&mut c, &[CardId::Miasma, CardId::Miasma]);
    play(&mut c, 0, None);
    play(&mut c, 0, None);
    assert_eq!(c.player.statuses.get(Status::Miasma), 2);
    assert_eq!(c.in_play.len(), 2);
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(poison_of(&c, 0), 2);
}

#[test]
fn dusk_cloak_blocks_before_the_enemies_act() {
    let mut c = fight(&[LEECH]);
    c.enemies[0].intent = crate::enemy::mire_leech::BITE; // 5 damage
    set_hand(&mut c, &[CardId::DuskCloak]);
    play(&mut c, 0, None);
    let events = c.apply(Action::EndTurn).unwrap();
    assert!(events.contains(&Event::PowerTriggered {
        status: Status::Murk
    }));
    assert_eq!(c.player.hp, 80 - 2, "3 of the 5 damage was blocked");
}

#[test]
fn fangs_poison_what_your_hits_get_past_block_to_hurt() {
    let mut c = fight(&[LEECH, LEECH]);
    c.player.energy = 9;
    set_hand(
        &mut c,
        &[CardId::Fangs, CardId::Cut, CardId::Shroud, CardId::Gale],
    );
    play(&mut c, 0, None); // Fangs
    play(&mut c, 0, Some(1)); // Cut on enemy 1
    assert_eq!((poison_of(&c, 0), poison_of(&c, 1)), (0, 1));
    play(&mut c, 0, None); // Shroud: not an attack
    assert_eq!((poison_of(&c, 0), poison_of(&c, 1)), (0, 1));
    play(&mut c, 0, None); // Gale hits both
    assert_eq!((poison_of(&c, 0), poison_of(&c, 1)), (1, 2));
}

#[test]
fn fangs_do_nothing_when_block_soaks_up_the_hit() {
    let mut c = fight(&[LEECH]);
    c.player.statuses.add(Status::Fangs, 1);
    c.enemies[0].hp = 99;
    c.enemies[0].block = 10;
    set_hand(&mut c, &[CardId::Cut, CardId::Cut]);
    play(&mut c, 0, Some(0)); // 6 into 10 Block
    assert_eq!(poison_of(&c, 0), 0);
    assert_eq!(c.enemies[0].block, 4);
    play(&mut c, 0, Some(0)); // 6 into 4 Block: 2 gets through
    assert_eq!(poison_of(&c, 0), 1);
}

#[test]
fn fangs_poison_every_hit_of_a_multi_hit_attack() {
    let mut c = fight(&[LEECH]);
    c.player.statuses.add(Status::Fangs, 1);
    c.enemies[0].hp = 99;
    set_hand(&mut c, &[CardId::Flurry]);
    play(&mut c, 0, Some(0));
    assert_eq!(poison_of(&c, 0), 3, "three hits, one Poison each");
    // But only the hits that got through.
    let mut c = fight(&[LEECH]);
    c.player.statuses.add(Status::Fangs, 1);
    c.enemies[0].hp = 99;
    c.enemies[0].block = 7;
    set_hand(&mut c, &[CardId::Flurry]);
    play(&mut c, 0, Some(0)); // 3 + 3 blocked, 3rd gets 1 through... 7 block
    assert_eq!(poison_of(&c, 0), 1);
}

#[test]
fn fangs_only_react_to_your_attacks() {
    let mut c = fight(&[LEECH]);
    c.player.statuses.add(Status::Fangs, 1);
    c.enemies[0].hp = 99;
    c.enemies[0].statuses.add(Status::Poison, 3);
    // Poison ticking is not a hit of yours, and neither is Thorns.
    c.enemies[0].intent = crate::enemy::bog_wisp::FLICKER;
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(poison_of(&c, 0), 2, "just the normal tick down");
}

#[test]
fn fangs_do_not_poison_a_target_the_attack_killed() {
    let mut c = fight(&[LEECH, LEECH]);
    c.player.statuses.add(Status::Fangs, 2);
    c.enemies[0].hp = 1;
    set_hand(&mut c, &[CardId::Cut]);
    play(&mut c, 0, Some(0));
    assert_eq!(poison_of(&c, 0), 0);
}

#[test]
fn swift_shadow_makes_later_block_bigger() {
    let mut c = fight(&[LEECH]);
    set_hand(&mut c, &[CardId::SwiftShadow, CardId::Shroud]);
    play(&mut c, 0, None);
    assert_eq!(c.player.statuses.get(Status::Dexterity), 2);
    play(&mut c, 0, None);
    assert_eq!(c.player.block, 7);
}

#[test]
fn powers_stay_out_of_the_piles_even_across_reshuffles() {
    let mut c = fight(&[LEECH]);
    set_hand(&mut c, &[CardId::Miasma]);
    c.draw.clear();
    c.discard.clear();
    play(&mut c, 0, None);
    for _ in 0..4 {
        c.apply(Action::EndTurn).unwrap();
    }
    let in_piles = c.hand.len() + c.draw.len() + c.discard.len() + c.exhaust.len();
    assert_eq!(in_piles, 0, "nothing else was in this deck");
    assert_eq!(c.in_play.len(), 1);
}

#[test]
fn retained_cards_stay_in_hand() {
    let mut c = fight(&[LEECH]);
    set_hand(&mut c, &[CardId::Slink, CardId::Cut]);
    let slink = c.hand[0];
    c.apply(Action::EndTurn).unwrap();
    assert!(c.hand.contains(&slink));
    assert_eq!(c.hand.len(), 6, "5 new cards plus the retained one");
    assert!(!c.discard.contains(&slink));
    assert_eq!(c.discard.iter().filter(|x| x.id == CardId::Cut).count(), 1);
    // And it is still there a turn later.
    c.apply(Action::EndTurn).unwrap();
    assert!(c.hand.contains(&slink));
}

#[test]
fn ethereal_cards_exhaust_if_unplayed_but_not_if_played() {
    let mut c = fight(&[LEECH]);
    set_hand(&mut c, &[CardId::FleetingCut, CardId::FleetingCut]);
    play(&mut c, 0, Some(0));
    assert_eq!(c.discard.len(), 1, "a played ethereal card is discarded");
    let events = c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.exhaust.len(), 1, "the unplayed one is exhausted");
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::CardExhausted { card } if card.id == CardId::FleetingCut))
    );
}

#[test]
fn innate_cards_open_in_your_hand() {
    let mut deck = vec![CardId::Cut; 20];
    deck.push(CardId::Ambush);
    for n in 0..40 {
        let c = Combat::new(Seed::from_bits(n), 0, &deck, 80, 80, &[LEECH]);
        assert!(
            c.hand.iter().any(|x| x.id == CardId::Ambush),
            "seed {n}: {:?}",
            c.hand
        );
    }
}

#[test]
fn several_innate_cards_all_open_in_hand_and_stay_deterministic() {
    let mut deck = vec![CardId::Cut; 20];
    deck.extend([CardId::Ambush; 3]);
    let a = Combat::new(Seed::from_bits(9), 0, &deck, 80, 80, &[LEECH]);
    let b = Combat::new(Seed::from_bits(9), 0, &deck, 80, 80, &[LEECH]);
    assert_eq!(a.hand, b.hand);
    assert_eq!(a.hand.iter().filter(|x| x.id == CardId::Ambush).count(), 3);
}

#[test]
fn a_deck_without_innate_cards_shuffles_as_before() {
    // The partition must not disturb ordinary decks.
    let a = fight(&[LEECH]);
    let mut expected = haunter_starter_deck();
    expected.sort_by_key(|c| c.def().name);
    let mut got: Vec<CardId> = a.hand.iter().chain(a.draw.iter()).map(|c| c.id).collect();
    got.sort_by_key(|c| c.def().name);
    assert_eq!(got, expected);
}

#[test]
fn energy_and_draw_cards() {
    let mut c = fight(&[LEECH]);
    set_hand(&mut c, &[CardId::ColdRush, CardId::Slipstream]);
    let draw_before = c.draw.len();
    play(&mut c, 0, None);
    assert_eq!(c.player.energy, 4);
    assert_eq!(c.draw.len(), draw_before - 2);
    assert_eq!(c.exhaust.len(), 1);
    play(&mut c, 0, None); // Slipstream; drawn cards go after it
    assert_eq!(c.player.block, 4);
}

#[test]
fn haunting_gaze_weakens_and_exposes_everyone() {
    let mut c = fight(&[LEECH, LEECH]);
    set_hand(&mut c, &[CardId::HauntingGaze]);
    play(&mut c, 0, None);
    for e in &c.enemies {
        assert_eq!(e.statuses.get(Status::Weak), 1);
        assert_eq!(e.statuses.get(Status::Vulnerable), 1);
    }
}

#[test]
fn ambush_hits_hard() {
    let mut c = fight(&[LEECH]);
    let hp = c.enemies[0].hp;
    set_hand(&mut c, &[CardId::Ambush]);
    play(&mut c, 0, Some(0));
    assert_eq!(c.enemies[0].hp, hp - 8);
}

#[test]
fn every_card_can_be_played_from_a_fresh_fight() {
    for id in CardId::ALL {
        let mut c = fight(&[LEECH, LEECH]);
        set_hand(&mut c, &[id, CardId::Cut, CardId::Shroud]);
        c.player.energy = 4;
        // Something to use again, for Second Breath.
        c.incense[0] = Some(crate::incense::IncenseId::Stone);
        let def = id.def();
        if def.requires_mush() {
            assert!(!c.can_play(0), "{id:?}");
            assert_eq!(
                c.apply(Action::PlayCard {
                    hand_index: 0,
                    target: Some(0)
                }),
                Err(ActionError::Unplayable)
            );
            c.plant_mush(5);
        }
        let target = (def.target == CardTarget::Enemy).then_some(0);
        let r = c.apply(Action::PlayCard {
            hand_index: 0,
            target,
        });
        if def.unplayable {
            assert_eq!(r, Err(ActionError::Unplayable), "{id:?}");
            continue;
        }
        assert!(r.is_ok(), "{id:?}: {r:?}");
        // Finish any prompt it opened.
        while matches!(c.phase, Phase::Discarding { .. }) {
            c.apply(Action::Discard { hand_index: 0 }).unwrap();
        }
        if matches!(c.phase, Phase::Choosing { .. }) {
            c.apply(Action::ChooseCard { index: 0 }).unwrap();
        }
        if matches!(c.phase, Phase::PickingCard { .. }) {
            c.apply(Action::PickCard(0)).unwrap();
        }
        if c.phase == Phase::PickingIncense {
            c.apply(pick_any_incense(&c)).unwrap();
        }
        // A card that wins the fight leaves nothing to end.
        if c.phase != Phase::Won {
            c.apply(Action::EndTurn).unwrap();
        }
    }
}

// ---- the Keeper's relics ---------------------------------------------------

fn keeper_with_relic(relic: RelicId, hand: &[CardId]) -> Combat {
    let mut c = keeper_fight(&[relic], &[LEECH]);
    set_hand(&mut c, hand);
    c
}

#[test]
fn soot_lens_cheapens_only_big_cards() {
    let c = keeper_with_relic(
        RelicId::SootLens,
        &[CardId::LanternSwing, CardId::Rekindle, CardId::TheLongNight],
    );
    let cost = |i: usize| c.cost_of(&c.hand[i]);
    assert_eq!((cost(0), cost(1), cost(2)), (2, 1, 3));
}

#[test]
fn bottomless_flask_raises_x() {
    let mut c = keeper_with_relic(RelicId::BottomlessFlask, &[CardId::SparkDance]);
    c.enemies[0].hp = 100;
    play(&mut c, 0, Some(0));
    assert_eq!(
        100 - c.enemies[0].hp,
        12,
        "energy 2 is X 3: 2 damage twice, 3 times"
    );
}

#[test]
fn wick_clippings_pay_back_for_exhausting() {
    let mut c = keeper_with_relic(RelicId::WickClippings, &[CardId::TrimTheWick]);
    play(&mut c, 0, None);
    assert_eq!(c.player.statuses.get(Status::Energized), 1);
    end_harmlessly(&mut c);
    assert_eq!(c.player.energy, 2 + 1);
}

#[test]
fn banked_flame_carries_all_unspent_energy() {
    for (left, carried) in [(0, 0), (1, 1), (2, 2), (5, 5)] {
        let mut c = keeper_with_relic(RelicId::BankedFlame, &[CardId::Shutter]);
        c.player.energy = left;
        end_harmlessly(&mut c);
        assert_eq!(c.player.energy, 2 + carried, "{left} left");
        assert_eq!(c.relic_energy, 0, "only once");
    }
}

#[test]
fn ash_crown_adds_energy_and_makes_free_cards_cost_1() {
    let c = keeper_with_relic(
        RelicId::AshCrown,
        &[CardId::Flare, CardId::Shutter, CardId::SparkDance],
    );
    assert_eq!(c.player.energy, 3);
    assert_eq!(c.cost_of(&c.hand[0]), 1, "Flare is free no more");
    assert_eq!(c.cost_of(&c.hand[1]), 1);
    assert_eq!(c.cost_of(&c.hand[2]), 0, "X is X");
}

#[test]
fn furnace_door_cuts_the_whole_deck_for_the_fight() {
    let mut c = keeper_fight(&[RelicId::FurnaceDoor], &[LEECH]);
    assert_eq!(c.hand.len(), 4);
    let before = |c: &Combat| -> Vec<(i32, i32)> {
        c.hand
            .iter()
            .map(|x| (x.def().cost, c.cost_of(x)))
            .collect()
    };
    for (printed, now) in before(&c) {
        assert_eq!(now, (printed - 1).max(0));
    }
    end_harmlessly(&mut c);
    assert!(!c.hand.is_empty());
    for (printed, now) in before(&c) {
        assert_eq!(now, (printed - 1).max(0), "still cut on turn 2");
    }
}

// ---- Final Wick, Open Flue, Chandelier ---------------------------------------

#[test]
fn final_wick_gets_cheaper_with_every_card_played() {
    let mut c = keeper_with(&[
        CardId::FinalWick,
        CardId::Flare,
        CardId::Flare,
        CardId::Kindling,
    ]);
    assert_eq!(c.cost_of(&c.hand[0]), 4);
    play(&mut c, 1, Some(0));
    assert_eq!(c.cost_of(&c.hand[0]), 3);
    assert!(c.can_play(0), "the Flare gave a spare Energy: 3 for 3");
    play(&mut c, 1, Some(0));
    assert_eq!(c.cost_of(&c.hand[0]), 2);
    assert_eq!(c.player.energy, 4);
    c.enemies[0].hp = 100;
    play(&mut c, 0, Some(0));
    assert_eq!(100 - c.enemies[0].hp, 36);
    end_harmlessly(&mut c);
    let wick = CardId::FinalWick.def();
    assert!(wick.cheaper_per_play);
    assert_eq!(
        wick.description(),
        "Deal 36 damage. Costs 1 less for each card played this turn."
    );
}

#[test]
fn open_flue_cuts_a_random_card_at_the_start_of_each_turn() {
    let mut c = keeper_fight(&[], &[LEECH]);
    c.player.statuses.add(Status::OpenTheFlue, 1);
    for _ in 0..3 {
        end_harmlessly(&mut c);
        let cut = c
            .hand
            .iter()
            .filter(|x| c.cost_of(x) + 1 == x.def().cost)
            .count();
        assert_eq!(cut, 1, "one card is cut");
    }
    // Two stacks cut two cards.
    c.player.statuses.add(Status::OpenTheFlue, 1);
    end_harmlessly(&mut c);
    let cut = c
        .hand
        .iter()
        .filter(|x| c.cost_of(x) < x.def().cost)
        .count();
    assert_eq!(cut, 2);
}

#[test]
fn chandelier_burns_the_hand_for_cards_and_energy() {
    let mut c = keeper_with(&[
        CardId::Chandelier,
        CardId::Singe,
        CardId::Singe,
        CardId::Shutter,
    ]);
    play(&mut c, 0, None);
    assert_eq!(c.exhaust.len(), 3);
    assert_eq!(c.player.energy, 3, "spent 2, gained 3");
    assert_eq!(c.hand.len(), 3, "drew as many as it burned");
    assert!(c.discard.iter().any(|x| x.id == CardId::Chandelier));
}

#[test]
fn chandelier_with_an_empty_hand_does_nothing() {
    let mut c = keeper_with(&[CardId::Chandelier]);
    play(&mut c, 0, None);
    assert!(c.exhaust.is_empty() && c.hand.is_empty());
    assert_eq!(c.player.energy, 0, "X spent it all");
}

#[test]
fn chandelier_sets_off_exhaust_relics_for_every_card() {
    let mut c = keeper_with_relic(
        RelicId::WickClippings,
        &[CardId::Chandelier, CardId::Singe, CardId::Singe],
    );
    play(&mut c, 0, None);
    assert_eq!(c.player.statuses.get(Status::Energized), 2);
}

#[test]
fn the_new_cards_read_clearly() {
    let text = |id: CardId| id.def().description();
    assert_eq!(
        text(CardId::Chandelier),
        "Exhaust your hand. Draw that many. Gain that much Energy."
    );
    assert_eq!(
        text(CardId::OpenTheFlue),
        "Turn start: a random card in your hand costs 1 less."
    );
    assert_eq!(CardId::Chandelier.def().cost_label(), "X");
}

// ---- the Keeper's cards ----------------------------------------------------

#[test]
fn x_attacks_hit_x_times() {
    let mut c = keeper_with(&[CardId::SparkDance]);
    let hp = c.enemies[0].hp;
    play(&mut c, 0, Some(0));
    assert_eq!(hp - c.enemies[0].hp, 8, "2 damage twice, X is 2");
    assert_eq!(c.player.energy, 0);

    let mut c = keeper_with(&[CardId::Wildfire]);
    let hp = c.enemies[0].hp;
    play(&mut c, 0, None);
    assert_eq!(hp - c.enemies[0].hp, 4, "2 damage, X is 2");
}

#[test]
fn burn_bright_gives_strength_for_each_x() {
    let mut c = keeper_with(&[CardId::BurnBright]);
    play(&mut c, 0, None);
    assert_eq!(c.player.statuses.get(Status::Strength), 2);
}

#[test]
fn fan_the_flame_is_permanent_strength() {
    let mut c = keeper_with(&[CardId::FanTheFlame]);
    play(&mut c, 0, None);
    assert_eq!(c.player.statuses.get(Status::Strength), 2);
    assert_eq!(CardId::FanTheFlame.def().kind, CardKind::Power);
}

#[test]
fn wick_trimmer_makes_attacks_cheaper_but_not_skills() {
    let mut c = keeper_with(&[CardId::WickTrimmer, CardId::LanternSwing, CardId::Shutter]);
    play(&mut c, 0, None);
    assert_eq!(c.cost_of(&c.hand[0]), 2, "a 3-cost Attack costs 1 less");
    assert_eq!(c.cost_of(&c.hand[1]), 1, "a Skill is unchanged");
}

#[test]
fn cinder_pass_lets_a_heavy_card_through() {
    let mut c = keeper_with(&[CardId::CinderPass, CardId::LanternSwing]);
    assert!(!c.can_play(1));
    play(&mut c, 0, None);
    assert!(c.can_play(0), "3 cost less 2 is 1, and 2 energy is left");
    let hp = c.enemies[0].hp;
    c.enemies[0].hp = 100;
    play(&mut c, 0, Some(0));
    assert_eq!(100 - c.enemies[0].hp, 18);
    assert!(hp > 0);
    assert_eq!(c.player.energy, 1);
}

#[test]
fn energy_cards_move_energy() {
    let mut c = keeper_with(&[CardId::TrimTheWick, CardId::BankTheCoals, CardId::LampOil]);
    play(&mut c, 0, None);
    assert_eq!(c.player.energy, 3);
    assert_eq!(c.exhaust.len(), 1, "Trim Wick exhausts");
    play(&mut c, 0, None);
    play(&mut c, 0, None);
    assert_eq!(c.player.statuses.get(Status::Energized), 5);
    assert_eq!(c.player.energy, 1);
}

#[test]
fn guttering_trades_hp_for_energy() {
    let mut c = keeper_with(&[CardId::Guttering]);
    let hp = c.player.hp;
    play(&mut c, 0, None);
    assert_eq!(c.player.hp, hp - 3);
    assert_eq!(c.player.energy, 3, "2 spent 1, gained 2");
}

#[test]
fn blood_price_deals_15_and_costs_4_hp() {
    let mut c = keeper_with(&[CardId::BloodPrice]);
    c.enemies[0].hp = 100;
    c.player.block = 20;
    let hp = c.player.hp;
    play(&mut c, 0, Some(0));
    assert_eq!(c.enemies[0].hp, 85);
    assert_eq!(c.player.hp, hp - 4);
    assert_eq!(c.player.block, 20, "Block does not reduce the loss");
}

#[test]
fn blood_price_upgraded_deals_20() {
    let mut c = keeper_with(&[CardId::BloodPrice]);
    c.hand[0].upgraded = true;
    c.enemies[0].hp = 100;
    let hp = c.player.hp;
    play(&mut c, 0, Some(0));
    assert_eq!(c.enemies[0].hp, 80);
    assert_eq!(c.player.hp, hp - 4);
}

#[test]
fn rekindle_and_stoke_cut_what_is_in_hand() {
    let mut c = keeper_with(&[CardId::Rekindle, CardId::LanternSwing, CardId::Pyre]);
    play(&mut c, 0, None);
    let cut: Vec<i32> = c.hand.iter().map(|x| c.cost_of(x) - x.def().cost).collect();
    assert_eq!(
        cut.iter().filter(|&&d| d == -1).count(),
        1,
        "one card, by 1"
    );
    assert_eq!(cut.iter().filter(|&&d| d == 0).count(), 1);

    let mut c = keeper_with(&[CardId::Stoke, CardId::LanternSwing]);
    play(&mut c, 0, None);
    assert!(
        c.hand.iter().any(|x| c.cost_of(x) == 2),
        "the costly card is cut"
    );
}

#[test]
fn upgraded_rekindle_cuts_one_card_by_two() {
    let mut c = keeper_with(&[CardId::Rekindle, CardId::LanternSwing]);
    c.hand[0].upgraded = true;
    let base = c.hand[1].def().cost;
    assert!(base >= 2);
    play(&mut c, 0, None);
    assert_eq!(c.hand.len(), 1);
    assert_eq!(c.cost_of(&c.hand[0]), base - 2);
    assert_eq!(
        CardId::Rekindle.def().description(),
        "Gain 5 Block. A random card in your hand costs 1 less this turn."
    );
    assert_eq!(
        CardId::Rekindle.upgraded_def().description(),
        "Gain 5 Block. A random card in your hand costs 2 less this turn."
    );
}

#[test]
fn the_big_hits_hit_big() {
    for (card, damage) in [
        (CardId::LanternSwing, 18),
        (CardId::Pyre, 22),
        (CardId::TheLongNight, 42),
    ] {
        let mut c = keeper_with(&[card]);
        c.player.energy = 4;
        c.enemies[0].hp = 100;
        play(&mut c, 0, Some(0));
        assert_eq!(100 - c.enemies[0].hp, damage, "{card:?}");
    }
}

#[test]
fn the_keepers_cards_read_clearly() {
    let text = |id: CardId| id.def().description();
    assert_eq!(
        text(CardId::Flicker),
        "Deal 2 damage 3 times. Gain 3 Block."
    );
    assert_eq!(
        text(CardId::EmberRain),
        "Deal 3 damage 3 times to ALL enemies. Gain 4 Block."
    );
    assert_eq!(text(CardId::SparkDance), "X times: Deal 2 damage 2 times.");
    assert_eq!(
        text(CardId::Wildfire),
        "X times: Deal 2 damage to ALL enemies."
    );
    assert_eq!(
        text(CardId::BurnBright),
        "X times: Gain 1 Strength. Exhaust."
    );
    assert_eq!(text(CardId::FanTheFlame), "Gain 2 Strength.");
    assert_eq!(text(CardId::WickTrimmer), "Your Attacks cost 1 less.");
    assert_eq!(
        text(CardId::Guttering),
        "Gain 4 Block. Gain 2 Energy. Lose 3 HP. Exhaust."
    );
    assert_eq!(text(CardId::Pyre), "Deal 22 damage. Gain 6 Block. Exhaust.");
}

#[test]
fn the_keeper_can_block_with_more_than_shutter_but_the_starters_are_unchanged() {
    let text = |id: CardId| id.def().description();
    // The starting deck stays as it was.
    assert_eq!(text(CardId::Singe), "Deal 6 damage.");
    assert_eq!(text(CardId::Shutter), "Gain 5 Block.");
    assert_eq!(text(CardId::Kindling), "Gain 1 Energized. Draw 1.");
    assert_eq!(text(CardId::Flare), "Deal 4 damage. Gain 1 Energy.");
    // Some of the cards he is offered block as well.
    for id in [
        CardId::Flicker,
        CardId::LanternSwing,
        CardId::EmberRain,
        CardId::Pyre,
        CardId::ColdFurnace,
        CardId::TheLongNight,
        CardId::TrimTheWick,
        CardId::BankTheCoals,
        CardId::CinderPass,
        CardId::Rekindle,
        CardId::LampOil,
        CardId::Guttering,
    ] {
        assert!(text(id).contains("Block"), "{id:?}: {}", text(id));
        assert!(id.upgraded_def().description().contains("Block"), "{id:?}");
    }
}

struct Xorshift(u64);
impl Xorshift {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
}

/// Every card in the game, many times over, thrown at the engine: cards
/// are never lost or duplicated, and nothing panics.
#[test]
fn cards_are_conserved_across_random_play_with_every_card() {
    let mut deck: Vec<CardId> = CardId::ALL
        .into_iter()
        .filter(|c| *c != CardId::Sliver)
        .collect();
    deck.extend(CardId::REWARD_POOL);
    for n in 0..24u64 {
        let mut c = Combat::new(
            Seed::from_bits(n * 31 + 5),
            0,
            &deck,
            200,
            200,
            &[LEECH, EnemyKind::RotHound, EnemyKind::BogWisp],
        );
        let mut created = count_events(&c.take_events(), |e| matches!(e, Event::CardAdded { .. }));
        let mut rng = Xorshift(0x9E37_79B9_7F4A_7C15 ^ (n + 1));
        for _ in 0..400 {
            if c.is_over() {
                break;
            }
            let action = match c.phase {
                Phase::Discarding { .. } => Action::Discard {
                    hand_index: rng.below(c.hand.len() as u64) as usize,
                },
                Phase::Choosing { .. } => Action::ChooseCard { index: 0 },
                Phase::PickingCard { .. } => Action::PickCard(0),
                Phase::PickingIncense => pick_any_incense(&c),
                _ => {
                    let playable: Vec<usize> =
                        (0..c.hand.len()).filter(|&i| c.can_play(i)).collect();
                    if playable.is_empty() || rng.below(10) == 0 {
                        Action::EndTurn
                    } else {
                        let i = playable[rng.below(playable.len() as u64) as usize];
                        let living = c.living_enemies();
                        Action::PlayCard {
                            hand_index: i,
                            target: Some(living[rng.below(living.len() as u64) as usize]),
                        }
                    }
                }
            };
            let events = c
                .apply(action)
                .unwrap_or_else(|e| panic!("seed {n}: {action:?}: {e:?}"));
            created += count_events(&events, |e| matches!(e, Event::CardAdded { .. }));

            let total =
                c.hand.len() + c.draw.len() + c.discard.len() + c.exhaust.len() + c.in_play.len();
            assert_eq!(
                total,
                deck.len() + created,
                "seed {n}: cards lost or duplicated"
            );
            assert!(c.hand.len() <= MAX_HAND, "seed {n}");
            assert!(c.player.energy >= 0, "seed {n}");
            let mut uids: Vec<u32> = c
                .hand
                .iter()
                .chain(&c.draw)
                .chain(&c.discard)
                .chain(&c.exhaust)
                .chain(&c.in_play)
                .map(|x| x.uid)
                .collect();
            uids.sort();
            let len = uids.len();
            uids.dedup();
            assert_eq!(uids.len(), len, "seed {n}: duplicate card uid");
        }
    }
}

// ---- relics ----------------------------------------------------------

fn fight_relics(relics: &[RelicId], enemies: &[EnemyKind]) -> Combat {
    Combat::with_relics(seed(), 0, &haunter_starter_deck(), 80, 80, enemies, relics)
}

fn keeper_fight(relics: &[RelicId], enemies: &[EnemyKind]) -> Combat {
    Combat::with_base_energy(
        seed(),
        0,
        &haunter_starter_deck(),
        80,
        80,
        enemies,
        relics,
        crate::character::Character::Keeper.base_energy(),
    )
}

#[test]
fn the_keeper_gets_2_energy_every_turn() {
    let mut c = keeper_fight(&[], &[LEECH]);
    assert_eq!(c.player.energy, 2);
    assert_eq!(c.energy_per_turn(), 2);
    c.enemies[0].intent = crate::enemy::bog_wisp::FLICKER;
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.player.energy, 2);
}

#[test]
fn relic_bonuses_add_to_the_characters_base() {
    let c = keeper_fight(&[RelicId::ObsidianCrown], &[LEECH]);
    assert_eq!(c.energy_per_turn(), 3);
    assert_eq!(c.player.energy, 3);
}

#[test]
fn energy_next_turn_arrives_once() {
    let mut c = keeper_fight(&[], &[LEECH]);
    set_hand(&mut c, &[CardId::ProbeEnergyNext]);
    play(&mut c, 0, None);
    assert_eq!(c.player.energy, 1);
    assert_eq!(c.player.statuses.get(Status::Energized), 2);
    c.enemies[0].intent = crate::enemy::bog_wisp::FLICKER;
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.player.energy, 4);
    assert_eq!(c.player.statuses.get(Status::Energized), 0);
    c.enemies[0].intent = crate::enemy::bog_wisp::FLICKER;
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.player.energy, 2, "only once");
}

#[test]
fn queued_energy_stacks() {
    let mut c = keeper_fight(&[], &[LEECH]);
    set_hand(&mut c, &[CardId::ProbeEnergyNext, CardId::ProbeEnergyNext]);
    play(&mut c, 0, None);
    play(&mut c, 0, None);
    assert_eq!(c.player.statuses.get(Status::Energized), 4);
}

// ---- cost cuts -------------------------------------------------------------

fn card_in(c: &Combat, uid: u32) -> Card {
    c.hand
        .iter()
        .chain(&c.discard)
        .chain(&c.draw)
        .find(|x| x.uid == uid)
        .copied()
        .expect("the card is somewhere")
}

fn keeper_with(hand: &[CardId]) -> Combat {
    let mut c = keeper_fight(&[], &[LEECH]);
    set_hand(&mut c, hand);
    c
}

fn end_harmlessly(c: &mut Combat) {
    c.enemies[0].intent = crate::enemy::bog_wisp::FLICKER;
    c.apply(Action::EndTurn).unwrap();
}

#[test]
fn a_heavy_card_needs_a_cut_at_2_energy() {
    let mut c = keeper_with(&[CardId::ProbeHeavy]);
    assert!(!c.can_play(0));
    let before = (c.player.energy, c.hand.clone(), c.enemies[0].hp);
    let attempt = c.apply(Action::PlayCard {
        hand_index: 0,
        target: Some(0),
    });
    assert!(matches!(attempt, Err(ActionError::NotEnoughEnergy)));
    assert_eq!((c.player.energy, c.hand.clone(), c.enemies[0].hp), before);
    let uid = c.hand[0].uid;
    c.cut_cost(uid, 1, CostUntil::EndOfTurn);
    assert!(c.can_play(0));
    assert_eq!(c.cost_of(&c.hand[0]), 2);
    play(&mut c, 0, Some(0));
    assert_eq!(c.player.energy, 0);
}

#[test]
fn a_turn_cut_ends_with_the_turn() {
    let mut c = keeper_with(&[CardId::ProbeHeavy]);
    let uid = c.hand[0].uid;
    c.cut_cost(uid, 1, CostUntil::EndOfTurn);
    end_harmlessly(&mut c);
    assert_eq!(c.cost_of(&card_in(&c, uid)), 3);
}

#[test]
fn a_turn_cut_survives_a_discard_and_redraw_the_same_turn() {
    let mut c = keeper_with(&[CardId::ProbeHeavy]);
    let uid = c.hand[0].uid;
    c.cut_cost(uid, 1, CostUntil::EndOfTurn);
    let card = c.hand.remove(0);
    c.discard.push(card);
    let card = c.discard.pop().unwrap();
    c.hand.push(card);
    assert_eq!(c.cost_of(&c.hand[0]), 2);
}

#[test]
fn a_combat_cut_follows_the_card_between_piles_and_turns() {
    let mut c = keeper_with(&[CardId::ProbeHeavy]);
    let uid = c.hand[0].uid;
    c.cut_cost(uid, 1, CostUntil::EndOfCombat);
    end_harmlessly(&mut c);
    assert_eq!(c.cost_of(&card_in(&c, uid)), 2);
    end_harmlessly(&mut c);
    assert_eq!(c.cost_of(&card_in(&c, uid)), 2);
}

#[test]
fn costs_never_go_below_zero() {
    let mut c = keeper_with(&[CardId::ProbeHeavy]);
    let uid = c.hand[0].uid;
    c.cut_cost(uid, 5, CostUntil::EndOfTurn);
    assert_eq!(c.cost_of(&c.hand[0]), 0);
}

#[test]
fn cut_next_card_is_used_by_any_card_played() {
    let mut c = keeper_with(&[CardId::ProbeCutNext, CardId::ProbeFree, CardId::ProbeHeavy]);
    play(&mut c, 0, None);
    assert_eq!(c.next_card_cut, 2);
    assert_eq!(c.cost_of(&c.hand[1]), 1);
    play(&mut c, 0, None);
    assert_eq!(c.next_card_cut, 0, "even a free card uses it up");
    assert_eq!(c.cost_of(&c.hand[0]), 3);
}

#[test]
fn an_unused_next_card_cut_is_gone_next_turn() {
    let mut c = keeper_with(&[CardId::ProbeCutNext]);
    play(&mut c, 0, None);
    end_harmlessly(&mut c);
    assert_eq!(c.next_card_cut, 0);
}

#[test]
fn cut_hand_cuts_every_card_in_hand_only() {
    let mut c = keeper_with(&[CardId::ProbeCutHand, CardId::ProbeHeavy, CardId::ProbeHeavy]);
    play(&mut c, 0, None);
    assert!(c.hand.iter().all(|x| c.cost_of(x) == 2));
    c.hand.push(Card {
        uid: 5000,
        id: CardId::ProbeHeavy,
        upgraded: false,
    });
    assert_eq!(c.cost_of(&c.hand[2]), 3, "drawn later: not cut");
}

#[test]
fn cut_random_picks_a_playable_costly_card_and_is_seeded() {
    let pick = || {
        let mut c = keeper_with(&[
            CardId::ProbeCutRandom,
            CardId::ProbeHeavy,
            CardId::ProbeHeavy,
            CardId::ProbeHeavy,
        ]);
        play(&mut c, 0, None);
        let cut: Vec<usize> = (0..c.hand.len())
            .filter(|&i| c.cost_of(&c.hand[i]) == 2)
            .collect();
        assert_eq!(cut.len(), 1);
        cut[0]
    };
    assert_eq!(pick(), pick());
    let mut c = keeper_with(&[CardId::ProbeCutRandom, CardId::ProbeFree]);
    play(&mut c, 0, None);
    assert!(c.cost_cuts.is_empty(), "a free card is not worth cutting");
}

#[test]
fn a_cut_with_nothing_to_cut_draws_no_random_number() {
    let mut played = keeper_with(&[CardId::ProbeCutRandom, CardId::ProbeFree]);
    play(&mut played, 0, None);
    let mut control = keeper_with(&[CardId::ProbeFree]);
    assert_eq!(
        played.rng_shuffle.below(1_000_000),
        control.rng_shuffle.below(1_000_000)
    );
}

#[test]
fn a_relic_and_a_status_discount_attacks() {
    let mut c = keeper_fight(&[RelicId::ProbeLantern], &[LEECH]);
    set_hand(&mut c, &[CardId::ProbeHeavy, CardId::Shroud]);
    assert_eq!(c.cost_of(&c.hand[0]), 2, "the relic");
    assert_eq!(c.cost_of(&c.hand[1]), 1, "a Skill is unchanged");
    c.player.statuses.add(Status::ProbeHush, 1);
    assert_eq!(c.cost_of(&c.hand[0]), 1, "and the status");
    c.player.statuses.add(Status::ProbeHush, 5);
    assert_eq!(c.cost_of(&c.hand[0]), 0);
}

#[test]
fn the_glove_counts_a_card_cut_to_free() {
    let mut c = keeper_fight(&[RelicId::CutpursesGlove], &[LEECH]);
    set_hand(&mut c, &[CardId::Cut]);
    let uid = c.hand[0].uid;
    c.cut_cost(uid, 1, CostUntil::EndOfTurn);
    let events = play(&mut c, 0, Some(0));
    assert!(glowed(&events, RelicId::CutpursesGlove));
    assert_eq!(c.hand.len(), 1, "the Glove drew a card");
}

// ---- X cost ----------------------------------------------------------------

#[test]
fn an_x_card_spends_everything_and_repeats() {
    let mut c = keeper_with(&[CardId::ProbeX]);
    let hp = c.enemies[0].hp;
    play(&mut c, 0, Some(0));
    assert_eq!(hp - c.enemies[0].hp, 6, "3 damage, twice");
    assert_eq!(c.player.energy, 0);
}

#[test]
fn an_x_card_at_zero_energy_does_nothing_but_is_played() {
    let mut c = keeper_with(&[CardId::ProbeX, CardId::ProbeXExhaust]);
    c.player.energy = 0;
    let (hp, uid, exhausting) = (c.enemies[0].hp, c.hand[0].uid, c.hand[1].uid);
    assert!(c.can_play(0));
    play(&mut c, 0, Some(0));
    assert_eq!(c.enemies[0].hp, hp);
    assert!(c.discard.iter().any(|x| x.uid == uid));
    play(&mut c, 0, None);
    assert!(c.exhaust.iter().any(|x| x.uid == exhausting));
}

#[test]
fn a_flat_x_card_resolves_once() {
    let mut c = keeper_with(&[CardId::ProbeXFlat]);
    play(&mut c, 0, None);
    assert_eq!(c.player.block, 5);
    assert_eq!(c.player.energy, 0);
}

#[test]
fn x_bonus_adds_to_x() {
    let mut c = keeper_fight(&[RelicId::ProbeCandle], &[LEECH]);
    set_hand(&mut c, &[CardId::ProbeX, CardId::ProbeX]);
    c.player.energy = 1;
    let hp = c.enemies[0].hp;
    play(&mut c, 0, Some(0));
    assert_eq!(hp - c.enemies[0].hp, 6, "energy 1 and a bonus of 1 is X 2");
    let hp = c.enemies[0].hp;
    play(&mut c, 0, Some(0));
    assert_eq!(
        hp - c.enemies[0].hp,
        3,
        "no energy left: X is just the bonus"
    );
}

#[test]
fn an_x_card_leaves_the_next_card_cut_alone() {
    let mut c = keeper_with(&[CardId::ProbeCutNext, CardId::ProbeX]);
    play(&mut c, 0, None);
    play(&mut c, 0, Some(0));
    assert_eq!(c.next_card_cut, 2);
}

#[test]
fn a_repeating_x_card_can_kill_mid_loop() {
    let mut c = keeper_with(&[CardId::ProbeX]);
    c.enemies[0].hp = 1;
    c.player.energy = 3;
    play(&mut c, 0, Some(0));
    assert_eq!(c.phase, Phase::Won);
}

#[test]
fn cards_played_counts_this_turn_and_resets() {
    let mut c = keeper_with(&[CardId::ProbeFree, CardId::ProbeFree, CardId::ProbeFree]);
    assert_eq!(c.cards_played, 0);
    play(&mut c, 0, None);
    play(&mut c, 0, None);
    assert_eq!(c.cards_played, 2);
    end_harmlessly(&mut c);
    assert_eq!(c.cards_played, 0);
}

#[test]
fn a_relic_hears_every_exhausted_card() {
    // Played and exhausted:
    let mut c = keeper_fight(&[RelicId::ProbeAsh], &[LEECH]);
    set_hand(&mut c, &[CardId::Siphon]);
    play(&mut c, 0, None);
    assert_eq!(c.player.statuses.get(Status::Energized), 1);
    // Ethereal at the end of the turn:
    let mut c = keeper_fight(&[RelicId::ProbeAsh], &[LEECH]);
    set_hand(&mut c, &[CardId::Haze]);
    end_harmlessly(&mut c);
    assert_eq!(
        c.player.energy, 3,
        "2 base and 1 queued by the exhausted Haze"
    );
}

#[test]
fn the_lanterns_discount_is_for_the_first_card_each_turn() {
    let mut c = keeper_fight(&[RelicId::KeepersLantern], &[LEECH]);
    c.enemies[0].hp = 100;
    set_hand(&mut c, &[CardId::Singe, CardId::Singe, CardId::Singe]);
    assert_eq!(c.cost_of(&c.hand[0]), 0);
    play(&mut c, 0, Some(0));
    assert_eq!(c.player.energy, 2, "the first card was free");
    assert_eq!(c.cost_of(&c.hand[0]), 1);
    play(&mut c, 0, Some(0));
    assert_eq!(c.player.energy, 1);
    end_harmlessly(&mut c);
    set_hand(&mut c, &[CardId::Singe]);
    assert_eq!(c.cost_of(&c.hand[0]), 0, "back next turn");
}

#[test]
fn the_haunter_still_gets_3() {
    let c = fight(&[LEECH]);
    assert_eq!(c.base_energy, ENERGY_PER_TURN);
    assert_eq!(c.player.energy, 3);
}

fn glowed(events: &[Event], relic: RelicId) -> bool {
    events.contains(&Event::RelicTriggered { relic })
}

#[test]
fn quiet_bell_blocks_when_the_discard_pile_is_reshuffled() {
    let mut c = fight_relics(&[RelicId::QuietBell], &[LEECH]);
    c.draw.clear();
    c.discard = vec![
        Card {
            uid: 70,
            id: CardId::Cut,
            upgraded: false,
        },
        Card {
            uid: 71,
            id: CardId::Cut,
            upgraded: false,
        },
        Card {
            uid: 72,
            id: CardId::Cut,
            upgraded: false,
        },
    ];
    set_hand(&mut c, &[CardId::Siphon]);
    let events = play(&mut c, 0, None);
    assert!(events.contains(&Event::Shuffled));
    assert!(glowed(&events, RelicId::QuietBell));
    assert_eq!(c.player.block, 4);
}

#[test]
fn quiet_bell_stays_quiet_without_a_reshuffle() {
    let mut c = fight_relics(&[RelicId::QuietBell], &[LEECH]);
    set_hand(&mut c, &[CardId::Siphon]);
    play(&mut c, 0, None);
    assert_eq!(c.player.block, 0);
}

#[test]
fn whetstone_chip_boosts_only_the_first_attack_of_the_fight() {
    let mut c = fight_relics(&[RelicId::WhetstoneChip], &[LEECH]);
    c.enemies[0].hp = 99;
    set_hand(&mut c, &[CardId::Shroud, CardId::Cut, CardId::Cut]);
    play(&mut c, 0, None); // a Skill doesn't use it up
    assert_eq!(
        c.player.statuses.get(Status::Power),
        4,
        "shown from the start"
    );
    let events = play(&mut c, 0, Some(0));
    assert!(events.contains(&Event::PowerTriggered {
        status: Status::Power
    }));
    assert_eq!(c.player.statuses.get(Status::Power), 0, "spent");
    assert_eq!(c.enemies[0].hp, 99 - 10, "6 + 4");
    play(&mut c, 0, Some(0));
    assert_eq!(c.enemies[0].hp, 99 - 10 - 6, "only the first");
}

#[test]
fn whetstone_chip_counts_strength_and_vulnerable() {
    let mut c = fight_relics(&[RelicId::WhetstoneChip], &[LEECH]);
    c.enemies[0].hp = 99;
    c.player.statuses.add(Status::Strength, 2);
    c.enemies[0].statuses.add(Status::Vulnerable, 1);
    set_hand(&mut c, &[CardId::Cut]);
    play(&mut c, 0, Some(0));
    // (6 + 4 + 2) * 1.5
    assert_eq!(c.enemies[0].hp, 99 - 18);
}

#[test]
fn whetstone_chip_boosts_every_hit_on_every_target_of_the_first_attack() {
    let mut c = fight_relics(&[RelicId::WhetstoneChip], &[LEECH, LEECH]);
    c.enemies[0].hp = 99;
    c.enemies[1].hp = 99;
    set_hand(&mut c, &[CardId::Gale]);
    play(&mut c, 0, None);
    assert_eq!((c.enemies[0].hp, c.enemies[1].hp), (99 - 8, 99 - 8));

    let mut c = fight_relics(&[RelicId::WhetstoneChip], &[LEECH]);
    c.enemies[0].hp = 99;
    set_hand(&mut c, &[CardId::Flurry]);
    play(&mut c, 0, Some(0));
    assert_eq!(c.enemies[0].hp, 99 - 3 * (3 + 4), "each of the three hits");
}

#[test]
fn whetstone_chip_is_not_wasted_on_a_card_that_misses_everything() {
    // It is used up by the first Attack played, but never leaks into
    // later damage from something else.
    let mut c = fight_relics(&[RelicId::WhetstoneChip], &[LEECH, LEECH]);
    c.enemies[0].hp = 1;
    c.enemies[1].hp = 99;
    set_hand(&mut c, &[CardId::Cut, CardId::Skitter]);
    play(&mut c, 0, Some(0)); // kills enemy 0 using the bonus
    play(&mut c, 0, Some(1));
    assert_eq!(c.enemies[1].hp, 99 - 4, "2 x 2, no leftover bonus");
}

#[test]
fn cutpurses_glove_draws_on_the_first_free_card_each_turn() {
    let mut c = fight_relics(&[RelicId::CutpursesGlove], &[LEECH]);
    c.enemies[0].hp = 99;
    set_hand(&mut c, &[CardId::Sting, CardId::Sting, CardId::Cut]);
    let events = play(&mut c, 0, Some(0));
    assert!(glowed(&events, RelicId::CutpursesGlove));
    assert_eq!(c.hand.len(), 3, "2 left + 1 drawn");
    let events = play(&mut c, 0, Some(0));
    assert!(
        !glowed(&events, RelicId::CutpursesGlove),
        "only once a turn"
    );
    assert_eq!(c.hand.len(), 2);
    // Paid cards don't count.
    play(&mut c, 0, Some(0)); // Cut (cost 1)
    c.apply(Action::EndTurn).unwrap();
    set_hand(&mut c, &[CardId::Sting]);
    let before = c.hand.len();
    play(&mut c, 0, Some(0));
    assert_eq!(c.hand.len(), before - 1 + 1, "a new turn resets it");
}

#[test]
fn widows_comb_spreads_poison_from_a_dying_enemy() {
    let mut c = fight_relics(&[RelicId::WidowsComb], &[LEECH, LEECH, LEECH]);
    c.enemies[0].hp = 1;
    c.enemies[0].statuses.add(Status::Poison, 5);
    c.enemies[1].statuses.add(Status::Poison, 2);
    c.enemies[2].hp = 0; // already dead: gets nothing
    set_hand(&mut c, &[CardId::Cut]);
    let events = play(&mut c, 0, Some(0));
    assert!(glowed(&events, RelicId::WidowsComb));
    assert_eq!(poison_of(&c, 1), 7);
    assert_eq!(poison_of(&c, 2), 0);
}

#[test]
fn widows_comb_gives_all_the_poison_to_just_one_enemy() {
    for _ in 0..8 {
        let mut c = fight_relics(&[RelicId::WidowsComb], &[LEECH, LEECH, LEECH]);
        c.enemies[0].hp = 1;
        c.enemies[0].statuses.add(Status::Poison, 5);
        set_hand(&mut c, &[CardId::Cut]);
        play(&mut c, 0, Some(0));
        let got: Vec<i32> = (1..3).map(|i| poison_of(&c, i)).collect();
        assert_eq!(got.iter().sum::<i32>(), 5, "{got:?}");
        assert!(got.contains(&5) && got.contains(&0), "{got:?}");
    }
}

#[test]
fn widows_comb_works_when_poison_itself_kills() {
    let mut c = fight_relics(&[RelicId::WidowsComb], &[LEECH, LEECH]);
    c.enemies[0].hp = 3;
    c.enemies[0].statuses.add(Status::Poison, 5);
    c.enemies[1].hp = 99;
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.enemies[0].hp, 0);
    // 5 from the dead one, then one tick of it (5 -> 4)... on its own turn.
    assert!(poison_of(&c, 1) >= 4, "{}", poison_of(&c, 1));
}

#[test]
fn without_widows_comb_poison_dies_with_the_enemy() {
    let mut c = fight(&[LEECH, LEECH]);
    c.enemies[0].hp = 1;
    c.enemies[0].statuses.add(Status::Poison, 5);
    set_hand(&mut c, &[CardId::Cut]);
    play(&mut c, 0, Some(0));
    assert_eq!(poison_of(&c, 1), 0);
}

#[test]
fn widows_comb_has_nothing_to_spread_to_for_the_last_enemy() {
    let mut c = fight_relics(&[RelicId::WidowsComb], &[LEECH]);
    c.enemies[0].hp = 1;
    c.enemies[0].statuses.add(Status::Poison, 5);
    set_hand(&mut c, &[CardId::Cut]);
    let events = play(&mut c, 0, Some(0));
    assert!(!glowed(&events, RelicId::WidowsComb));
    assert_eq!(c.phase, Phase::Won);
}

#[test]
fn stillwater_pearl_keeps_block_across_turns() {
    let mut c = fight_relics(&[RelicId::StillwaterPearl], &[LEECH]);
    c.enemies[0].intent = crate::enemy::bog_wisp::FLICKER; // not an attack
    set_hand(&mut c, &[CardId::Shroud]);
    play(&mut c, 0, None);
    assert_eq!(c.player.block, 5);
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.player.block, 5, "it did not expire");
    set_hand(&mut c, &[CardId::Shroud]);
    play(&mut c, 0, None);
    assert_eq!(c.player.block, 10, "and it stacks");
}

#[test]
fn the_pearl_keeps_at_most_12_block() {
    let mut c = fight_relics(&[RelicId::StillwaterPearl], &[LEECH]);
    c.enemies[0].intent = crate::enemy::bog_wisp::FLICKER;
    c.player.block = 30;
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.player.block, KEPT_BLOCK);
    assert_eq!(KEPT_BLOCK, 12);
    c.player.block = 7;
    c.enemies[0].intent = crate::enemy::bog_wisp::FLICKER;
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.player.block, 7, "less than the cap is all kept");
}

#[test]
fn block_expires_normally_without_the_pearl() {
    let mut c = fight(&[LEECH]);
    c.enemies[0].intent = crate::enemy::bog_wisp::FLICKER;
    set_hand(&mut c, &[CardId::Shroud]);
    play(&mut c, 0, None);
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.player.block, 0);
}

#[test]
fn obsidian_crown_trades_a_card_for_an_energy() {
    let mut c = fight_relics(&[RelicId::ObsidianCrown], &[LEECH]);
    assert_eq!(c.player.energy, 4);
    assert_eq!(c.hand.len(), 4);
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.player.energy, 4);
    assert_eq!(c.hand.len(), 4);
}

#[test]
fn bloodied_banner_starts_each_fight_with_strength() {
    let c = fight_relics(&[RelicId::BloodiedBanner], &[LEECH]);
    assert_eq!(c.player.statuses.get(Status::Strength), 3);
}

#[test]
fn overfull_satchel_draws_more_every_turn_but_hurts_once_per_combat() {
    let mut c = fight_relics(&[RelicId::OverfullSatchel], &[LEECH]);
    assert_eq!(c.hand.len(), 7);
    assert_eq!(c.player.hp, 77);
    c.enemies[0].intent = crate::enemy::bog_wisp::FLICKER; // harmless
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.player.hp, 77, "not again at the next turn");
    assert_eq!(c.hand.len(), 7);
}

#[test]
fn overfull_satchel_can_be_the_death_of_you() {
    let mut c = Combat::with_relics(
        seed(),
        0,
        &haunter_starter_deck(),
        3,
        80,
        &[LEECH],
        &[RelicId::OverfullSatchel],
    );
    assert_eq!(c.phase, Phase::Lost);
    assert_eq!(c.player.hp, 0);
    assert!(c.take_events().contains(&Event::Defeat));
}

#[test]
fn gnaw_damage_is_soaked_by_block() {
    let mut c = fight(&[LEECH]);
    c.enemies[0].intent = crate::enemy::bog_wisp::FLICKER;
    set_hand(&mut c, &[CardId::Gnaw, CardId::Gnaw]);
    c.player.block = 20;
    // Steadfast keeps Block across the turn change so the soak can be read off.
    c.apply_status(Combatant::Player, Status::Steadfast, 20);
    let hp = c.player.hp;
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.player.hp, hp);
    assert_eq!(c.player.block, 20 - 6);
}

#[test]
fn gnaw_hurts_when_there_is_no_block() {
    let mut c = fight(&[LEECH]);
    c.enemies[0].intent = crate::enemy::bog_wisp::FLICKER;
    set_hand(&mut c, &[CardId::Gnaw, CardId::Gnaw]);
    c.player.block = 0;
    let hp = c.player.hp;
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.player.hp, hp - 6);
}

#[test]
fn haze_is_exhausted_at_end_of_turn_and_costs_nothing() {
    let mut c = fight(&[LEECH]);
    c.enemies[0].intent = crate::enemy::bog_wisp::FLICKER;
    set_hand(&mut c, &[CardId::Haze]);
    let hp = c.player.hp;
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.player.hp, hp);
    assert!(c.exhaust.iter().any(|x| x.id == CardId::Haze));
    assert!(!c.discard.iter().any(|x| x.id == CardId::Haze));
}

#[test]
fn torpor_slows_only_the_next_draw() {
    let mut c = fight(&[LEECH]);
    c.enemies[0].intent = crate::enemy::bog_wisp::FLICKER;
    set_hand(&mut c, &[CardId::Torpor, CardId::Torpor]);
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.hand.len(), 1, "5 drawn, less 2 for each Torpor");
    c.enemies[0].intent = crate::enemy::bog_wisp::FLICKER;
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.hand.len(), 5, "back to normal");
}

#[test]
fn chalice_of_rot_poisons_every_enemy_from_the_start() {
    let c = fight_relics(&[RelicId::ChaliceOfRot], &[LEECH, EnemyKind::BogWisp]);
    assert_eq!(poison_of(&c, 0), 6);
    assert_eq!(poison_of(&c, 1), 6);
}

#[test]
fn the_chalices_poison_gets_adder_fangs_extra() {
    let c = fight_relics(&[RelicId::ChaliceOfRot, RelicId::AdderFang], &[LEECH]);
    assert_eq!(poison_of(&c, 0), 7);
}

#[test]
fn the_chalices_poison_actually_hurts() {
    let mut c = fight_relics(&[RelicId::ChaliceOfRot], &[EnemyKind::RotHound]);
    let hp = c.enemies[0].hp;
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.enemies[0].hp, hp - 6);
}

#[test]
fn relics_stack_without_trouble() {
    for relics in [
        &RelicId::ALL[..],
        &[
            RelicId::ObsidianCrown,
            RelicId::OverfullSatchel,
            RelicId::StillwaterPearl,
        ][..],
    ] {
        let mut c = fight_relics(relics, &[LEECH, EnemyKind::RotHound]);
        for _ in 0..6 {
            if c.is_over() {
                break;
            }
            let playable: Vec<usize> = (0..c.hand.len()).filter(|&i| c.can_play(i)).collect();
            if let Some(&i) = playable.first() {
                let target = c.living_enemies().first().copied();
                let _ = c.apply(Action::PlayCard {
                    hand_index: i,
                    target,
                });
                while matches!(c.phase, Phase::Discarding { .. }) {
                    c.apply(Action::Discard { hand_index: 0 }).unwrap();
                }
                if matches!(c.phase, Phase::PickingCard { .. }) {
                    c.apply(Action::PickCard(0)).unwrap();
                }
                if c.phase == Phase::PickingIncense {
                    c.apply(pick_any_incense(&c)).unwrap();
                }
            }
            if !c.is_over() {
                c.apply(Action::EndTurn).unwrap();
            }
        }
    }
}

// ---- new enemy mechanics ------------------------------------------

fn kinds_alive(c: &Combat) -> Vec<EnemyKind> {
    c.enemies
        .iter()
        .filter(|e| e.is_alive())
        .map(|e| e.kind)
        .collect()
}

fn acted(events: &[Event], enemy: usize) -> bool {
    events
        .iter()
        .any(|e| matches!(e, Event::EnemyActed { enemy: x, .. } if *x == enemy))
}

#[test]
fn burn_cannot_be_played_and_bites_at_the_end_of_your_turn() {
    let mut c = fight(&[LEECH]);
    c.enemies[0].intent = crate::enemy::bog_wisp::FLICKER;
    set_hand(&mut c, &[CardId::Burn, CardId::Burn, CardId::Cut]);
    assert!(!c.can_play(0));
    assert_eq!(
        c.apply(Action::PlayCard {
            hand_index: 0,
            target: None
        }),
        Err(ActionError::Unplayable)
    );
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.player.hp, 80 - 4, "2 each");
    assert_eq!(
        c.discard.iter().filter(|x| x.id == CardId::Burn).count(),
        2,
        "they go to the discard pile like anything else"
    );
}

#[test]
fn burn_is_soaked_up_by_block() {
    let mut c = fight(&[LEECH]);
    c.enemies[0].intent = crate::enemy::bog_wisp::FLICKER;
    set_hand(&mut c, &[CardId::Burn, CardId::Burn]);
    c.player.block = 3;
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.player.hp, 80 - 1, "4 damage, 3 blocked");
}

#[test]
fn burn_can_kill_and_can_be_discarded_away() {
    let mut c = fight(&[LEECH]);
    c.player.hp = 2;
    set_hand(&mut c, &[CardId::Burn]);
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.phase, Phase::Lost);

    let mut c = fight(&[LEECH]);
    set_hand(&mut c, &[CardId::Fade, CardId::Burn]);
    play(&mut c, 0, None);
    assert!(c.hand.is_empty(), "the only card left was discarded");
    assert!(c.discard.iter().any(|x| x.id == CardId::Burn));
    c.enemies[0].intent = crate::enemy::bog_wisp::FLICKER;
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.player.hp, 80, "discarded in time, so it never bites");
}

#[test]
fn dust_shuffles_a_burn_into_your_discard_pile() {
    let mut c = fight(&[EnemyKind::CinderMoth]);
    c.enemies[0].intent = crate::enemy::cinder_moth::DUST;
    let events = c.apply(Action::EndTurn).unwrap();
    let burns = |c: &Combat| {
        c.hand
            .iter()
            .chain(&c.draw)
            .chain(&c.discard)
            .filter(|x| x.id == CardId::Burn)
            .count()
    };
    assert_eq!(burns(&c), 1);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::CardAdded { card } if card.id == CardId::Burn))
    );
}

#[test]
fn a_rat_steals_a_card_and_the_thief_gives_it_back_when_killed() {
    let mut c = fight(&[EnemyKind::GutterRat]);
    c.enemies[0].hp = 99;
    c.enemies[0].intent = crate::enemy::gutter_rat::STEAL_MOVE;
    let total = |c: &Combat| {
        c.hand.len()
            + c.draw.len()
            + c.discard.len()
            + c.exhaust.len()
            + c.enemies.iter().filter(|e| e.stolen.is_some()).count()
    };
    let before = total(&c);
    let events = c.apply(Action::EndTurn).unwrap();
    let stolen = c.enemies[0].stolen.expect("it stole something");
    assert!(events.contains(&Event::CardStolen {
        enemy: 0,
        card: stolen
    }));
    assert_eq!(total(&c), before, "nothing lost: the rat is holding it");
    assert!(
        ![&c.hand, &c.draw, &c.discard]
            .iter()
            .any(|p| p.contains(&stolen))
    );

    // Kill it.
    c.enemies[0].hp = 1;
    set_hand(&mut c, &[CardId::Cut]);
    let events = play(&mut c, 0, Some(0));
    assert!(events.contains(&Event::CardReturned { card: stolen }));
    assert!(c.discard.contains(&stolen));
    assert!(c.enemies[0].stolen.is_none());
}

#[test]
fn a_rat_holding_a_card_does_not_steal_a_second_one() {
    let mut c = fight(&[EnemyKind::GutterRat]);
    c.enemies[0].hp = 99;
    c.enemies[0].intent = crate::enemy::gutter_rat::STEAL_MOVE;
    c.apply(Action::EndTurn).unwrap();
    let first = c.enemies[0].stolen;
    c.enemies[0].intent = crate::enemy::gutter_rat::STEAL_MOVE;
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.enemies[0].stolen, first);
}

#[test]
fn stealing_from_empty_piles_does_nothing() {
    let mut c = fight(&[EnemyKind::GutterRat]);
    c.enemies[0].intent = crate::enemy::gutter_rat::STEAL_MOVE;
    c.draw.clear();
    c.discard.clear();
    c.hand.clear();
    c.apply(Action::EndTurn).unwrap();
    assert!(c.enemies[0].stolen.is_none());
}

#[test]
fn thorns_hurt_you_for_each_hit_unless_block_soaks_them_up() {
    let mut c = fight(&[EnemyKind::DrownedWarden]);
    c.enemies[0].hp = 99;
    c.enemies[0].statuses.add(Status::Thorns, 2);
    c.player.block = 3;
    set_hand(&mut c, &[CardId::Cut, CardId::Flurry]);
    play(&mut c, 0, Some(0));
    assert_eq!(c.player.hp, 80, "2 damage, all blocked");
    assert_eq!(c.player.block, 1);
    play(&mut c, 0, Some(0));
    assert_eq!(c.player.hp, 80 - 5, "three hits, 2 each, 1 blocked");
    assert_eq!(c.player.block, 0);
}

#[test]
fn thorns_still_bite_when_the_blow_kills_and_poison_never_triggers_them() {
    let mut c = fight(&[EnemyKind::DrownedWarden, LEECH]);
    c.enemies[0].hp = 1;
    c.enemies[0].statuses.add(Status::Thorns, 3);
    set_hand(&mut c, &[CardId::Cut]);
    play(&mut c, 0, Some(0));
    assert_eq!(c.player.hp, 77);

    let mut c = fight(&[EnemyKind::DrownedWarden]);
    c.enemies[0].hp = 50;
    c.enemies[0].statuses.add(Status::Thorns, 3);
    c.enemies[0].statuses.add(Status::Poison, 5);
    c.enemies[0].intent = crate::enemy::drowned_warden::GUARD;
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.player.hp, 80, "poison ticks don't count as attacks");
}

fn thorny_fight(intent: EnemyMove) -> Combat {
    let mut c = fight(&[LEECH]);
    c.enemies[0].hp = 50;
    c.enemies[0].intent = intent;
    c.player.statuses.add(Status::Thorns, 3);
    c
}

#[test]
fn a_ward_turns_the_next_hits_into_1_damage_and_then_wears_off() {
    let mut c = fight(&[LEECH]);
    c.enemies[0].hp = 50;
    c.enemies[0].statuses.add(Status::Ward, 2);
    set_hand(&mut c, &[CardId::Cut, CardId::Cut, CardId::Cut]);
    play(&mut c, 0, Some(0));
    assert_eq!(c.enemies[0].hp, 49);
    assert_eq!(c.enemies[0].statuses.get(Status::Ward), 1);
    play(&mut c, 0, Some(0));
    assert_eq!(c.enemies[0].hp, 48);
    assert_eq!(c.enemies[0].statuses.get(Status::Ward), 0);
    // The third hit is a full one.
    play(&mut c, 0, Some(0));
    assert_eq!(c.enemies[0].hp, 42);
}

#[test]
fn each_hit_of_a_multi_hit_card_uses_up_a_ward() {
    let mut c = fight(&[LEECH]);
    c.enemies[0].hp = 50;
    c.enemies[0].statuses.add(Status::Ward, 2);
    set_hand(&mut c, &[CardId::Flurry]);
    play(&mut c, 0, Some(0));
    // Flurry hits 3 times for 3: two warded (1 each) and one full.
    assert_eq!(c.enemies[0].hp, 50 - 1 - 1 - 3);
    assert_eq!(c.enemies[0].statuses.get(Status::Ward), 0);
}

#[test]
fn poison_ignores_a_ward() {
    let mut c = fight(&[LEECH]);
    c.enemies[0].hp = 50;
    c.enemies[0].statuses.add(Status::Ward, 2);
    c.enemies[0].statuses.add(Status::Poison, 5);
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.enemies[0].statuses.get(Status::Ward), 2);
    assert!(c.enemies[0].hp <= 45, "{}", c.enemies[0].hp);
}

#[test]
fn a_warded_enemys_damage_preview_reads_1() {
    let mut c = fight(&[LEECH]);
    c.enemies[0].statuses.add(Status::Ward, 1);
    let def = CardId::Cut.def();
    let (shown, printed, hits) = def
        .damage_preview(&c.player.statuses, &c.enemies[0].statuses)
        .unwrap();
    assert_eq!((shown, printed, hits), (1, 6, 1));
}

#[test]
fn some_enemies_start_the_fight_warded() {
    let c = fight(&[EnemyKind::ReedShade, EnemyKind::BogWisp]);
    assert_eq!(c.enemies[0].statuses.get(Status::Ward), 1);
    assert_eq!(c.enemies[1].statuses.get(Status::Ward), 0);
    let c = fight(&[EnemyKind::GlassGolem, EnemyKind::EmberImp]);
    assert_eq!(c.enemies[0].statuses.get(Status::Ward), 2);
    assert_eq!(c.enemies[1].statuses.get(Status::Ward), 0);
}

#[test]
fn the_first_hit_on_a_reed_shade_does_1_and_the_next_is_full() {
    let mut c = fight(&[EnemyKind::ReedShade]);
    let hp = c.enemies[0].hp;
    set_hand(&mut c, &[CardId::Cut, CardId::Cut]);
    play(&mut c, 0, Some(0));
    assert_eq!(c.enemies[0].hp, hp - 1);
    play(&mut c, 0, Some(0));
    assert_eq!(c.enemies[0].hp, hp - 1 - 6);
}

#[test]
fn a_glass_golem_mends_a_ward_on_its_third_move() {
    let mut c = fight(&[EnemyKind::GlassGolem]);
    c.enemies[0].statuses.add(Status::Ward, -2);
    assert_eq!(c.enemies[0].intent, crate::enemy::glass_golem::SPLINTER);
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.enemies[0].intent, crate::enemy::glass_golem::SHATTER);
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.enemies[0].intent, crate::enemy::glass_golem::MEND);
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.enemies[0].statuses.get(Status::Ward), 1);
}

#[test]
fn spore_shot_gives_7_block() {
    let mut c = fight(&[LEECH]);
    set_hand(&mut c, &[CardId::SporeShot]);
    play(&mut c, 0, Some(0));
    assert_eq!(c.player.block, 7);
}

#[test]
fn thorns_bite_mush_once_per_card_and_never_you_or_kill_him() {
    let mut c = fight(&[LEECH]);
    c.plant_mush(5);
    c.enemies[0].statuses.add(Status::Thorns, 2);
    let hp = c.player.hp;
    set_hand(&mut c, &[CardId::GillVolley]);
    play(&mut c, 0, Some(0));
    assert_eq!(c.player.hp, hp, "Mush's hits do not recoil on you");
    assert_eq!(c.mush().unwrap().hp, 3, "once per card, not per hit");
    c.enemies[0].statuses.add(Status::Thorns, 10);
    set_hand(&mut c, &[CardId::MushJab]);
    play(&mut c, 0, Some(0));
    assert_eq!(c.mush().unwrap().hp, 1, "he is left at 1");
}

#[test]
fn thorns_from_your_own_cards_bite_mush_while_he_is_out_and_you_when_he_is_not() {
    let mut c = fight(&[LEECH]);
    c.enemies[0].hp = 100;
    c.enemies[0].max_hp = 100;
    c.enemies[0].statuses.add(Status::Thorns, 2);
    c.plant_mush(5);
    let hp = c.player.hp;
    set_hand(&mut c, &[CardId::Cut, CardId::Cut]);
    play(&mut c, 0, Some(0));
    assert_eq!(c.player.hp, hp, "Mush takes it");
    assert_eq!(c.mush().unwrap().hp, 3);
    c.remove_mush();
    play(&mut c, 0, Some(0));
    assert_eq!(c.player.hp, hp - 2, "no Mush, no one in the way");
}

#[test]
fn your_block_takes_the_thorns_bite_before_mush_does() {
    let mut c = fight(&[LEECH]);
    c.enemies[0].hp = 100;
    c.enemies[0].max_hp = 100;
    c.enemies[0].statuses.add(Status::Thorns, 4);
    c.plant_mush(5);
    c.player.block = 3;
    let hp = c.player.hp;
    set_hand(&mut c, &[CardId::Cut]);
    play(&mut c, 0, Some(0));
    assert_eq!(c.player.hp, hp);
    assert_eq!(c.player.block, 0);
    assert_eq!(c.mush().unwrap().hp, 4, "Block took 3 of the 4");
}

#[test]
fn a_mush_that_comes_back_mid_fight_is_at_least_3_hp() {
    let mut c = fight(&[LEECH]);
    c.plant_mush(5);
    c.remove_mush();
    c.grow_mush(1);
    assert_eq!(c.mush().map(|m| (m.hp, m.max_hp)), Some((3, 3)));
}

#[test]
fn the_mortsafe_locks_first_and_wards_itself_for_two_hits() {
    let mut c = fight(&[EnemyKind::Mortsafe]);
    assert_eq!(c.enemies[0].intent, crate::enemy::mortsafe::LOCK);
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.enemies[0].statuses.get(Status::Ward), 2);
    assert_eq!(c.enemies[0].intent, crate::enemy::mortsafe::RATTLE);
}

#[test]
fn bramble_veil_gives_thorns_only_until_your_next_turn() {
    let mut c = fight(&[LEECH]);
    c.enemies[0].hp = 50;
    c.enemies[0].intent = crate::enemy::mire_leech::BITE;
    set_hand(&mut c, &[CardId::BrambleVeil]);
    play(&mut c, 0, None);
    assert_eq!(c.player.statuses.get(Status::Thorns), 2);
    c.apply(Action::EndTurn).unwrap();
    // They bit back while the enemy attacked...
    assert_eq!(c.enemies[0].hp, 48);
    // ...and are gone when your next turn starts.
    assert_eq!(c.player.statuses.get(Status::Thorns), 0);
}

#[test]
fn barbed_wick_gives_thorns_only_until_your_next_turn_too() {
    let mut c = fight(&[LEECH]);
    set_hand(&mut c, &[CardId::BarbedWick]);
    play(&mut c, 0, None);
    assert_eq!(c.player.statuses.get(Status::Thorns), 2);
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.player.statuses.get(Status::Thorns), 0);
}

#[test]
fn the_thorns_powers_still_last_the_whole_fight() {
    let mut c = fight(&[LEECH]);
    set_hand(&mut c, &[CardId::BriarHide]);
    play(&mut c, 0, None);
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.player.statuses.get(Status::Thorns), 3);
}

#[test]
fn bramble_veil_keeps_the_thorns_you_already_had() {
    let mut c = fight(&[LEECH]);
    c.player.statuses.add(Status::Thorns, 3);
    set_hand(&mut c, &[CardId::BrambleVeil, CardId::BrambleVeil]);
    play(&mut c, 0, None);
    play(&mut c, 0, None);
    assert_eq!(
        c.player.statuses.get(Status::Thorns),
        7,
        "they stack this turn"
    );
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(
        c.player.statuses.get(Status::Thorns),
        3,
        "only the veils' wear off"
    );
}

#[test]
fn an_enemy_that_hits_you_takes_your_thorns() {
    let mut c = thorny_fight(crate::enemy::mire_leech::BITE);
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.enemies[0].hp, 47);
    assert_eq!(c.player.hp, 75);
}

#[test]
fn thorns_reflect_when_block_stops_the_whole_hit() {
    let mut c = thorny_fight(crate::enemy::mire_leech::BITE);
    c.apply_status(Combatant::Player, Status::Steadfast, 50);
    c.player.block = 50;
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.player.hp, 80);
    assert_eq!(c.enemies[0].hp, 47);
}

#[test]
fn thorns_reflect_per_hit_of_a_multi_hit_attack() {
    let mut c = thorny_fight(crate::enemy::gale_harrier::DIVE);
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.enemies[0].hp, 41);
}

#[test]
fn thorns_reflect_when_the_mushroom_takes_the_hit() {
    let mut c = fight(&[LEECH]);
    c.enemies[0].hp = 50;
    c.enemies[0].intent = crate::enemy::mire_leech::BITE;
    c.player.statuses.add(Status::Thorns, 2);
    c.plant_mush(10);
    c.player.block = 2;
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.player.hp, 80, "Block and the Mush absorbed the whole hit");
    let mush = c.mush().expect("the Mush survives");
    assert_eq!(mush.hp, 10 - 3, "Block went first, then Mush HP");
    assert_eq!(c.enemies[0].hp, 48, "attacker lost the 2 Thorns");
}

#[test]
fn poison_burn_and_gnaw_do_not_trigger_your_thorns() {
    let mut c = thorny_fight(crate::enemy::bog_wisp::FLICKER);
    c.player.statuses.add(Status::Poison, 2);
    set_hand(&mut c, &[CardId::Burn, CardId::Gnaw]);
    c.apply(Action::EndTurn).unwrap();
    assert!(c.player.hp < 80, "the player did take non-attack damage");
    assert_eq!(c.enemies[0].hp, 50);
}

#[test]
fn the_attackers_block_soaks_your_thorns() {
    let mut c = thorny_fight(crate::enemy::mire_leech::BITE);
    // Enemy Block is cleared as its turn starts, so act directly.
    c.enemies[0].block = 2;
    c.enemy_act(0);
    assert_eq!(c.enemies[0].hp, 49);
}

#[test]
fn thorns_can_kill_the_attacker_and_stop_its_remaining_hits() {
    let mut c = fight(&[LEECH, EnemyKind::GutterRat]);
    c.enemies[0].hp = 3;
    c.enemies[0].intent = crate::enemy::gale_harrier::DIVE; // 6 x 3
    c.enemies[1].intent = crate::enemy::bog_wisp::FLICKER;
    c.player.statuses.add(Status::Thorns, 3);
    c.apply(Action::EndTurn).unwrap();
    assert!(!c.enemies[0].is_alive());
    assert_eq!(c.player.hp, 74, "only the first hit landed");
}

#[test]
fn an_attacker_killed_by_thorns_does_not_finish_its_move() {
    let mut c = fight(&[EnemyKind::Sexton, EnemyKind::GutterRat]);
    c.enemies[0].hp = 3;
    c.enemies[0].intent = crate::enemy::sexton::TITHE; // Attack 7, then add Gnaw
    c.enemies[1].intent = crate::enemy::bog_wisp::FLICKER;
    c.player.statuses.add(Status::Thorns, 3);
    set_hand(&mut c, &[]);
    c.apply(Action::EndTurn).unwrap();
    assert!(!c.enemies[0].is_alive());
    let gnaws = c.discard.iter().filter(|x| x.id == CardId::Gnaw).count();
    assert_eq!(gnaws, 0, "a dead Sexton adds no Gnaw");
}

#[test]
fn thorns_that_kill_the_last_enemy_win_the_fight() {
    let mut c = thorny_fight(crate::enemy::mire_leech::BITE);
    c.enemies[0].hp = 3;
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.phase, Phase::Won);
}

#[test]
fn the_intent_preview_does_not_change_the_fight() {
    let c = thorny_fight(crate::enemy::gale_harrier::DIVE);
    let (hp, enemy_hp) = (c.player.hp, c.enemies[0].hp);
    let _ = c.enemy_turn_preview();
    let _ = c.intent(0);
    assert_eq!((c.player.hp, c.enemies[0].hp), (hp, enemy_hp));
}

#[test]
fn the_warden_gains_thorns_when_it_guards() {
    let mut c = fight(&[EnemyKind::DrownedWarden]);
    assert_eq!(c.enemies[0].intent, crate::enemy::drowned_warden::GUARD);
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.enemies[0].statuses.get(Status::Thorns), 1);
    assert_eq!(c.enemies[0].intent, crate::enemy::drowned_warden::SMASH);
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.enemies[0].intent, crate::enemy::drowned_warden::GUARD);
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.enemies[0].statuses.get(Status::Thorns), 2, "it stacks");
}

#[test]
fn the_pilgrim_grows_stronger_every_turn() {
    let mut c = Combat::new(
        seed(),
        0,
        &haunter_starter_deck(),
        200,
        200,
        &[EnemyKind::HollowPilgrim],
    );
    assert_eq!(c.enemies[0].intent, crate::enemy::hollow_pilgrim::CHANT);
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.enemies[0].statuses.get(Status::Ritual), 1);
    assert_eq!(c.enemies[0].statuses.get(Status::Strength), 1);
    let mut hp = c.player.hp;
    for expected in [5, 6, 7, 8] {
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(hp - c.player.hp, expected);
        hp = c.player.hp;
    }
}

#[test]
fn croak_strengthens_the_toads_allies_but_not_the_toad() {
    let mut c = fight(&[EnemyKind::LanternToad, LEECH, EnemyKind::RotHound]);
    c.enemies[0].intent = crate::enemy::lantern_toad::CROAK;
    c.enemies[1].intent = crate::enemy::bog_wisp::FLICKER;
    c.enemies[2].intent = crate::enemy::bog_wisp::FLICKER;
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.enemies[0].statuses.get(Status::Strength), 0);
    assert_eq!(c.enemies[1].statuses.get(Status::Strength), 1);
    assert_eq!(c.enemies[2].statuses.get(Status::Strength), 1);
    assert_eq!(c.enemies[0].block, 6, "it guards itself instead");
}

#[test]
fn croak_skips_the_dead() {
    let mut c = fight(&[EnemyKind::LanternToad, LEECH]);
    c.enemies[1].hp = 0;
    c.enemies[0].intent = crate::enemy::lantern_toad::CROAK;
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.enemies[1].statuses.get(Status::Strength), 0);
}

#[test]
fn a_dying_spore_cluster_leaves_two_sporelings() {
    let mut c = fight(&[EnemyKind::SporeCluster, LEECH]);
    c.enemies[0].hp = 3;
    set_hand(&mut c, &[CardId::Cut]);
    let events = play(&mut c, 0, Some(0));
    assert!(events.contains(&Event::EnemyDied { enemy: 0 }));
    // One where it stood, one in a new place at the end of the field.
    for slot in [0, 2] {
        assert!(events.contains(&Event::EnemySpawned {
            enemy: slot,
            kind: EnemyKind::Sporeling
        }));
    }
    assert_eq!(c.enemies.len(), 3);
    let (lo, hi) = EnemyKind::Sporeling.hp_range();
    for slot in [0, 2] {
        assert_eq!(c.enemies[slot].kind, EnemyKind::Sporeling);
        assert!((lo..=hi).contains(&c.enemies[slot].hp));
    }
    assert_eq!(c.enemies[1].kind, LEECH);
    assert_eq!(c.phase, Phase::PlayerTurn);
}

#[test]
fn the_second_sporeling_uses_an_empty_slot_before_making_a_new_one() {
    let mut c = fight(&[EnemyKind::SporeCluster, LEECH]);
    c.enemies[1].hp = 0;
    c.enemies[0].hp = 3;
    set_hand(&mut c, &[CardId::Cut]);
    play(&mut c, 0, Some(0));
    assert_eq!(c.enemies.len(), 2, "no new slot needed");
    assert!(c.enemies.iter().all(|e| e.kind == EnemyKind::Sporeling));
}

#[test]
fn the_field_never_grows_past_the_limit() {
    let mut c = fight(&[EnemyKind::SporeCluster, EnemyKind::SporeCluster, LEECH]);
    set_hand(&mut c, &[CardId::Cut, CardId::Cut]);
    c.player.energy = 9;
    c.enemies[0].hp = 1;
    c.enemies[1].hp = 1;
    play(&mut c, 0, Some(0));
    assert_eq!(c.enemies.len(), 4);
    play(&mut c, 0, Some(1));
    assert_eq!(c.enemies.len(), MAX_ENEMIES);
    let sporelings = c
        .enemies
        .iter()
        .filter(|e| e.kind == EnemyKind::Sporeling)
        .count();
    assert_eq!(sporelings, 3, "the fourth had nowhere to go");
}

#[test]
fn spawned_enemies_are_stunned_and_skip_their_first_turn() {
    let mut c = fight(&[EnemyKind::SporeCluster, LEECH]);
    c.enemies[0].hp = 3;
    c.enemies[1].intent = crate::enemy::bog_wisp::FLICKER;
    set_hand(&mut c, &[CardId::Cut]);
    play(&mut c, 0, Some(0));
    for slot in [0, 2] {
        assert_eq!(c.enemies[slot].statuses.get(Status::Stunned), 1);
    }
    let events = c.apply(Action::EndTurn).unwrap();
    assert!(!acted(&events, 0) && !acted(&events, 2), "stunned");
    assert_eq!(c.player.hp, 80, "they did nothing");
    for slot in [0, 2] {
        assert_eq!(c.enemies[slot].statuses.get(Status::Stunned), 0, "served");
    }
    let events = c.apply(Action::EndTurn).unwrap();
    assert!(acted(&events, 0) && acted(&events, 2));
}

#[test]
fn poison_still_hurts_a_stunned_enemy() {
    let mut c = fight(&[LEECH, LEECH]);
    c.enemies[0].intent = crate::enemy::bog_wisp::FLICKER;
    c.enemies[1].intent = crate::enemy::bog_wisp::FLICKER;
    c.enemies[0].statuses.add(Status::Stunned, 1);
    c.enemies[0].statuses.add(Status::Poison, 3);
    let hp = c.enemies[0].hp;
    let events = c.apply(Action::EndTurn).unwrap();
    assert!(!acted(&events, 0), "still stunned");
    assert_eq!(c.enemies[0].hp, hp - 3, "poison ticked");
    assert_eq!(poison_of(&c, 0), 2, "and wore down");
    assert_eq!(c.enemies[0].statuses.get(Status::Stunned), 0, "stun served");
}

#[test]
fn poison_can_kill_a_stunned_enemy() {
    let mut c = fight(&[LEECH]);
    c.enemies[0].intent = crate::enemy::bog_wisp::FLICKER;
    c.enemies[0].statuses.add(Status::Stunned, 1);
    c.enemies[0].statuses.add(Status::Poison, 99);
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.phase, Phase::Won);
}

#[test]
fn killing_the_only_cluster_does_not_win_until_both_sporelings_die() {
    let mut c = fight(&[EnemyKind::SporeCluster]);
    c.enemies[0].hp = 1;
    c.player.energy = 9;
    set_hand(&mut c, &[CardId::Cut, CardId::Cut, CardId::Cut]);
    play(&mut c, 0, Some(0));
    assert_eq!(c.enemies.len(), 2);
    assert_eq!(c.phase, Phase::PlayerTurn, "the Sporelings are still there");
    c.enemies[0].hp = 1;
    c.enemies[1].hp = 1;
    play(&mut c, 0, Some(0));
    assert_eq!(c.phase, Phase::PlayerTurn, "one is left");
    let events = play(&mut c, 0, Some(1));
    assert_eq!(c.phase, Phase::Won);
    assert!(events.contains(&Event::Victory));
}

#[test]
fn a_multi_hit_attack_does_not_spill_onto_the_new_sporelings() {
    let mut c = fight(&[EnemyKind::SporeCluster, LEECH]);
    c.enemies[0].hp = 3;
    set_hand(&mut c, &[CardId::Flurry]);
    play(&mut c, 0, Some(0));
    assert_eq!(c.enemies[0].kind, EnemyKind::Sporeling);
    assert_eq!(c.enemies[0].hp, c.enemies[0].max_hp, "untouched");
}

#[test]
fn a_cluster_killed_by_poison_on_its_turn_spawns_a_sporeling_that_waits() {
    let mut c = fight(&[EnemyKind::SporeCluster, LEECH]);
    c.enemies[0].hp = 1;
    c.enemies[0].statuses.add(Status::Poison, 5);
    c.enemies[1].intent = crate::enemy::bog_wisp::FLICKER;
    let events = c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.enemies[0].kind, EnemyKind::Sporeling);
    assert!(!acted(&events, 0), "a newcomer sits out its first phase");
    assert_eq!(c.player.hp, 80);
    // It acts the turn after.
    let events = c.apply(Action::EndTurn).unwrap();
    assert!(acted(&events, 0));
}

#[test]
fn killing_a_twin_bell_enrages_the_other() {
    let mut c = fight(&[EnemyKind::TwinBell, EnemyKind::TwinBell]);
    c.enemies[0].hp = 1;
    c.enemies[1].hp = 99;
    set_hand(&mut c, &[CardId::Cut, CardId::Cut]);
    let events = play(&mut c, 0, Some(0));
    assert!(events.contains(&Event::Enraged { enemy: 1 }));
    assert_eq!(c.enemies[1].statuses.get(Status::Strength), 2);
    // Killing the last one just wins.
    c.enemies[1].hp = 1;
    let events = play(&mut c, 0, Some(1));
    assert!(!events.iter().any(|e| matches!(e, Event::Enraged { .. })));
    assert_eq!(c.phase, Phase::Won);
}

#[test]
fn a_lone_bell_is_not_linked_to_a_different_enemy() {
    let mut c = fight(&[EnemyKind::TwinBell, LEECH]);
    c.enemies[0].hp = 1;
    set_hand(&mut c, &[CardId::Cut]);
    let events = play(&mut c, 0, Some(0));
    assert!(!events.iter().any(|e| matches!(e, Event::Enraged { .. })));
    assert_eq!(c.enemies[1].statuses.get(Status::Strength), 0);
}

fn boss_fight() -> Combat {
    Combat::new(
        seed(),
        0,
        &haunter_starter_deck(),
        500,
        500,
        EncounterId::MotherMire.enemies(),
    )
}

#[test]
fn mother_mire_enters_new_phases_and_gets_stronger() {
    let mut c = boss_fight();
    assert_eq!(c.enemies[1].kind, EnemyKind::MotherMire);
    c.enemies[1].max_hp = 130;
    c.enemies[1].hp = 90;
    set_hand(&mut c, &[CardId::Cut, CardId::Cut, CardId::Cut]);
    let events = play(&mut c, 0, Some(1)); // 84: past two thirds
    assert!(events.contains(&Event::PhaseChanged { enemy: 1, phase: 2 }));
    assert_eq!(c.enemies[1].statuses.get(Status::Strength), 2);
    // A later hit that stays in the same phase does not repeat it.
    let events = play(&mut c, 0, Some(1));
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, Event::PhaseChanged { .. }))
    );
    c.enemies[1].hp = 42;
    let events = play(&mut c, 0, Some(1)); // 36: under a third
    assert!(events.contains(&Event::PhaseChanged { enemy: 1, phase: 3 }));
    assert_eq!(c.enemies[1].statuses.get(Status::Strength), 4);
}

#[test]
fn a_huge_blow_skips_straight_to_the_last_phase_once() {
    let mut c = boss_fight();
    c.enemies[1].max_hp = 130;
    c.enemies[1].hp = 100;
    c.enemies[1].hp -= 80; // as if one enormous hit landed
    set_hand(&mut c, &[CardId::Cut]);
    let events = play(&mut c, 0, Some(1));
    let phases: Vec<u8> = events
        .iter()
        .filter_map(|e| match e {
            Event::PhaseChanged { phase, .. } => Some(*phase),
            _ => None,
        })
        .collect();
    assert_eq!(phases, vec![3]);
    assert_eq!(c.enemies[1].statuses.get(Status::Strength), 2);
}

#[test]
fn mother_mire_raises_a_fallen_leech_and_it_waits_a_turn() {
    let mut c = boss_fight();
    c.enemies[0].hp = 1;
    set_hand(&mut c, &[CardId::Cut]);
    play(&mut c, 0, Some(0));
    assert!(!c.enemies[0].is_alive());
    c.enemies[1].hp = 999;
    c.enemies[1].intent = crate::enemy::mother_mire::SUMMON;
    c.enemies[2].intent = crate::enemy::bog_wisp::FLICKER;
    let events = c.apply(Action::EndTurn).unwrap();
    assert!(events.contains(&Event::EnemySpawned {
        enemy: 0,
        kind: EnemyKind::MireLeech
    }));
    assert!(c.enemies[0].is_alive());
    assert!(!acted(&events, 0));
}

#[test]
fn summoned_enemies_are_minions_and_flee_when_the_last_other_enemy_falls() {
    let mut c = boss_fight();
    assert!(
        c.enemies.iter().all(|e| !e.minion),
        "the opening ones aren't"
    );
    c.enemies[0].hp = 1;
    c.enemies[2].hp = 1;
    set_hand(&mut c, &[CardId::Cut, CardId::Cut]);
    play(&mut c, 0, Some(0));
    play(&mut c, 0, Some(2));
    c.enemies[1].intent = crate::enemy::mother_mire::SUMMON;
    c.apply(Action::EndTurn).unwrap();
    assert!(c.enemies[0].is_alive() && c.enemies[0].minion);
    assert!(!c.enemies[1].minion);
    assert_eq!(
        c.enemies[0].statuses.get(Status::Minion),
        1,
        "it wears the label"
    );
    assert_eq!(c.enemies[1].statuses.get(Status::Minion), 0);
    assert!(
        c.enemies
            .iter()
            .all(|e| e.minion == (e.statuses.get(Status::Minion) > 0))
    );
    assert!(!c.is_over(), "she is still up");

    let kills = c.kills;
    c.enemies[1].hp = 1;
    c.enemies[1].block = 0;
    set_hand(&mut c, &[CardId::Cut]);
    let events = play(&mut c, 0, Some(1));
    assert_eq!(c.phase, Phase::Won);
    assert!(events.contains(&Event::EnemyFled { enemy: 0 }));
    assert!(events.contains(&Event::Victory));
    assert!(!c.enemies[0].is_alive());
    assert_eq!(c.kills, kills + 1, "only she counts as a kill");
}

#[test]
fn mother_mire_dying_does_not_scare_off_her_opening_leeches() {
    let mut c = boss_fight();
    c.enemies[1].hp = 1;
    c.enemies[1].block = 0;
    set_hand(&mut c, &[CardId::Cut]);
    play(&mut c, 0, Some(1));
    assert!(!c.enemies[1].is_alive());
    assert!(
        !c.is_over(),
        "the opening Leeches are no minions; they fight on"
    );
    assert!(c.enemies[0].is_alive() && c.enemies[2].is_alive());
    assert_eq!(c.enemies[0].statuses.get(Status::Minion), 0);

    // Once they fall too, the fight is won.
    c.enemies[0].hp = 1;
    c.enemies[2].hp = 1;
    c.enemies[0].block = 0;
    c.enemies[2].block = 0;
    set_hand(&mut c, &[CardId::Cut, CardId::Cut]);
    play(&mut c, 0, Some(0));
    play(&mut c, 0, Some(2));
    assert_eq!(c.phase, Phase::Won);
}

#[test]
fn spore_splits_are_not_minions() {
    let mut c = fight(&[EnemyKind::SporeCluster]);
    c.enemies[0].hp = 1;
    set_hand(&mut c, &[CardId::Cut]);
    play(&mut c, 0, Some(0));
    assert!(!c.is_over(), "the Sporelings still fight");
    assert!(c.enemies.iter().filter(|e| e.is_alive()).all(|e| !e.minion));
}

#[test]
fn block_is_used_up_by_the_enemies_in_order() {
    let mut c = fight(&[
        EnemyKind::RotHound,
        EnemyKind::RotHound,
        EnemyKind::HollowPilgrim,
    ]);
    c.enemies[0].intent = crate::enemy::rot_hound::LUNGE; // 3 x 2 = 6
    c.enemies[1].intent = crate::enemy::rot_hound::LUNGE;
    c.enemies[2].intent = crate::enemy::hollow_pilgrim::CHANT; // no attack
    c.player.block = 0;
    assert_eq!(c.attacks_getting_through(), vec![true, true, false]);
    c.player.block = 6;
    c.touch();
    assert_eq!(c.attacks_getting_through(), vec![false, true, false]);
    c.player.block = 11;
    c.touch();
    assert_eq!(c.attacks_getting_through(), vec![false, true, false]);
    c.player.block = 12;
    c.touch();
    assert_eq!(c.attacks_getting_through(), vec![false, false, false]);
    // A stunned enemy doesn't attack, so it doesn't use any Block.
    c.player.block = 6;
    c.enemies[0].statuses.add(Status::Stunned, 1);
    c.touch();
    assert_eq!(c.attacks_getting_through(), vec![false, false, false]);
}

#[test]
fn a_summon_into_a_slot_she_has_not_reached_yet_also_waits() {
    let mut c = boss_fight();
    c.enemies[2].hp = 1;
    set_hand(&mut c, &[CardId::Cut]);
    play(&mut c, 0, Some(2));
    c.enemies[0].intent = crate::enemy::bog_wisp::FLICKER;
    c.enemies[1].intent = crate::enemy::mother_mire::SUMMON;
    let events = c.apply(Action::EndTurn).unwrap();
    assert!(c.enemies[2].is_alive());
    assert!(!acted(&events, 2), "slot 2 comes after hers but is new");
}

#[test]
fn mother_mire_cannot_summon_without_a_free_slot() {
    let mut c = boss_fight();
    c.enemies[1].intent = crate::enemy::mother_mire::SUMMON;
    let before = kinds_alive(&c);
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(kinds_alive(&c), before);
}

#[test]
fn mother_mire_lands_her_big_blow_on_the_fourth_turn() {
    let mut c = boss_fight();
    for turn in 1..=3 {
        assert_ne!(
            c.enemies[1].intent,
            crate::enemy::mother_mire::CRUSH,
            "turn {turn}"
        );
        c.apply(Action::EndTurn).unwrap();
    }
    assert_eq!(
        c.enemies[1].intent,
        crate::enemy::mother_mire::CRUSH,
        "telegraphed"
    );
    let intent = c.intent(1);
    let (dmg, hits) = intent.attack.unwrap();
    assert_eq!(hits, 1);
    assert!(dmg >= 20, "{dmg}");
    let hp = c.player.hp;
    let events = c.apply(Action::EndTurn).unwrap();
    assert!(events.contains(&Event::EnemyActed {
        enemy: 1,
        mv: crate::enemy::mother_mire::CRUSH
    }));
    assert!(hp - c.player.hp >= 24);
    // And it is not the next turn's move.
    assert_ne!(c.enemies[1].intent, crate::enemy::mother_mire::CRUSH);
}

#[test]
fn the_crush_drains_strength_and_you_can_end_up_below_zero() {
    let mut c = boss_fight();
    c.enemies[1].intent = crate::enemy::mother_mire::CRUSH;
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.player.statuses.get(Status::Strength), -1);
    set_hand(&mut c, &[CardId::Cut]);
    c.enemies[0].hp = 99;
    play(&mut c, 0, Some(0));
    assert_eq!(c.enemies[0].hp, 99 - 5);
}

#[test]
fn her_ordinary_moves_do_not_drain_strength() {
    for mv in [
        crate::enemy::mother_mire::LASH,
        crate::enemy::mother_mire::FRENZY,
        crate::enemy::mother_mire::SUMMON,
    ] {
        let mut c = boss_fight();
        c.enemies[1].intent = mv;
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.player.statuses.get(Status::Strength), 0, "{mv:?}");
    }
}

#[test]
fn enemies_cannot_drain_your_strength_below_the_floor() {
    let mut c = fight(&[EnemyKind::TombWight, LEECH]);
    for _ in 0..10 {
        c.enemies[0].intent = crate::enemy::tomb_wight::DRAIN;
        c.enemies[1].intent = crate::enemy::bog_wisp::FLICKER;
        c.apply(Action::EndTurn).unwrap();
        c.player.hp = c.player.max_hp;
    }
    assert_eq!(
        c.player.statuses.get(Status::Strength),
        MIN_STRENGTH_FROM_ENEMIES
    );
    // Strength you lost some other way is not made worse, nor is it restored.
    let now = c.player.statuses.get(Status::Strength);
    c.player.statuses.add(Status::Strength, -7 - now);
    c.enemies[0].intent = crate::enemy::tomb_wight::DRAIN;
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.player.statuses.get(Status::Strength), -7);
}

#[test]
fn the_marsh_crawlers_spit_leaves_you_vulnerable_but_never_poisons() {
    let mut c = fight(&[EnemyKind::MarshCrawler, LEECH]);
    c.enemies[0].intent = crate::enemy::marsh_crawler::SPIT;
    c.enemies[1].intent = crate::enemy::bog_wisp::FLICKER;
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.player.statuses.get(Status::Vulnerable), 1);
    assert_eq!(c.player.statuses.get(Status::Poison), 0);
    assert_eq!(c.player.hp, 80 - 2);
}

#[test]
fn the_ash_wretchs_cough_frails_you_but_never_poisons() {
    let mut c = fight(&[EnemyKind::AshWretch, LEECH]);
    c.enemies[0].intent = crate::enemy::ash_wretch::COUGH;
    c.enemies[1].intent = crate::enemy::bog_wisp::FLICKER;
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.player.statuses.get(Status::Frail), 2);
    assert_eq!(c.player.statuses.get(Status::Poison), 0);
    assert_eq!(c.player.hp, 80);
}

#[test]
fn the_candle_wraith_shields_and_frails_you() {
    let mut c = fight(&[EnemyKind::CandleWraith, LEECH]);
    c.enemies[0].intent = crate::enemy::candle_wraith::HEX;
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.player.statuses.get(Status::Frail), 1);
    assert_eq!(c.enemies[0].block, 4);
    let i = c.intent_for(0, crate::enemy::candle_wraith::RAKE);
    assert_eq!(i.attack, Some((3, 2)));
}

#[test]
fn the_soot_hags_hex_weakens_and_frails_but_never_poisons() {
    let mut c = fight(&[EnemyKind::SootHag, LEECH]);
    c.enemies[0].intent = crate::enemy::soot_hag::HEX;
    c.enemies[1].intent = crate::enemy::bog_wisp::FLICKER;
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.player.statuses.get(Status::Weak), 1);
    assert_eq!(c.player.statuses.get(Status::Frail), 1);
    assert_eq!(c.player.statuses.get(Status::Poison), 0);
    assert_eq!(c.player.hp, 80);
}

#[test]
fn the_tallow_brute_cleaves_twice_then_roars() {
    let mut rng = Seed::from_bits(1).stream(Stream::Encounters);
    let ctx = |turns| AiCtx {
        turns,
        ..AiCtx::default()
    };
    let moves: Vec<EnemyMove> = (1..=6)
        .map(|t| {
            EnemyKind::TallowBrute.next_move(crate::enemy::tallow_brute::CLEAVE, &ctx(t), &mut rng)
        })
        .collect();
    assert_eq!(
        moves,
        vec![
            crate::enemy::tallow_brute::CLEAVE,
            crate::enemy::tallow_brute::ROAR,
            crate::enemy::tallow_brute::CLEAVE,
            crate::enemy::tallow_brute::CLEAVE,
            crate::enemy::tallow_brute::ROAR,
            crate::enemy::tallow_brute::CLEAVE
        ]
    );
}

#[test]
fn the_hexed_stag_follows_its_telegraphed_cycle() {
    let mut rng = Seed::from_bits(1).stream(Stream::Encounters);
    assert_eq!(
        EnemyKind::HexedStag.first_move(&mut rng),
        crate::enemy::hexed_stag::BELLOW
    );
    let mut prev = crate::enemy::hexed_stag::BELLOW;
    let mut seen = vec![prev];
    for turns in 1..=6u32 {
        let ctx = AiCtx {
            turns,
            ..AiCtx::default()
        };
        prev = EnemyKind::HexedStag.next_move(prev, &ctx, &mut rng);
        seen.push(prev);
    }
    assert_eq!(
        seen,
        vec![
            crate::enemy::hexed_stag::BELLOW,
            crate::enemy::hexed_stag::GORE,
            crate::enemy::hexed_stag::CHARGE,
            crate::enemy::hexed_stag::BELLOW,
            crate::enemy::hexed_stag::GORE,
            crate::enemy::hexed_stag::CHARGE,
            crate::enemy::hexed_stag::BELLOW
        ]
    );
}

#[test]
fn intents_describe_the_new_moves() {
    let mut c = fight(&[EnemyKind::GutterRat]);
    c.enemies[0].intent = crate::enemy::gutter_rat::STEAL_MOVE;
    let i = c.intent(0);
    assert!(i.steal && i.attack.is_some());
    let mut c = fight(&[EnemyKind::CinderMoth]);
    c.enemies[0].intent = crate::enemy::cinder_moth::DUST;
    assert!(c.intent(0).debuff);
    let mut c = boss_fight();
    c.enemies[1].intent = crate::enemy::mother_mire::SUMMON;
    let i = c.intent(1);
    assert!(i.summon && i.block);
}

#[test]
fn every_group_survives_random_play_and_conserves_cards() {
    let mut deck: Vec<CardId> = haunter_starter_deck();
    deck.extend(CardId::REWARD_POOL);
    for enc in EncounterId::ALL {
        for n in 0..6u64 {
            let mut c = Combat::new(
                Seed::from_bits(n * 17 + 3),
                0,
                &deck,
                400,
                400,
                enc.enemies(),
            );
            let slots = c.enemies.len();
            let mut created =
                count_events(&c.take_events(), |e| matches!(e, Event::CardAdded { .. }));
            let mut rng = Xorshift(0xDEAD_BEEF_CAFE_F00D ^ (n + 1) ^ ((enc as u64) << 20));
            for _ in 0..300 {
                if c.is_over() {
                    break;
                }
                let action = match c.phase {
                    Phase::Discarding { .. } => Action::Discard {
                        hand_index: rng.below(c.hand.len() as u64) as usize,
                    },
                    Phase::PickingCard { .. } => Action::PickCard(0),
                    Phase::PickingIncense => pick_any_incense(&c),
                    _ => {
                        let playable: Vec<usize> =
                            (0..c.hand.len()).filter(|&i| c.can_play(i)).collect();
                        if playable.is_empty() || rng.below(6) == 0 {
                            Action::EndTurn
                        } else {
                            let living = c.living_enemies();
                            Action::PlayCard {
                                hand_index: playable[rng.below(playable.len() as u64) as usize],
                                target: Some(living[rng.below(living.len() as u64) as usize]),
                            }
                        }
                    }
                };
                let events = c
                    .apply(action)
                    .unwrap_or_else(|e| panic!("{enc:?} seed {n}: {action:?}: {e:?}"));
                created += count_events(&events, |e| matches!(e, Event::CardAdded { .. }));
                let held = c.enemies.iter().filter(|e| e.stolen.is_some()).count();
                let total = c.hand.len()
                    + c.draw.len()
                    + c.discard.len()
                    + c.exhaust.len()
                    + c.in_play.len()
                    + held;
                assert_eq!(total, deck.len() + created, "{enc:?} seed {n}: cards lost");
                assert!(
                    (slots..=MAX_ENEMIES).contains(&c.enemies.len()),
                    "{enc:?}: the field only grows by splitting, never past the limit"
                );
                if c.phase == Phase::Won {
                    assert!(c.enemies.iter().all(|e| !e.is_alive()));
                }
            }
        }
    }
}

#[test]
fn energized_adds_and_drained_takes_away_once() {
    let mut c = keeper_fight(&[], &[LEECH]);
    c.apply_status(Combatant::Player, Status::Energized, 2);
    end_harmlessly(&mut c);
    assert_eq!(c.player.energy, 2 + 2, "Energized");
    assert_eq!(c.player.statuses.get(Status::Energized), 0, "used up");
    c.apply_status(Combatant::Player, Status::Energized, -1);
    end_harmlessly(&mut c);
    assert_eq!(c.player.energy, 2 - 1, "Drained");
    assert_eq!(c.player.statuses.get(Status::Energized), 0, "used up");
}

#[test]
fn drained_never_takes_you_below_zero() {
    let mut c = keeper_fight(&[], &[LEECH]);
    c.apply_status(Combatant::Player, Status::Energized, -9);
    end_harmlessly(&mut c);
    assert_eq!(c.player.energy, 0);
}

#[test]
fn energized_reads_drained_below_zero() {
    assert_eq!(Status::Energized.name_at(2), "Energized");
    assert_eq!(Status::Energized.name_at(-1), "Drained");
    assert!(Status::Energized.is_debuff_at(-1) && !Status::Energized.is_debuff_at(1));
}

// ---- relics as statuses, and who ticks when ------------------------------------

#[test]
fn block_relics_show_up_as_statuses_before_they_pay() {
    let c = fight_relics(
        &[
            RelicId::RainCharm,
            RelicId::TinCandle,
            RelicId::MourningVeil,
        ],
        &[LEECH],
    );
    // The first turn: Rain Charm 3 and Tin Candle 8 are already in.
    assert_eq!(c.player.block, 3 + 8);
    assert_eq!(c.player.statuses.get(Status::Dawnward), 3);
    assert_eq!(c.player.statuses.get(Status::Bracing), 0, "spent");
    assert_eq!(c.player.statuses.get(Status::Murk), 2);
}

#[test]
fn bracing_waits_for_the_turn_start() {
    let c = fight_relics(&[RelicId::GraveWax], &[LEECH]);
    assert_eq!(c.player.block, 14);
    assert_eq!(c.player.statuses.get(Status::Bracing), 0);
}

#[test]
fn stillwater_pearl_is_a_status_with_its_number() {
    let mut c = fight_relics(&[RelicId::StillwaterPearl], &[LEECH]);
    assert_eq!(c.player.statuses.get(Status::Steadfast), 12);
    c.player.block = 20;
    end_harmlessly(&mut c);
    assert_eq!(c.player.block, 12);
}

#[test]
fn reapers_tally_is_a_status() {
    let mut c = fight_relics(&[RelicId::ReapersTally], &[LEECH, LEECH]);
    assert_eq!(c.player.statuses.get(Status::Tally), 1);
    c.enemies[0].hp = 1;
    set_hand(&mut c, &[CardId::Cut]);
    play(&mut c, 0, Some(0));
    assert_eq!(c.player.statuses.get(Status::Strength), 1);
}

#[test]
fn reapers_tally_ignores_minions() {
    let mut c = fight_relics(&[RelicId::ReapersTally], &[LEECH, LEECH, LEECH]);
    c.enemies[0].minion = true;
    c.enemies[0].statuses.add(Status::Minion, 1);
    c.enemies[0].hp = 1;
    c.enemies[1].hp = 1;
    set_hand(&mut c, &[CardId::Cut, CardId::Cut]);
    play(&mut c, 0, Some(0));
    assert_eq!(
        c.player.statuses.get(Status::Strength),
        0,
        "a minion is no kill"
    );
    play(&mut c, 0, Some(1));
    assert_eq!(c.player.statuses.get(Status::Strength), 1);
}

#[test]
fn cost_relics_are_statuses() {
    let mut c = fight_relics(&[RelicId::KeepersLantern, RelicId::SootLens], &[LEECH]);
    assert_eq!(c.player.statuses.get(Status::Soot), 1);
    assert_eq!(c.player.statuses.get(Status::FirstLight), 1);
    set_hand(
        &mut c,
        &[CardId::Shutter, CardId::Shutter, CardId::LanternSwing],
    );
    assert_eq!(c.cost_of(&c.hand[0]), 0);
    assert_eq!(c.cost_of(&c.hand[2]), 1, "3 - 1 first light - 1 soot");
    play(&mut c, 0, None);
    assert_eq!(c.player.statuses.get(Status::FirstLight), 0, "used up");
    assert_eq!(c.cost_of(&c.hand[0]), 1);
    assert_eq!(c.cost_of(&c.hand[1]), 2, "soot only");
    end_harmlessly(&mut c);
    assert_eq!(
        c.player.statuses.get(Status::FirstLight),
        1,
        "back next turn"
    );
}

#[test]
fn the_cost_after_a_play_loses_the_first_card_discount_and_keeps_the_rest() {
    let mut c = fight_relics(&[RelicId::KeepersLantern, RelicId::SootLens], &[LEECH]);
    set_hand(
        &mut c,
        &[CardId::Shutter, CardId::Shutter, CardId::LanternSwing],
    );
    // Now: 1 First Light off. After another card: it is spent, the soot stays.
    assert_eq!(c.cost_of(&c.hand[0]), 0);
    assert_eq!(c.cost_after_a_play(&c.hand[0]), 1);
    assert_eq!(c.cost_of(&c.hand[2]), 1);
    assert_eq!(c.cost_after_a_play(&c.hand[2]), 2);
    // Asking changes nothing.
    assert_eq!(c.player.statuses.get(Status::FirstLight), 1);
    assert_eq!(c.cards_played, 0);
    // Once it is spent the two are the same.
    play(&mut c, 0, None);
    assert_eq!(c.cost_after_a_play(&c.hand[0]), c.cost_of(&c.hand[0]));
}

#[test]
fn ash_crown_shows_its_price() {
    let c = keeper_with_relic(RelicId::AshCrown, &[CardId::Flare]);
    assert_eq!(c.player.statuses.get(Status::Ashen), 1);
    assert_eq!(c.cost_of(&c.hand[0]), 1);
}

#[test]
fn poison_ticks_on_every_enemy_before_any_of_them_acts() {
    let mut c = fight_relics(&[], &[LEECH, LEECH, LEECH]);
    for e in c.enemies.iter_mut().take(3) {
        e.statuses.add(Status::Poison, 2);
        e.hp = 50;
    }
    let events = c.apply(Action::EndTurn).unwrap();
    let ticks: Vec<usize> = events
        .iter()
        .enumerate()
        .filter_map(|(i, e)| match e {
            Event::Damage {
                target: Combatant::Enemy(_),
                ..
            } => Some(i),
            _ => None,
        })
        .collect();
    let first_act = events
        .iter()
        .position(|e| matches!(e, Event::EnemyActed { .. }))
        .unwrap();
    assert_eq!(ticks.len(), 3);
    assert!(ticks.iter().all(|&t| t < first_act), "all tick, then act");
    assert!(c.enemies.iter().all(|e| e.hp == 48));
}

#[test]
fn enemy_debuffs_wear_off_after_the_last_enemy_has_acted() {
    let mut c = fight_relics(&[], &[LEECH, LEECH]);
    for e in c.enemies.iter_mut().take(2) {
        e.statuses.add(Status::Vulnerable, 1);
    }
    let events = c.apply(Action::EndTurn).unwrap();
    let last_act = events
        .iter()
        .rposition(|e| matches!(e, Event::EnemyActed { .. }))
        .unwrap();
    let wore_off: Vec<usize> = events
        .iter()
        .enumerate()
        .filter_map(|(i, e)| match e {
            Event::StatusChanged {
                who: Combatant::Enemy(_),
                status: Status::Vulnerable,
                ..
            } => Some(i),
            _ => None,
        })
        .collect();
    assert_eq!(wore_off.len(), 2);
    assert!(wore_off.iter().all(|&i| i > last_act));
}

#[test]
fn the_damage_an_intent_shows_is_the_damage_you_take_with_vulnerable() {
    let mut c = fight_relics(&[], &[LEECH]);
    c.enemies[0].intent = crate::enemy::mire_leech::BITE;
    c.player.statuses.add(Status::Vulnerable, 1);
    c.player.block = 0;
    let (shown, hits) = c
        .intent_for(0, crate::enemy::mire_leech::BITE)
        .attack
        .unwrap();
    let hp = c.player.hp;
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(
        hp - c.player.hp,
        shown * hits as i32,
        "still vulnerable when it bites"
    );
    assert_eq!(
        c.player.statuses.get(Status::Vulnerable),
        0,
        "worn off after"
    );
}

#[test]
fn your_debuffs_wear_down_one_stack_per_enemy_turn() {
    let mut c = fight_relics(&[], &[LEECH]);
    c.enemies[0].intent = crate::enemy::mire_leech::BITE;
    c.player.statuses.add(Status::Weak, 2);
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.player.statuses.get(Status::Weak), 1);
    c.enemies[0].intent = crate::enemy::mire_leech::BITE;
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.player.statuses.get(Status::Weak), 0);
}

#[test]
fn murk_counts_towards_what_the_intents_say_gets_through() {
    let mut c = fight_relics(&[RelicId::MourningVeil], &[LEECH]);
    c.enemies[0].intent = crate::enemy::mire_leech::BITE;
    let (dmg, hits) = c
        .intent_for(0, crate::enemy::mire_leech::BITE)
        .attack
        .unwrap();
    let total = dmg * hits as i32;
    c.player.block = total - 2;
    assert_eq!(
        c.attacks_getting_through(),
        vec![false],
        "Murk adds the last 2"
    );
    c.player.block = total - 3;
    c.touch();
    assert_eq!(c.attacks_getting_through(), vec![true]);
}

#[test]
fn the_preview_is_kept_until_the_fight_changes() {
    let mut c = fight(&[LEECH]);
    let first = c.preview();
    assert!(
        std::sync::Arc::ptr_eq(&first, &c.preview()),
        "worked out once"
    );
    assert!(
        std::sync::Arc::ptr_eq(&first, &c.clone().preview()),
        "and kept by a copy"
    );
    let end = c.apply(Action::EndTurn);
    assert!(end.is_ok());
    assert!(
        !std::sync::Arc::ptr_eq(&first, &c.preview()),
        "an action looks again"
    );
    let again = c.preview();
    c.cut_cost(c.hand[0].uid, 1, CostUntil::EndOfTurn);
    assert!(
        !std::sync::Arc::ptr_eq(&again, &c.preview()),
        "a cost cut does too"
    );
    assert_eq!(c.preview().cost_later.len(), c.hand.len());
}

#[test]
fn intents_include_what_a_poison_tick_sets_off_before_the_enemy_acts() {
    use crate::enemy::phase_for;
    let mut c = fight_relics(&[], &[EnemyKind::CairnKing]);
    c.enemies[0].intent = crate::enemy::cairn_king::DECREE;
    c.enemies[0].statuses.add(Status::Poison, 5);
    let max = c.enemies[0].max_hp;
    // Just above the line where the next phase begins, so the tick crosses it.
    let hp = (1..max)
        .rev()
        .find(|&h| phase_for(h, max) == 1 && phase_for(h - 5, max) == 2)
        .expect("some hp where five Poison crosses a phase");
    c.enemies[0].hp = hp;
    let plain = c
        .intent_for(0, crate::enemy::cairn_king::DECREE)
        .attack
        .unwrap();
    let shown = c.intent(0).attack.unwrap();
    assert_eq!(
        shown.0,
        plain.0 + 2,
        "the +2 Strength of the new phase is in the intent"
    );
    // And it is what really happens.
    c.player.block = 0;
    let before = c.player.hp;
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(before - c.player.hp, shown.0 * shown.1 as i32);
}

/// A Sexton fight with a player who shrugs off everything.
fn sexton_fight() -> Combat {
    let mut c = fight(&[EnemyKind::Sexton]);
    c.player.hp = 9999;
    c.player.max_hp = 9999;
    c
}

/// End the turn with an empty hand, so no Gnaw lands on the player.
fn end_turn_bare(c: &mut Combat) {
    set_hand(c, &[]);
    c.apply(Action::EndTurn).unwrap();
}

#[test]
fn the_sexton_digs_before_every_interment() {
    let mut c = sexton_fight();
    let mut seen = vec![c.enemies[0].intent];
    (0..7).for_each(|_| {
        end_turn_bare(&mut c);
        seen.push(c.enemies[0].intent);
    });
    assert_eq!(
        seen,
        vec![
            crate::enemy::sexton::TITHE,
            crate::enemy::sexton::KNELL,
            crate::enemy::sexton::DIG,
            crate::enemy::sexton::INTERMENT,
            crate::enemy::sexton::TITHE,
            crate::enemy::sexton::KNELL,
            // The second cycle of sixteen turns skips its Dig.
            crate::enemy::sexton::TITHE,
            crate::enemy::sexton::INTERMENT
        ]
    );
}

#[test]
fn the_sexton_digs_in_three_of_every_four_cycles() {
    let mut c = sexton_fight();
    let mut seen = vec![c.enemies[0].intent];
    (0..31).for_each(|_| {
        end_turn_bare(&mut c);
        seen.push(c.enemies[0].intent);
    });
    let digs = |range: std::ops::Range<usize>| {
        seen[range]
            .iter()
            .filter(|&&m| m == crate::enemy::sexton::DIG)
            .count()
    };
    assert_eq!(digs(0..16), 3);
    assert_eq!(digs(16..32), 3);
    let interments = seen
        .iter()
        .filter(|&&m| m == crate::enemy::sexton::INTERMENT)
        .count();
    assert_eq!(interments, 8, "an Interment ends every cycle of four");
}

/// Intents seen on the third and fourth moves of a Sexton cycle in a phase.
fn sexton_dig_cycle(phase: u8, hp_fraction_num: i32) -> (EnemyMove, EnemyMove) {
    let mut c = sexton_fight();
    c.enemies[0].hp = c.enemies[0].max_hp * hp_fraction_num / 100;
    c.enemies[0].phase = phase;
    let mut seen = vec![];
    (0..3).for_each(|_| {
        end_turn_bare(&mut c);
        seen.push(c.enemies[0].intent);
    });
    (seen[1], seen[2])
}

#[test]
fn the_sexton_digs_before_every_interment_in_phase_two() {
    assert_eq!(
        sexton_dig_cycle(2, 50),
        (crate::enemy::sexton::DIG, crate::enemy::sexton::INTERMENT)
    );
}

#[test]
fn the_sexton_digs_before_every_interment_in_phase_three() {
    assert_eq!(
        sexton_dig_cycle(3, 20),
        (crate::enemy::sexton::DIG, crate::enemy::sexton::INTERMENT)
    );
}

#[test]
fn dig_blocks_and_gives_two_strength() {
    let mut c = sexton_fight();
    (0..3).for_each(|_| end_turn_bare(&mut c));
    assert_eq!(c.enemies[0].block, 14);
    assert_eq!(c.enemies[0].statuses.get(Status::Strength), 2);
}

#[test]
fn interment_has_no_frail_and_hits_for_24_plus_strength() {
    let mut c = sexton_fight();
    (0..3).for_each(|_| end_turn_bare(&mut c));
    c.player.block = 0;
    let before = c.player.hp;
    end_turn_bare(&mut c);
    assert_eq!(c.player.statuses.get(Status::Frail), 0);
    assert_eq!(before - c.player.hp, 24 + 2);
}

#[test]
fn the_sexton_tithe_scythe_and_knell_have_the_new_numbers() {
    assert_eq!(
        crate::enemy::sexton::TITHE.effects(),
        vec![
            Effect::Damage { amount: 7, hits: 1 },
            Effect::AddToDiscard {
                card: CardId::Gnaw,
                count: 1
            }
        ]
    );
    assert_eq!(
        crate::enemy::sexton::SCYTHE.effects(),
        vec![Effect::Damage { amount: 4, hits: 3 }]
    );
    assert_eq!(
        crate::enemy::sexton::KNELL.effects(),
        vec![
            Effect::Block(14),
            Effect::Apply {
                status: Status::Weak,
                amount: 1
            }
        ]
    );
    assert_eq!(
        crate::enemy::sexton::DIG.effects(),
        vec![
            Effect::Block(14),
            Effect::ApplySelf {
                status: Status::Strength,
                amount: 2
            }
        ]
    );
}

#[test]
fn three_cycles_give_four_strength_the_second_has_no_dig() {
    let mut c = sexton_fight();
    (0..12).for_each(|_| end_turn_bare(&mut c));
    assert_eq!(c.enemies[0].statuses.get(Status::Strength), 4);
}

#[test]
fn the_cairn_king_entombs_for_22() {
    let attack = crate::enemy::cairn_king::ENTOMB
        .effects()
        .into_iter()
        .find_map(|a| match a {
            Effect::Damage { amount, hits } => Some((amount, hits)),
            _ => None,
        });
    assert_eq!(attack, Some((22, 1)));
}

#[test]
fn only_one_crawler_heaves_on_the_entomb_turn() {
    use EnemyKind::*;
    let mut c = fight(&[CairnCrawler, CairnKing, CairnCrawler]);
    c.player.hp = 99999;
    c.player.max_hp = 99999;
    let intents = |c: &Combat| c.enemies.iter().map(|e| e.intent).collect::<Vec<_>>();
    assert_eq!(
        intents(&c),
        vec![
            crate::enemy::cairn_crawler::HARDEN,
            crate::enemy::cairn_king::GUARD,
            crate::enemy::cairn_crawler::HEAVE
        ]
    );
    (0..3).for_each(|_| {
        c.player.block = 99999;
        end_turn_bare(&mut c);
    });
    assert_eq!(
        intents(&c),
        vec![
            crate::enemy::cairn_crawler::HEAVE,
            crate::enemy::cairn_king::ENTOMB,
            crate::enemy::cairn_crawler::HARDEN
        ]
    );
}

#[test]
fn other_crawler_fights_still_open_with_harden() {
    use EnemyKind::*;
    [
        vec![CairnCrawler, ShroudWidow],
        vec![GraveDigger, CairnCrawler, GraveDigger],
    ]
    .iter()
    .for_each(|lineup| {
        let c = fight(lineup);
        let crawler = lineup.iter().position(|&k| k == CairnCrawler).unwrap();
        assert_eq!(
            c.enemies[crawler].intent,
            crate::enemy::cairn_crawler::HARDEN
        );
    });
}

#[test]
fn block_a_relic_gives_at_the_start_of_the_fight_is_there_on_turn_one() {
    // Dew Vial's Block (Mush is planted at the start of the fight) used to be wiped by the
    // clearing of old Block at the start of turn 1.
    let c = Combat::with_character(
        seed(),
        0,
        &[CardId::SeedBed; 10],
        64,
        64,
        &[EnemyKind::MarshCrawler, EnemyKind::CandleWraith],
        &[
            RelicId::TinTerrarium,
            RelicId::OrrinsTaper,
            RelicId::AnvilTooth,
            RelicId::DewVial,
        ],
        crate::character::Character::Witch,
    );
    assert_eq!(c.turn, 1);
    assert_eq!(c.player.block, 3);
    // The next turn does clear it, as always.
    let mut c = c;
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.turn, 2);
    assert_eq!(c.player.block, 0);
}

/// A Slag Titan about to Forge Armor, against a player who shrugs off everything.
fn titan_forging() -> Combat {
    use crate::enemy::slag_titan::FORGE;
    let mut c = fight(&[EnemyKind::SlagTitan]);
    c.player.hp = 9999;
    c.player.max_hp = 9999;
    c.enemies[0].intent = FORGE;
    c
}

fn titan_power(c: &Combat) -> i32 {
    c.enemies[0].statuses.get(Status::Power)
}

/// End the turn with no Block, and say how much HP it cost.
fn hp_lost_ending_turn(c: &mut Combat) -> i32 {
    c.player.block = 0;
    let before = c.player.hp;
    end_turn_bare(c);
    before - c.player.hp
}

#[test]
fn forge_armor_charges_power_for_the_next_attack() {
    use crate::enemy::slag_titan::FIST;
    let mut c = titan_forging();
    end_turn_bare(&mut c);
    assert_eq!(c.enemies[0].block, 22);
    assert_eq!(c.enemies[0].intent, FIST);
    assert_eq!(titan_power(&c), 3);
    assert_eq!(c.enemies[0].statuses.get(Status::Strength), 0);
    // The intent for the next move already has the +3, and it is what lands.
    assert_eq!(c.intent(0).attack, Some((21, 1)));
    assert_eq!(hp_lost_ending_turn(&mut c), 21);
    // Spent: the attack after it is plain.
    assert_eq!(titan_power(&c), 0);
    assert_eq!(c.intent_for(0, FIST).attack, Some((18, 1)));
    c.enemies[0].intent = FIST;
    assert_eq!(hp_lost_ending_turn(&mut c), 18);
}

#[test]
fn power_adds_to_every_hit_of_a_multi_hit_attack() {
    use crate::enemy::slag_titan::QUAKE;
    let mut c = titan_forging();
    end_turn_bare(&mut c);
    c.enemies[0].intent = QUAKE;
    assert_eq!(c.intent(0).attack, Some((12, 3)));
    assert_eq!(hp_lost_ending_turn(&mut c), 12 * 3);
    assert_eq!(titan_power(&c), 0);
}

#[test]
fn forge_armor_twice_does_not_stack_power() {
    use crate::enemy::slag_titan::{FIST, FORGE};
    let mut c = titan_forging();
    end_turn_bare(&mut c);
    c.enemies[0].intent = FORGE;
    end_turn_bare(&mut c);
    assert_eq!(titan_power(&c), 3);
    c.enemies[0].intent = FIST;
    assert_eq!(hp_lost_ending_turn(&mut c), 21);
}

#[test]
fn a_move_without_damage_does_not_spend_power() {
    use crate::enemy::slag_titan::FORGE;
    let mut c = titan_forging();
    end_turn_bare(&mut c);
    c.enemies[0].intent = FORGE;
    end_turn_bare(&mut c);
    assert_eq!(titan_power(&c), 3, "Forge Armor itself spends nothing");
}

#[test]
fn power_leaves_phase_strength_alone() {
    use crate::enemy::slag_titan::FIST;
    let mut c = titan_forging();
    c.apply_status(Combatant::Enemy(0), Status::Strength, 2);
    end_turn_bare(&mut c);
    assert_eq!(c.intent(0).attack, Some((23, 1)));
    c.enemies[0].intent = FIST;
    assert_eq!(hp_lost_ending_turn(&mut c), 23);
    assert_eq!(c.enemies[0].statuses.get(Status::Strength), 2);
    assert_eq!(titan_power(&c), 0);
}

// ---- Temper and Borrowed Hand ----------------------------------------

fn fight_as(character: crate::character::Character, hand: &[CardId]) -> Combat {
    let mut c = Combat::with_character(
        seed(),
        0,
        &haunter_starter_deck(),
        80,
        80,
        &[LEECH],
        &[],
        character,
    );
    set_hand(&mut c, hand);
    c.player.energy = 3;
    c
}

#[test]
fn temper_upgrades_every_card_in_hand_for_the_fight() {
    let mut c = keeper_with(&[
        CardId::Temper,
        CardId::BloodPrice,
        CardId::Cut,
        CardId::Burn,
        CardId::Doubt,
    ]);
    c.hand[2].upgraded = true;
    play(&mut c, 0, None);
    assert_eq!(c.hand.len(), 4);
    assert!(c.hand[0].upgraded, "Blood Price is upgraded");
    assert!(c.hand[1].upgraded, "Cut stays upgraded");
    assert!(!c.hand[2].upgraded, "a status card is untouched");
    assert!(!c.hand[3].upgraded, "a Curse is untouched");
    assert_eq!(c.exhaust.len(), 1);
    assert_eq!(c.exhaust[0].id, CardId::Temper);
}

#[test]
fn temper_upgrade_ends_with_the_fight() {
    let deck = [CardId::Temper, CardId::BloodPrice];
    let mut c = Combat::new(seed(), 0, &deck, 80, 80, &[LEECH]);
    set_hand(&mut c, &[CardId::Temper, CardId::BloodPrice]);
    c.player.energy = 3;
    play(&mut c, 0, None);
    assert!(c.hand[0].upgraded);
    assert!(deck.iter().all(|&id| !CardRef::new(id).upgraded));
    let again = Combat::new(seed(), 0, &deck, 80, 80, &[LEECH]);
    assert!(
        again
            .hand
            .iter()
            .chain(&again.draw)
            .all(|card| !card.upgraded)
    );
}

#[test]
fn borrowed_hand_offers_three_distinct_cards_from_other_characters() {
    use crate::character::Character;
    for seed_bit in 0..20 {
        let mut c = fight_as(Character::Haunter, &[CardId::BorrowedHand]);
        c.rng_shuffle = crate::seed::Seed::from_bits(seed_bit).stream(Stream::Combat);
        play(&mut c, 0, None);
        let Phase::Choosing { choices } = c.phase else {
            panic!("no offer");
        };
        assert!(choices[0] != choices[1] && choices[1] != choices[2] && choices[0] != choices[2]);
        for id in choices {
            assert_ne!(id.character(), Some(Character::Haunter), "{id:?}");
            assert!(id.character().is_some() && !id.is_gray(), "{id:?}");
            assert!(!id.def().requires_mush(), "{id:?}");
        }
    }
}

#[test]
fn borrowed_hand_witch_can_be_offered_haunter_and_keeper_cards() {
    use crate::character::Character;
    let mut seen = std::collections::HashSet::new();
    for seed_bit in 0..60 {
        let mut c = fight_as(Character::Witch, &[CardId::BorrowedHand]);
        c.rng_shuffle = crate::seed::Seed::from_bits(seed_bit).stream(Stream::Combat);
        play(&mut c, 0, None);
        let Phase::Choosing { choices } = c.phase else {
            panic!("no offer");
        };
        for id in choices {
            assert_ne!(id.character(), Some(Character::Witch), "{id:?}");
            seen.insert(id.character());
        }
    }
    assert!(seen.contains(&Some(Character::Haunter)));
    assert!(seen.contains(&Some(Character::Keeper)));
}

#[test]
fn borrowed_hand_chosen_card_costs_0_this_turn_and_next_turn_costs_normal() {
    use crate::character::Character;
    let mut c = fight_as(Character::Haunter, &[CardId::BorrowedHand]);
    play(&mut c, 0, None);
    let Phase::Choosing { choices } = c.phase else {
        panic!("no offer");
    };
    c.apply(Action::ChooseCard { index: 0 }).unwrap();
    assert_eq!(c.phase, Phase::PlayerTurn);
    let card = c.hand[0];
    assert_eq!(card.id, choices[0]);
    assert_eq!(c.cost_of(&card), 0);
    end_harmlessly(&mut c);
    let card = c
        .hand
        .iter()
        .chain(&c.draw)
        .chain(&c.discard)
        .find(|x| x.uid == card.uid)
        .copied()
        .unwrap();
    assert_eq!(c.cost_of(&card), card.def().cost);
}

#[test]
fn a_card_incense_offer_does_not_make_the_card_free() {
    let mut c = fight_as(crate::character::Character::Haunter, &[]);
    c.offer_cards(CardKind::Attack);
    c.apply(Action::ChooseCard { index: 0 }).unwrap();
    let card = c.hand[0];
    assert_eq!(c.cost_of(&card), card.def().cost);
}

#[test]
fn borrowed_hand_is_exhausted_and_the_borrowed_card_is_gone_after_the_fight() {
    use crate::character::Character;
    let mut c = fight_as(Character::Haunter, &[CardId::BorrowedHand]);
    play(&mut c, 0, None);
    assert_eq!(c.exhaust.len(), 1);
    assert_eq!(c.exhaust[0].id, CardId::BorrowedHand);
    let deck = haunter_starter_deck();
    c.apply(Action::ChooseCard { index: 0 }).unwrap();
    let borrowed = c.hand[0].id;
    assert!(!deck.contains(&borrowed), "the deck never held it");
    assert!(c.hand[0].uid >= deck.len() as u32);
}

// ---- Etching Needle ----------------------------------------------------

#[test]
fn etching_needle_cuts_a_chosen_card_by_one_for_the_fight() {
    let mut c = keeper_with(&[CardId::EtchingNeedle, CardId::ProbeHeavy]);
    let uid = c.hand[1].uid;
    play(&mut c, 0, None);
    assert_eq!(
        c.phase,
        Phase::PickingCard {
            purpose: PickPurpose::CostCut { amount: 1 }
        }
    );
    c.apply(Action::PickCard(0)).unwrap();
    assert_eq!(c.phase, Phase::PlayerTurn);
    assert_eq!(c.cost_of(&card_in(&c, uid)), 2);
    end_harmlessly(&mut c);
    end_harmlessly(&mut c);
    assert_eq!(c.cost_of(&card_in(&c, uid)), 2, "it lasts the whole fight");
}

#[test]
fn etching_needle_cuts_stack_and_never_go_below_zero() {
    let mut c = keeper_with(&[
        CardId::EtchingNeedle,
        CardId::EtchingNeedle,
        CardId::EtchingNeedle,
        CardId::EtchingNeedle,
        CardId::ProbeHeavy,
    ]);
    c.player.energy = 10;
    let uid = c.hand[4].uid;
    for n in 1..=4 {
        play(&mut c, 0, None);
        let last = c.hand.len() - 1;
        c.apply(Action::PickCard(last)).unwrap();
        assert_eq!(c.cost_of(&card_in(&c, uid)), (3 - n).max(0), "after {n}");
    }
}

#[test]
fn etching_needle_upgraded_cuts_by_two() {
    let mut c = keeper_with(&[CardId::EtchingNeedle, CardId::ProbeHeavy]);
    c.hand[0].upgraded = true;
    let uid = c.hand[1].uid;
    play(&mut c, 0, None);
    assert_eq!(
        c.phase,
        Phase::PickingCard {
            purpose: PickPurpose::CostCut { amount: 2 }
        }
    );
    c.apply(Action::PickCard(0)).unwrap();
    assert_eq!(c.cost_of(&card_in(&c, uid)), 1);
}

#[test]
fn etching_needle_with_an_empty_hand_does_nothing_and_does_not_get_stuck() {
    let mut c = keeper_with(&[CardId::EtchingNeedle]);
    play(&mut c, 0, None);
    assert_eq!(c.phase, Phase::PlayerTurn);
    end_harmlessly(&mut c);
}

#[test]
fn other_actions_are_refused_while_picking_a_card() {
    let mut c = keeper_with(&[CardId::EtchingNeedle, CardId::Cut, CardId::Cut]);
    play(&mut c, 0, None);
    let picking = c.phase;
    assert!(matches!(picking, Phase::PickingCard { .. }));
    let before = (c.hand.clone(), c.player.energy, c.enemies[0].hp);
    for action in [
        Action::PlayCard {
            hand_index: 0,
            target: Some(0),
        },
        Action::Discard { hand_index: 0 },
        Action::EndTurn,
        Action::ChooseCard { index: 0 },
        Action::UseIncense {
            slot: 0,
            target: None,
        },
        Action::DiscardIncense { slot: 0 },
    ] {
        assert!(c.apply(action).is_err(), "{action:?}");
        assert_eq!(c.phase, picking, "{action:?}");
    }
    assert_eq!(c.apply(Action::PickCard(9)), Err(ActionError::BadHandIndex));
    assert_eq!(c.phase, picking);
    assert_eq!((c.hand.clone(), c.player.energy, c.enemies[0].hp), before);
    // And a pick is refused when nothing is being picked.
    c.apply(Action::PickCard(0)).unwrap();
    assert_eq!(c.apply(Action::PickCard(0)), Err(ActionError::WrongPhase));
}

#[test]
fn hired_knife_deals_18_and_pays_25_gold_on_a_kill() {
    let mut c = keeper_with(&[CardId::HiredKnife]);
    c.enemies[0].hp = 18;
    play(&mut c, 0, Some(0));
    assert_eq!(c.enemies[0].hp, 0);
    assert_eq!(c.gold_gained, 25);
}

#[test]
fn hired_knife_pays_nothing_when_the_target_survives() {
    let mut c = keeper_with(&[CardId::HiredKnife]);
    c.enemies[0].hp = 19;
    play(&mut c, 0, Some(0));
    assert_eq!(c.enemies[0].hp, 1);
    assert_eq!(c.gold_gained, 0);
    let mut c = keeper_with(&[CardId::HiredKnife]);
    c.enemies[0].hp = 5;
    c.enemies[0].block = 30;
    play(&mut c, 0, Some(0));
    assert!(c.enemies[0].is_alive());
    assert_eq!(c.gold_gained, 0, "a hit Block soaked entirely pays nothing");
}

#[test]
fn hired_knife_pays_nothing_when_another_card_made_the_kill() {
    let mut c = keeper_fight(&[], &[LEECH, LEECH]);
    set_hand(&mut c, &[CardId::BloodPrice, CardId::HiredKnife]);
    c.player.energy = 3;
    c.enemies[0].hp = 1;
    c.enemies[1].hp = 100;
    play(&mut c, 0, Some(0));
    assert!(!c.enemies[0].is_alive(), "Blood Price made a kill");
    play(&mut c, 0, Some(1));
    assert_eq!(c.enemies[1].hp, 82);
    assert_eq!(
        c.gold_gained, 0,
        "the earlier kill must not pay for this card"
    );
}

#[test]
fn hired_knife_pays_nothing_when_poison_made_the_kill() {
    let mut c = keeper_fight(&[], &[LEECH, LEECH]);
    set_hand(&mut c, &[CardId::HiredKnife]);
    c.enemies[0].hp = 1;
    c.enemies[1].hp = 100;
    c.apply_status(Combatant::Enemy(0), Status::Poison, 5);
    end_harmlessly(&mut c);
    assert!(!c.enemies[0].is_alive());
    assert_eq!(c.gold_gained, 0);
}

#[test]
fn hired_knife_pays_nothing_when_ward_cuts_the_hit_and_the_target_lives() {
    let mut c = keeper_with(&[CardId::HiredKnife]);
    c.enemies[0].hp = 5;
    c.enemies[0].statuses.add(Status::Ward, 1);
    play(&mut c, 0, Some(0));
    assert_eq!(c.enemies[0].hp, 4, "Ward cut the hit to 1");
    assert_eq!(c.gold_gained, 0);
}

#[test]
fn hired_knife_still_pays_when_the_killed_target_had_thorns() {
    let mut c = keeper_with(&[CardId::HiredKnife]);
    c.enemies[0].hp = 18;
    c.enemies[0].statuses.add(Status::Thorns, 3);
    let hp = c.player.hp;
    play(&mut c, 0, Some(0));
    assert!(!c.enemies[0].is_alive());
    assert!(c.player.hp > 0 && c.player.hp <= hp);
    assert_eq!(c.gold_gained, 25);
}

#[test]
fn hired_knife_upgraded_deals_24_and_pays_35() {
    let mut c = keeper_with(&[CardId::HiredKnife]);
    c.hand[0].upgraded = true;
    c.enemies[0].hp = 24;
    play(&mut c, 0, Some(0));
    assert_eq!(c.enemies[0].hp, 0);
    assert_eq!(c.gold_gained, 35);
}

// ---- Last Stand, Echo Chamber, Still Water ---------------------------

fn enemy_hits_you(c: &mut Combat, amount: i32) {
    c.enemy_attack_hit(0, amount);
}

#[test]
fn last_stand_leaves_you_at_1_hp_when_a_hit_would_kill_you() {
    let mut c = keeper_with(&[]);
    c.player.statuses.add(Status::LastStand, 1);
    c.player.hp = 10;
    c.player.block = 0;
    enemy_hits_you(&mut c, 50);
    assert_eq!(c.player.hp, 1);
    assert_eq!(c.player.statuses.get(Status::LastStand), 0, "spent");
    assert_ne!(c.phase, Phase::Lost);
}

#[test]
fn last_stand_works_once_per_fight() {
    let mut c = keeper_with(&[]);
    c.player.statuses.add(Status::LastStand, 1);
    c.player.hp = 10;
    enemy_hits_you(&mut c, 50);
    assert_eq!(c.player.hp, 1);
    enemy_hits_you(&mut c, 50);
    assert_eq!(c.player.hp, 0, "the next lethal hit kills");
}

#[test]
fn last_stand_also_saves_from_a_hit_that_takes_exactly_your_hp() {
    let mut c = keeper_with(&[]);
    c.player.statuses.add(Status::LastStand, 1);
    c.player.hp = 10;
    enemy_hits_you(&mut c, 10);
    assert_eq!(c.player.hp, 1);
}

#[test]
fn last_stand_does_not_stop_self_inflicted_hp_loss() {
    let mut c = keeper_with(&[CardId::BloodPrice]);
    c.player.statuses.add(Status::LastStand, 1);
    c.player.hp = 4;
    c.enemies[0].hp = 100;
    play(&mut c, 0, Some(0));
    assert_eq!(c.player.hp, 0);
    assert_eq!(c.player.statuses.get(Status::LastStand), 1, "not spent");
}

#[test]
fn last_stand_is_not_used_when_the_hit_does_not_kill() {
    let mut c = keeper_with(&[]);
    c.player.statuses.add(Status::LastStand, 1);
    c.player.hp = 10;
    enemy_hits_you(&mut c, 9);
    assert_eq!(c.player.hp, 1);
    assert_eq!(c.player.statuses.get(Status::LastStand), 1, "kept");
    c.player.hp = 10;
    enemy_hits_you(&mut c, 4);
    assert_eq!(c.player.hp, 6);
    assert_eq!(c.player.statuses.get(Status::LastStand), 1, "kept");
}

#[test]
fn last_stand_with_pewter_rod_still_leaves_you_alive_only_through_one_of_them() {
    // The Rod shaves 6 to 5, which leaves 1 HP: the Rod saved you, Last Stand is kept.
    let mut c = keeper_fight(&[RelicId::PewterRod], &[LEECH]);
    c.player.statuses.add(Status::LastStand, 1);
    c.player.hp = 6;
    c.player.block = 0;
    enemy_hits_you(&mut c, 6);
    assert_eq!(c.player.hp, 1);
    assert_eq!(c.player.statuses.get(Status::LastStand), 1);
    // Shaved 7 to 6 is still lethal at 5 HP: Last Stand saves you, once.
    let mut c = keeper_fight(&[RelicId::PewterRod], &[LEECH]);
    c.player.statuses.add(Status::LastStand, 1);
    c.player.hp = 5;
    c.player.block = 0;
    enemy_hits_you(&mut c, 7);
    assert_eq!(c.player.hp, 1);
    assert_eq!(c.player.statuses.get(Status::LastStand), 0);
    enemy_hits_you(&mut c, 7);
    assert_eq!(c.player.hp, 0, "the Rod does not save a second time");
}

#[test]
fn playing_last_stand_puts_it_in_play_and_the_upgrade_costs_1() {
    let mut c = keeper_with(&[CardId::LastStand]);
    c.player.energy = 3;
    play(&mut c, 0, None);
    assert_eq!(c.player.statuses.get(Status::LastStand), 1);
    assert_eq!(c.player.energy, 1);
    assert_eq!(c.in_play.len(), 1);
    assert_eq!(CardId::LastStand.upgraded_def().cost, 1);
}

fn with_echo(hand: &[CardId], energy: i32) -> Combat {
    let mut c = keeper_with(hand);
    c.player.statuses.add(Status::EchoChamber, 1);
    c.player.energy = energy;
    c.enemies[0].hp = 100;
    c
}

#[test]
fn echo_chamber_plays_the_first_card_each_turn_twice() {
    let mut c = with_echo(&[CardId::Cut, CardId::Cut], 3);
    play(&mut c, 0, Some(0));
    assert_eq!(c.enemies[0].hp, 88, "two hits of 6");
    assert_eq!(c.player.energy, 2, "paid once");
    // The next turn it is doubled again.
    end_harmlessly(&mut c);
    set_hand(&mut c, &[CardId::Cut]);
    c.enemies[0].hp = 100;
    c.enemies[0].block = 0;
    play(&mut c, 0, Some(0));
    assert_eq!(c.enemies[0].hp, 88);
}

#[test]
fn echo_chamber_does_not_double_the_second_card() {
    let mut c = with_echo(&[CardId::Cut, CardId::Cut], 3);
    play(&mut c, 0, Some(0));
    play(&mut c, 0, Some(0));
    assert_eq!(c.enemies[0].hp, 82, "12 then a single 6");
    assert_eq!(c.player.energy, 1);
}

#[test]
fn echo_chamber_does_not_echo_itself_when_played_first() {
    let mut c = keeper_with(&[CardId::EchoChamber, CardId::Cut]);
    c.player.energy = 4;
    c.enemies[0].hp = 100;
    play(&mut c, 0, None);
    assert_eq!(c.player.statuses.get(Status::EchoChamber), 1);
    play(&mut c, 0, Some(0));
    assert_eq!(c.enemies[0].hp, 94, "Cut is the second card");
}

#[test]
fn echo_chamber_second_play_is_free_and_exhausts_once() {
    let mut c = with_echo(&[CardId::ProbeXExhaust], 3);
    play(&mut c, 0, None);
    assert_eq!(c.player.block, 6, "3 Block, twice");
    assert_eq!(c.player.energy, 0, "paid once");
    assert_eq!(c.exhaust.len(), 1);
    assert!(c.discard.is_empty() && c.hand.is_empty());
}

#[test]
fn echo_chamber_doubles_an_x_cost_card_with_the_same_x() {
    let mut c = with_echo(&[CardId::ProbeX], 2);
    play(&mut c, 0, Some(0));
    assert_eq!(c.enemies[0].hp, 100 - 12, "X=2: two hits of 3, twice");
    assert_eq!(c.player.energy, 0);
}

#[test]
fn echo_chamber_does_not_double_a_card_that_opens_a_pick_screen() {
    let mut c = with_echo(&[CardId::EtchingNeedle, CardId::Cut], 3);
    play(&mut c, 0, None);
    assert!(matches!(c.phase, Phase::PickingCard { .. }));
    c.apply(Action::PickCard(0)).unwrap();
    assert_eq!(c.phase, Phase::PlayerTurn, "one pick only");
    assert_eq!(c.player.energy, 2);

    let mut c = fight_as(
        crate::character::Character::Haunter,
        &[CardId::BorrowedHand],
    );
    c.player.statuses.add(Status::EchoChamber, 1);
    play(&mut c, 0, None);
    assert!(matches!(c.phase, Phase::Choosing { .. }));
    c.apply(Action::ChooseCard { index: 0 }).unwrap();
    assert_eq!(c.phase, Phase::PlayerTurn, "one offer only");
    assert_eq!(c.hand.len(), 1, "one borrowed card");
    assert_eq!(c.exhaust.len(), 1);
}

#[test]
fn echo_chamber_does_not_double_a_discard_card() {
    let hand = [CardId::ShuffleStep, CardId::Cut, CardId::Cut, CardId::Cut];
    let mut c = with_echo(&hand, 3);
    let before = c.draw.len();
    play(&mut c, 0, None);
    assert_eq!(c.draw.len(), before - 2, "drew 2 once");
    assert!(matches!(c.phase, Phase::Discarding { count: 1 }));
}

fn with_still_water(hand: &[CardId], stacks: i32) -> Combat {
    let mut c = keeper_with(hand);
    c.player.statuses.add(Status::StillWater, stacks);
    c
}

#[test]
fn still_water_keeps_the_hand_at_end_of_turn() {
    let mut c = with_still_water(&[CardId::Cut, CardId::Cut], 2);
    let kept: Vec<u32> = c.hand.iter().map(|x| x.uid).collect();
    end_harmlessly(&mut c);
    assert!(kept.iter().all(|u| c.hand.iter().any(|x| x.uid == *u)));
    assert!(c.discard.is_empty(), "nothing was discarded");
}

#[test]
fn still_water_still_exhausts_ethereal_cards() {
    let mut c = with_still_water(&[CardId::FleetingCut, CardId::Cut], 2);
    let (fleeting, cut) = (c.hand[0].uid, c.hand[1].uid);
    end_harmlessly(&mut c);
    assert!(c.exhaust.iter().any(|x| x.uid == fleeting));
    assert!(!c.hand.iter().any(|x| x.uid == fleeting));
    assert!(c.hand.iter().any(|x| x.uid == cut));
}

#[test]
fn still_water_draws_two_fewer_and_never_below_zero() {
    let mut c = with_still_water(&[CardId::Cut], 2);
    end_harmlessly(&mut c);
    assert_eq!(c.hand.len(), 1 + HAND_SIZE as usize - 2);
    let mut c = with_still_water(&[CardId::Cut], 99);
    end_harmlessly(&mut c);
    assert_eq!(c.hand.len(), 1, "drew nothing, and did not wrap around");
}

#[test]
fn still_water_respects_the_ten_card_hand_cap() {
    let mut c = with_still_water(&[CardId::Cut; 9], 2);
    end_harmlessly(&mut c);
    assert_eq!(c.hand.len(), MAX_HAND);
}

#[test]
fn still_water_upgraded_draws_one_fewer() {
    let mut c = keeper_with(&[CardId::StillWater]);
    c.hand[0].upgraded = true;
    c.player.energy = 3;
    play(&mut c, 0, None);
    assert_eq!(c.player.statuses.get(Status::StillWater), 1);
    end_harmlessly(&mut c);
    assert_eq!(c.hand.len(), HAND_SIZE as usize - 1);
    let mut c = keeper_with(&[CardId::StillWater]);
    c.player.energy = 3;
    play(&mut c, 0, None);
    assert_eq!(c.player.statuses.get(Status::StillWater), 2);
}

// ---- Stolen Hour ----------------------------------------------------------

/// A Keeper fight against one sturdy Leech that is about to Bite, holding these cards.
fn stolen_hour_fight(hand: &[CardId], energy: i32) -> Combat {
    let mut c = keeper_with(hand);
    c.enemies[0].hp = 100;
    c.enemies[0].intent = crate::enemy::mire_leech::BITE;
    c.player.energy = energy;
    c
}

#[test]
fn stolen_hour_skips_the_enemy_phase_once() {
    let mut c = stolen_hour_fight(&[CardId::StolenHour], 3);
    c.enemies[0].statuses.add(Status::Poison, 3);
    c.enemies[0].block = 4;
    play(&mut c, 0, None);
    let ev = c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.player.hp, 80, "the enemy did not attack");
    assert_eq!(c.enemies[0].hp, 100, "Poison did not tick");
    assert_eq!(c.enemies[0].statuses.get(Status::Poison), 3);
    assert_eq!(c.enemies[0].block, 4, "its Block did not go");
    assert!(!ev.iter().any(|e| matches!(e, Event::EnemyActed { .. })));
    assert_eq!((c.turn, c.phase), (2, Phase::PlayerTurn));
    // The next end of turn is a real one.
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.player.hp, 75, "the Bite lands now");
    assert_eq!(c.enemies[0].hp, 97, "Poison ticks now");
    assert_eq!(c.turn, 3);
}

#[test]
fn stolen_hour_gives_a_fresh_hand_energy_and_resets_block() {
    let mut c = stolen_hour_fight(&[CardId::StolenHour, CardId::Cut, CardId::Cut], 3);
    c.player.block = 7;
    play(&mut c, 0, None);
    assert_eq!(c.player.energy, 0);
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.hand.len(), HAND_SIZE as usize);
    assert_eq!(c.player.energy, 2);
    assert_eq!(c.player.block, 0);
    assert_eq!(c.cards_played, 0, "per-turn counts start over");
    assert!(c.exhaust.iter().any(|x| x.id == CardId::StolenHour));
    assert!(!c.extra_turn, "the extra turn was used up");
}

#[test]
fn stolen_hour_runs_start_of_turn_relics_and_powers_again() {
    let mut c = keeper_fight(&[RelicId::Fogbank], &[LEECH]);
    set_hand(&mut c, &[CardId::StolenHour]);
    c.enemies[0].hp = 100;
    c.enemies[0].intent = crate::enemy::mire_leech::BITE;
    c.player.energy = 3;
    c.player.statuses.add(Status::Dawnward, 3);
    let poison = c.enemies[0].statuses.get(Status::Poison);
    play(&mut c, 0, None);
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.enemies[0].statuses.get(Status::Poison), poison + 1);
    assert_eq!(c.player.block, 3, "old Block gone, Dawnward gives it again");
}

#[test]
fn stolen_hour_does_not_stack_into_two_skips_when_played_twice_before_ending_the_turn() {
    let mut c = stolen_hour_fight(&[CardId::StolenHour, CardId::StolenHour], 6);
    play(&mut c, 0, None);
    play(&mut c, 0, None);
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.player.hp, 80);
    assert_eq!(c.turn, 2);
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.player.hp, 75, "only one enemy phase was skipped");
    assert_eq!(c.turn, 3);
}

#[test]
fn stolen_hour_does_not_end_the_fight_early_if_enemies_are_still_alive() {
    let mut c = stolen_hour_fight(&[CardId::StolenHour], 3);
    play(&mut c, 0, None);
    let ev = c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.phase, Phase::PlayerTurn);
    assert!(!ev.contains(&Event::Victory));
    assert!(c.enemies[0].is_alive());
}

#[test]
fn stolen_hour_with_a_won_fight_pays_rewards_once() {
    let mut c = stolen_hour_fight(&[CardId::StolenHour, CardId::Cut], 4);
    c.enemies[0].hp = 1;
    let mut ev = play(&mut c, 0, None);
    ev.extend(play(&mut c, 0, Some(0)));
    assert_eq!(c.phase, Phase::Won);
    assert_eq!(ev.iter().filter(|e| **e == Event::Victory).count(), 1);
    let turn = c.turn;
    assert!(matches!(
        c.apply(Action::EndTurn),
        Err(ActionError::WrongPhase)
    ));
    assert_eq!(
        (c.phase, c.turn),
        (Phase::Won, turn),
        "no extra turn begins"
    );
}

#[test]
fn stolen_hour_enemy_intents_are_unchanged_after_the_extra_turn() {
    let mut c = stolen_hour_fight(&[CardId::StolenHour], 3);
    play(&mut c, 0, None);
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.enemies[0].intent, crate::enemy::mire_leech::BITE);
    assert_eq!(c.enemies[0].turns, 0, "its move cycle did not advance");
}

#[test]
fn stolen_hour_upgraded_costs_2() {
    let mut c = stolen_hour_fight(&[CardId::StolenHour], 2);
    assert!(!c.can_play(0), "3 Energy base");
    c.hand[0].upgraded = true;
    assert!(c.can_play(0));
    play(&mut c, 0, None);
    assert_eq!(c.player.energy, 0);
}

#[test]
fn stolen_hour_with_still_water_keeps_the_hand_across_the_extra_turn() {
    let mut c = stolen_hour_fight(&[CardId::StolenHour, CardId::Cut, CardId::Cut], 3);
    c.player.statuses.add(Status::StillWater, 2);
    let kept: Vec<u32> = c.hand.iter().skip(1).map(|x| x.uid).collect();
    play(&mut c, 0, None);
    c.apply(Action::EndTurn).unwrap();
    assert!(kept.iter().all(|u| c.hand.iter().any(|x| x.uid == *u)));
    assert_eq!(c.hand.len(), 2 + HAND_SIZE as usize - 2);
}

#[test]
fn stolen_hour_wears_down_your_own_weak_once_per_end_of_turn() {
    // The extra turn costs one tick of your own timed debuffs: they tick at the end
    // of every turn of yours, as they do now.
    let mut c = stolen_hour_fight(&[CardId::StolenHour], 3);
    c.player.statuses.add(Status::Weak, 3);
    play(&mut c, 0, None);
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.player.statuses.get(Status::Weak), 2);
}

#[test]
fn hitting_a_dead_enemy_does_not_kill_it_again() {
    let mut c = fight(&[EnemyKind::ReedShade, EnemyKind::BogWisp]);
    c.enemies[0].hp = 1;
    c.enemies[0].block = 0;
    c.player.statuses.add(Status::Tally, 1);
    c.hit(Combatant::Enemy(0), 5, true);
    assert_eq!(c.enemies[0].hp, 0);
    assert_eq!(c.player.statuses.get(Status::Strength), 1);
    let kills = c.kills;
    c.events.clear();
    c.hit(Combatant::Enemy(0), 5, true);
    assert_eq!(c.kills, kills, "a corpse is not a second kill");
    let died = c
        .events
        .iter()
        .filter(|e| matches!(e, Event::EnemyDied { .. }))
        .count();
    assert_eq!(died, 0, "and does not die again");
    assert_eq!(
        c.player.statuses.get(Status::Strength),
        1,
        "and its death triggers (Tally) do not run twice"
    );
}

#[test]
#[cfg(debug_assertions)]
#[should_panic(expected = "only an enemy move can do that")]
fn a_misplaced_effect_panics_in_debug() {
    let mut c = fight(&[LEECH]);
    c.run_effect(
        Combatant::Player,
        Effect::ApplyAllies {
            status: Status::Strength,
            amount: 1,
        },
        &[],
    );
}

#[test]
#[cfg(not(debug_assertions))] // runs under `cargo test --release` only
fn a_misplaced_effect_is_seen_in_release() {
    let mut c = fight(&[LEECH]);
    c.take_events();
    c.run_effect(
        Combatant::Player,
        Effect::ApplyAllies {
            status: Status::Strength,
            amount: 1,
        },
        &[],
    );
    assert!(matches!(
        c.take_events().as_slice(),
        [Event::Misfire { .. }]
    ));
}
