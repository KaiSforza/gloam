use super::*;
use crate::text::enemy_label;
use gloam_core::card::{Card, CardId, haunter_starter_deck};
use gloam_core::enemy::EnemyKind;
use gloam_core::seed::Seed;

fn ui(enemies: &[EnemyKind]) -> CombatSession {
    let c = Combat::new(
        Seed::from_bits(1),
        0,
        &haunter_starter_deck(),
        70,
        70,
        enemies,
    );
    CombatSession::new(c, RoomKind::Normal, EncounterId::LeechPair)
}

fn set_hand(ui: &mut CombatSession, cards: &[CardId]) {
    ui.combat.hand = cards
        .iter()
        .enumerate()
        .map(|(i, &id)| Card {
            uid: 500 + i as u32,
            id,
            upgraded: false,
        })
        .collect();
}

const LEECH: EnemyKind = EnemyKind::MireLeech;

#[test]
fn a_card_a_relic_made_exhausting_says_so_in_its_text() {
    use gloam_core::character::Character;
    use gloam_core::relic::RelicId;
    let c = Combat::with_character(
        Seed::from_bits(1),
        0,
        &haunter_starter_deck(),
        70,
        70,
        &[LEECH],
        &[RelicId::LuckyFolio],
        Character::Haunter,
    );
    let u = CombatSession::new(c, RoomKind::Normal, EncounterId::LeechPair);
    // The one card whose printed text doesn't exhaust but whose copy in this fight does.
    let made: Vec<usize> = (0..u.combat.hand.len())
        .filter(|&i| {
            let card = &u.combat.hand[i];
            u.combat.def_of(card).exhaust && !card.def().exhaust
        })
        .collect();
    assert_eq!(made.len(), 1, "the Folio made one card");
    assert!(format!("{:?}", u.card_segments(made[0])).contains("Exhaust"));
}

#[test]
fn a_write_through_the_session_drops_the_saved_preview() {
    let mut u = ui(&[LEECH]);
    let before = u.combat.preview();
    assert!(std::sync::Arc::ptr_eq(&before, &u.combat.preview()));
    // No `combat_mut()`, no `touch()`: writing through the field says it itself.
    u.combat.player.block = 99;
    let after = u.combat.preview();
    assert!(!std::sync::Arc::ptr_eq(&before, &after));
    assert_ne!(*before, *after, "99 Block soaks what the Leech deals");
}

#[test]
fn labels_disambiguate_duplicates() {
    let u = ui(&[LEECH, EnemyKind::BogWisp, LEECH]);
    assert_eq!(enemy_label(&u.combat, 0), "Mire Leech A");
    assert_eq!(enemy_label(&u.combat, 1), "Bog Wisp");
    assert_eq!(enemy_label(&u.combat, 2), "Mire Leech B");
}

#[test]
fn a_single_enemy_still_has_to_be_chosen() {
    let mut u = ui(&[LEECH]);
    set_hand(&mut u, &[CardId::Cut]);
    let hp = u.combat.enemies[0].hp;
    u.play_selected();
    assert_eq!(u.targeting.map(|t| t.cursor), Some(0));
    assert_eq!(
        u.combat.enemies[0].hp, hp,
        "nothing is spent until confirmed"
    );
    assert_eq!(u.combat.hand.len(), 1);
    u.confirm_target();
    assert!(u.targeting.is_none());
    assert_eq!(u.combat.enemies[0].hp, hp - 6);
}

#[test]
fn several_enemies_ask_for_a_target() {
    let mut u = ui(&[LEECH, LEECH]);
    set_hand(&mut u, &[CardId::Cut]);
    u.play_selected();
    assert_eq!(u.targeting.map(|t| t.cursor), Some(0));
    assert_eq!(u.combat.hand.len(), 1, "nothing is spent yet");
    u.move_target(1);
    u.confirm_target();
    assert!(u.targeting.is_none());
    assert!(u.combat.enemies[1].hp < u.combat.enemies[1].max_hp);
    assert_eq!(u.combat.enemies[0].hp, u.combat.enemies[0].max_hp);
}

#[test]
fn target_cycling_skips_the_dead_and_wraps() {
    let mut u = ui(&[LEECH, LEECH, LEECH]);
    u.combat.enemies[1].hp = 0;
    set_hand(&mut u, &[CardId::Cut]);
    u.play_selected();
    u.move_target(1);
    assert_eq!(u.targeting.unwrap().cursor, 2);
    u.move_target(1);
    assert_eq!(u.targeting.unwrap().cursor, 0);
    u.move_target(-1);
    assert_eq!(u.targeting.unwrap().cursor, 2);
}

#[test]
fn cancelling_targeting_keeps_the_card() {
    let mut u = ui(&[LEECH, LEECH]);
    set_hand(&mut u, &[CardId::Cut]);
    u.play_selected();
    u.cancel_targeting();
    assert!(u.targeting.is_none());
    assert_eq!(u.combat.hand.len(), 1);
}

#[test]
fn clicking_an_enemy_plays_the_card_on_it() {
    let mut u = ui(&[LEECH, LEECH]);
    set_hand(&mut u, &[CardId::Cut]);
    u.click_enemy(1); // not targeting: ignored
    assert_eq!(u.combat.hand.len(), 1);
    u.play_selected();
    u.click_enemy(1);
    assert!(u.combat.hand.is_empty());
    assert!(u.combat.enemies[1].hp < u.combat.enemies[1].max_hp);
}

#[test]
fn with_confirm_cards_off_an_untargeted_card_is_played_at_once() {
    let mut u = ui(&[LEECH]);
    set_hand(&mut u, &[CardId::Shroud]);
    u.play_selected();
    assert!(u.confirming.is_none());
    assert!(u.combat.hand.is_empty());
    assert!(u.combat.player.block > 0);
}

#[test]
fn with_confirm_cards_on_a_card_waits_until_it_is_confirmed() {
    let mut u = ui(&[LEECH]);
    u.confirm_cards = true;
    set_hand(&mut u, &[CardId::Shroud]);
    u.play_selected();
    assert_eq!(u.confirming, Some(0));
    assert_eq!(u.combat.hand.len(), 1, "nothing is spent yet");
    assert_eq!(u.combat.player.block, 0);
    let p = u.prompt().unwrap();
    assert_eq!((p.kind, p.tag), (PromptKind::Confirming, "PLAY"));
    u.confirm_target();
    assert!(u.confirming.is_none());
    assert!(u.combat.hand.is_empty());
    assert!(u.combat.player.block > 0);
    assert!(u.prompt().is_none());
}

#[test]
fn asking_for_the_waiting_card_again_plays_it() {
    let mut u = ui(&[LEECH]);
    u.confirm_cards = true;
    set_hand(&mut u, &[CardId::Shroud, CardId::Shroud]);
    u.play(1);
    u.play(0);
    assert_eq!(u.confirming, Some(0), "another card takes the wait");
    assert_eq!(u.combat.hand.len(), 2);
    u.play(0);
    assert!(u.confirming.is_none());
    assert_eq!(u.combat.hand.len(), 1);
}

#[test]
fn cancelling_a_confirmation_keeps_the_card() {
    let mut u = ui(&[LEECH]);
    u.confirm_cards = true;
    set_hand(&mut u, &[CardId::Shroud]);
    u.play_selected();
    u.cancel_targeting();
    assert!(u.confirming.is_none());
    assert_eq!(u.combat.hand.len(), 1);
    assert_eq!(u.combat.player.block, 0);
    assert!(u.prompt().is_none());
}

#[test]
fn with_confirm_cards_on_an_aimed_card_still_waits_in_targeting() {
    let mut u = ui(&[LEECH]);
    u.confirm_cards = true;
    set_hand(&mut u, &[CardId::Cut]);
    u.play_selected();
    assert!(u.confirming.is_none());
    assert!(u.targeting.is_some());
}

#[test]
fn a_card_waiting_for_confirmation_keeps_the_hand_still_and_ends_with_the_turn() {
    let mut u = ui(&[LEECH]);
    u.confirm_cards = true;
    set_hand(&mut u, &[CardId::Shroud, CardId::Shroud]);
    u.play(1);
    u.hover_card(0);
    u.hover_away();
    assert_eq!(u.selected, 1);
    assert!(u.focused);
    u.end_turn();
    assert!(u.confirming.is_none());
}

#[test]
fn discarding_never_asks_for_a_confirmation() {
    let mut u = ui(&[LEECH]);
    u.confirm_cards = true;
    set_hand(&mut u, &[CardId::Shroud, CardId::Shroud, CardId::Shroud]);
    u.combat.phase = Phase::Discarding { count: 1 };
    u.play(0);
    assert!(u.confirming.is_none());
    assert_eq!(u.combat.hand.len(), 2, "it was thrown away at once");
}

fn numbers(segs: &[Segment]) -> Vec<(i32, i32)> {
    segs.iter()
        .filter_map(|s| match s {
            Segment::Number { shown, base } => Some((*shown, *base)),
            _ => None,
        })
        .collect()
}

#[test]
fn card_text_follows_the_players_statuses() {
    let mut u = ui(&[LEECH]);
    set_hand(&mut u, &[CardId::Cut, CardId::Shroud]);
    assert_eq!(numbers(&u.card_segments(0)), vec![(6, 6)]);
    u.combat
        .player
        .statuses
        .add(gloam_core::status::Status::Strength, 2);
    u.combat
        .player
        .statuses
        .add(gloam_core::status::Status::Dexterity, -1);
    assert_eq!(numbers(&u.card_segments(0)), vec![(8, 6)]);
    assert_eq!(numbers(&u.card_segments(1)), vec![(4, 5)]);
    assert!(u.card_segments(9).is_empty());
}

#[test]
fn aiming_at_a_vulnerable_enemy_shows_the_real_damage() {
    let mut u = ui(&[LEECH, LEECH]);
    u.combat.enemies[1]
        .statuses
        .add(gloam_core::status::Status::Vulnerable, 1);
    set_hand(&mut u, &[CardId::Cut, CardId::Cut]);
    u.play(0);
    // Aiming at the plain enemy: no change.
    assert_eq!(numbers(&u.card_segments(0)), vec![(6, 6)]);
    assert_eq!(u.target_preview(0), Some((6, 6, 1)));
    assert_eq!(u.target_preview(1), None, "only the aimed enemy previews");
    // Move to the vulnerable one: 6 -> 9.
    u.move_target(1);
    assert_eq!(numbers(&u.card_segments(0)), vec![(9, 6)]);
    assert_eq!(u.target_preview(1), Some((9, 6, 1)));
    // The other card in hand isn't being aimed, so it isn't affected.
    assert_eq!(numbers(&u.card_segments(1)), vec![(6, 6)]);
    // Confirming really does 9.
    let hp = u.combat.enemies[1].hp;
    u.confirm_target();
    assert_eq!(u.combat.enemies[1].hp, hp - 9);
}

#[test]
fn no_preview_when_not_aiming() {
    let mut u = ui(&[LEECH]);
    set_hand(&mut u, &[CardId::Cut]);
    assert_eq!(u.target_preview(0), None);
    u.play_selected();
    assert!(u.target_preview(0).is_some());
    u.cancel_targeting();
    assert_eq!(u.target_preview(0), None);
}

#[test]
fn untargeted_cards_play_immediately() {
    let mut u = ui(&[LEECH, LEECH]);
    set_hand(&mut u, &[CardId::Shroud]);
    u.play_selected();
    assert_eq!(u.combat.player.block, 5);
}

#[test]
fn unaffordable_cards_explain_themselves() {
    let mut u = ui(&[LEECH]);
    set_hand(&mut u, &[CardId::Cut]);
    u.combat.player.energy = 0;
    u.play_selected();
    assert_eq!(u.combat.hand.len(), 1);
    assert!(u.log.last().unwrap().starts_with("! Not enough"));
}

#[test]
fn unplayable_cards_say_so_not_that_you_lack_energy() {
    let mut u = ui(&[LEECH]);
    set_hand(&mut u, &[CardId::Gnaw]);
    u.play_selected();
    assert_eq!(u.combat.hand.len(), 1);
    assert!(
        u.log.last().unwrap().contains("can't be played"),
        "{:?}",
        u.log.last()
    );
}

#[test]
fn discard_phase_discards_the_chosen_card() {
    let mut u = ui(&[LEECH]);
    set_hand(&mut u, &[CardId::Fade, CardId::Cut, CardId::Shroud]);
    u.play_selected();
    assert!(matches!(u.combat.phase, Phase::Discarding { count: 1 }));
    u.select(1);
    u.play_selected();
    assert_eq!(u.combat.phase, Phase::PlayerTurn);
    assert_eq!(u.combat.hand.len(), 1);
    // Hand was [Cut, Shroud] after playing Fade; index 1 (Shroud) went.
    assert_eq!(u.combat.hand[0].id, CardId::Cut);
}

#[test]
fn selection_moves_and_stays_in_bounds() {
    let mut u = ui(&[LEECH]);
    set_hand(&mut u, &[CardId::Cut, CardId::Cut, CardId::Cut]);
    u.select(0);
    u.move_selection(-1);
    assert_eq!(u.selected, 0);
    u.move_selection(5);
    assert_eq!(u.selected, 2);
    u.select(99);
    assert_eq!(u.selected, 2);
}

#[test]
fn selection_clamps_after_the_hand_shrinks() {
    let mut u = ui(&[LEECH]);
    set_hand(&mut u, &[CardId::Shroud, CardId::Shroud]);
    u.select(1);
    u.play_selected();
    assert_eq!(u.selected, 0);
}

#[test]
fn log_describes_the_action() {
    let mut u = ui(&[LEECH]);
    set_hand(&mut u, &[CardId::Cut]);
    u.play_selected();
    u.confirm_target();
    let text = u.log.join("\n");
    assert!(text.contains("You play Cut."), "{text}");
    assert!(text.contains("Mire Leech takes 6 damage."), "{text}");
}

#[test]
fn end_turn_logs_enemy_actions() {
    let mut u = ui(&[LEECH]);
    u.end_turn();
    let text = u.log.join("\n");
    assert!(text.contains("Mire Leech uses"), "{text}");
    assert!(text.contains("-- Turn 2 --"), "{text}");
}

#[test]
fn nothing_happens_after_the_fight_is_over() {
    let mut u = ui(&[LEECH]);
    u.combat.enemies[0].hp = 1;
    set_hand(&mut u, &[CardId::Cut, CardId::Cut]);
    u.play_selected();
    u.confirm_target();
    assert!(u.is_over());
    let before = u.combat.hand.len();
    u.play_selected();
    u.end_turn();
    assert_eq!(u.combat.hand.len(), before);
}

#[test]
fn the_log_names_the_cluster_that_was_hit_not_the_sporeling_that_replaced_it() {
    let mut u = ui(&[gloam_core::enemy::EnemyKind::SporeCluster, LEECH]);
    u.combat.enemies[0].hp = 1;
    set_hand(&mut u, &[CardId::Cut]);
    u.play_selected();
    u.confirm_target();
    let text = u.log.join(
        "
",
    );
    assert!(text.contains("Spore Cluster takes"), "{text}");
    assert!(text.contains("Spore Cluster dies"), "{text}");
    assert!(text.contains("A Sporeling appears"), "{text}");
    assert!(!text.contains("Sporeling A takes"), "{text}");
}

#[test]
fn playing_a_card_through_the_session_aims_then_spends_it() {
    let mut u = ui(&[LEECH, LEECH]);
    set_hand(&mut u, &[CardId::Cut]);
    let hp = u.combat.enemies[1].hp;
    u.play(0);
    assert_eq!(
        u.targeting,
        Some(Targeting {
            hand_index: 0,
            cursor: 0,
            incense: None
        })
    );
    assert_eq!(u.combat.hand.len(), 1, "nothing is spent while aiming");
    u.move_target(1);
    u.confirm_target();
    assert!(u.targeting.is_none());
    assert!(u.combat.hand.is_empty());
    assert_eq!(u.combat.enemies[1].hp, hp - 6);
    assert!(u.log.join("\n").contains("You play Cut."));
    assert!(!u.take_events().is_empty());
}

#[test]
fn throwing_an_incense_opens_targeting() {
    use gloam_core::incense::IncenseId;
    let mut u = ui(&[LEECH, LEECH]);
    u.combat.incense[0] = Some(IncenseId::Needle);
    let hp = u.combat.enemies[0].hp;
    u.use_incense(0);
    assert_eq!(
        u.targeting,
        Some(Targeting {
            hand_index: 0,
            cursor: 0,
            incense: Some(0)
        })
    );
    assert_eq!(
        u.combat.enemies[0].hp, hp,
        "nothing is thrown until confirmed"
    );
    u.confirm_target();
    assert!(u.targeting.is_none());
    assert!(u.combat.enemies[0].hp < hp);
}

// ---- confirming a card by clicking what it is for ----

#[test]
fn a_self_card_waiting_to_be_confirmed_is_played_by_clicking_the_player() {
    let mut u = ui(&[LEECH]);
    u.confirm_cards = true;
    set_hand(&mut u, &[CardId::Shroud]);
    u.click_player(); // nothing waits
    assert_eq!(u.combat.hand.len(), 1);
    u.play_selected();
    assert!(u.confirm_hits_player() && !u.confirm_hits_enemy(0));
    assert!(u.prompt().unwrap().text.contains("click yourself"));
    u.click_enemy(0); // an enemy is not what this one is for
    assert_eq!(u.confirming, Some(0));
    u.click_player();
    assert!(u.confirming.is_none() && u.combat.hand.is_empty());
    assert!(u.combat.player.block > 0);
}

#[test]
fn clicking_the_player_does_nothing_for_an_aimed_card_or_with_nothing_waiting() {
    let mut u = ui(&[LEECH]);
    u.confirm_cards = true;
    set_hand(&mut u, &[CardId::Cut]);
    u.play_selected();
    assert!(u.targeting.is_some());
    u.click_player();
    assert!(u.targeting.is_some() && u.combat.hand.len() == 1);
}

#[test]
fn an_attack_on_every_enemy_waits_and_previews_each_living_enemy() {
    use gloam_core::status::Status;
    let mut u = ui(&[LEECH, LEECH, LEECH]);
    u.confirm_cards = true;
    u.combat.enemies[1].statuses.add(Status::Vulnerable, 2);
    u.combat.enemies[2].hp = 0;
    set_hand(&mut u, &[CardId::EmberRain]);
    u.play_selected();
    assert_eq!(u.confirming, Some(0));
    assert!(u.targeting.is_none());
    assert!(u.prompt().unwrap().text.contains("every enemy"));
    let (plain, hurt) = (u.target_preview(0).unwrap(), u.target_preview(1).unwrap());
    assert_eq!((plain.0, plain.1, plain.2), (3, 3, 3));
    assert_eq!((hurt.0, hurt.1, hurt.2), (4, 3, 3), "Vulnerable counts");
    assert!(u.confirm_hits_enemy(0) && u.confirm_hits_enemy(1));
    assert!(!u.confirm_hits_enemy(2), "a dead enemy is not lit");
    assert!(u.target_preview(2).is_none());
    assert!(!u.confirm_hits_player());
}

#[test]
fn clicking_any_living_enemy_plays_the_attack_on_all_of_them() {
    let mut u = ui(&[LEECH, LEECH, LEECH]);
    u.confirm_cards = true;
    u.combat.enemies[2].hp = 0;
    set_hand(&mut u, &[CardId::EmberRain]);
    u.play_selected();
    u.click_enemy(2); // dead: nothing
    u.click_player(); // not for this card
    assert_eq!(u.confirming, Some(0));
    u.click_enemy(1);
    assert!(u.confirming.is_none() && u.combat.hand.is_empty());
    for (i, e) in u.combat.enemies.iter().take(2).enumerate() {
        assert!(e.hp < e.max_hp, "enemy {i}");
    }
}

#[test]
fn an_attack_on_every_enemy_plays_at_once_without_the_option_and_cancel_keeps_it() {
    let mut u = ui(&[LEECH, LEECH]);
    set_hand(&mut u, &[CardId::EmberRain]);
    u.play_selected();
    assert!(u.confirming.is_none() && u.combat.hand.is_empty());
    let mut u = ui(&[LEECH, LEECH]);
    u.confirm_cards = true;
    set_hand(&mut u, &[CardId::EmberRain]);
    u.play_selected();
    u.cancel_targeting();
    assert!(u.confirming.is_none() && u.combat.hand.len() == 1);
    assert!(u.target_preview(0).is_none());
    assert!(u.combat.enemies.iter().all(|e| e.hp == e.max_hp));
}

#[test]
fn a_won_fight_with_debt_logs_that_it_comes_due() {
    use gloam_core::status::Status;
    let mut u = ui(&[EnemyKind::MireLeech]);
    u.combat.player.statuses.add(Status::Debt, 9);
    u.combat.enemies[0].hp = 1;
    set_hand(&mut u, &[CardId::Cut]);
    u.run(Action::PlayCard {
        hand_index: 0,
        target: Some(0),
    });
    assert!(u.is_over(), "{:?}", u.log);
    assert!(
        u.log.iter().any(|l| l == "The debt of 9 gold comes due."),
        "{:?}",
        u.log
    );
}

#[test]
fn a_won_fight_without_debt_logs_nothing_of_it() {
    let mut u = ui(&[EnemyKind::MireLeech]);
    u.combat.enemies[0].hp = 1;
    set_hand(&mut u, &[CardId::Cut]);
    u.run(Action::PlayCard {
        hand_index: 0,
        target: Some(0),
    });
    assert!(u.is_over());
    assert!(!u.log.iter().any(|l| l.contains("debt")), "{:?}", u.log);
}

#[test]
fn a_won_quick_play_fight_does_not_log_a_debt_that_is_not_paid() {
    use gloam_core::status::Status;
    let mut u = ui(&[EnemyKind::MireLeech]);
    u.pays_debt = false;
    u.combat.player.statuses.add(Status::Debt, 9);
    u.combat.enemies[0].hp = 1;
    set_hand(&mut u, &[CardId::Cut]);
    u.run(Action::PlayCard {
        hand_index: 0,
        target: Some(0),
    });
    assert!(u.is_over());
    assert!(!u.log.iter().any(|l| l.contains("debt")), "{:?}", u.log);
}
