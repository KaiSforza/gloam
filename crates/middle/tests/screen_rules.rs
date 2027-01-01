//! Rules the screens used to hold themselves and now live in the session: the incense
//! menu, scoring and quitting, the new-run dialog's seed and character, backing out of a
//! pick, reopening the spoils, and what the screen's numbers are made of.

use gloam_core::card::{CardId, CardRef};
use gloam_core::character::Character;
use gloam_core::combat::Phase;
use gloam_core::incense::IncenseId;
use gloam_core::map::NodeKind;
use gloam_core::run::{Room, RunError};
use gloam_core::score::score_for;
use gloam_core::seed::Seed;
use gloam_middle::cards::show_upgraded;
use gloam_middle::combat_session::damage_through_block;
use gloam_middle::command::{CombatCommand, Command};
use gloam_middle::history::{HistoryView, is_seed_char};
use gloam_middle::library::CardFilter;
use gloam_middle::session::{IncenseAct, IncenseTry, Mode, Pick, PickCancel, Screen, Session};
use gloam_middle::storage::Effect;
use gloam_middle::text::run_error_text;

fn on_the_map() -> Session {
    let seed: Seed = "K7QM-X2PA".parse().unwrap();
    let mut s = Session::new(seed);
    s.start_run();
    s.run.offers.clear();
    assert_eq!(s.screen(), Screen::Map);
    s
}

fn in_a_fight() -> Session {
    let mut s = on_the_map();
    let fight = s
        .available_nodes()
        .into_iter()
        .find(|&n| s.run.map.node(n).kind == NodeKind::Fight)
        .expect("the first floor has a fight");
    s.apply(Command::EnterNode(fight));
    assert_eq!(s.screen(), Screen::Combat);
    s
}

fn won() -> Session {
    let mut s = on_the_map();
    s.run.rewards = None;
    s.run.won = true;
    s.run.act_complete = true;
    s.run.room = None;
    assert_eq!(s.screen(), Screen::Victory);
    s
}

fn labels(s: &Session, slot: usize) -> Vec<String> {
    s.incense_rows(slot)
        .into_iter()
        .map(|(_, l, _)| l)
        .collect()
}

// ---- the incense menu ----

#[test]
fn an_empty_slot_has_no_menu() {
    let s = on_the_map();
    assert_eq!(s.incense_in(0), None);
    assert!(s.incense_rows(0).is_empty());
}

#[test]
fn outside_a_fight_an_incense_can_only_be_discarded() {
    let mut s = on_the_map();
    s.run.gain_incense(IncenseId::Stone).unwrap();
    assert_eq!(s.incense_in(0), Some(IncenseId::Stone));
    assert_eq!(s.incense_held()[0], Some(IncenseId::Stone));
    assert_eq!(labels(&s, 0), ["Discard", "Back"]);
    assert!(s.incense_rows(0).iter().all(|(_, _, ok)| *ok));
}

#[test]
fn in_a_fight_the_fights_incense_is_what_is_held() {
    let mut s = in_a_fight();
    s.combat.as_mut().unwrap().combat.incense[2] = Some(IncenseId::Needle);
    assert_eq!(s.incense_held()[2], Some(IncenseId::Needle));
    assert_eq!(
        s.run.incense[2], None,
        "the run hears of it after the fight"
    );
    assert_eq!(labels(&s, 2), ["Throw", "Discard", "Back"]);
    assert_eq!(s.incense_rows(2)[0].0, IncenseAct::Use);
}

#[test]
fn an_ally_incense_needs_mush_and_cannot_be_picked() {
    let mut s = in_a_fight();
    let ui = s.combat.as_mut().unwrap();
    ui.combat.incense[0] = Some(IncenseId::Seedling);
    let has_mush = ui.combat.mush().is_some();
    let use_row = s.incense_rows(0)[0].clone();
    assert_eq!(use_row.0, IncenseAct::Use);
    assert_eq!(use_row.2, has_mush, "usable only with Mush out");
    s.combat.as_mut().unwrap().combat.phase = Phase::PickingIncense;
    let pick = s.incense_rows(0)[0].clone();
    assert_eq!(
        (pick.0, pick.1.as_str(), pick.2),
        (IncenseAct::Pick, "Pick", false)
    );
}

#[test]
fn the_enemies_turn_and_the_end_lock_the_incense() {
    let mut s = in_a_fight();
    s.combat.as_mut().unwrap().combat.incense[0] = Some(IncenseId::Stone);
    let discard = |s: &Session| {
        s.incense_rows(0)
            .iter()
            .find(|r| r.0 == IncenseAct::Discard)
            .unwrap()
            .2
    };
    assert!(discard(&s));
    s.combat.as_mut().unwrap().combat.phase = Phase::Won;
    assert!(!discard(&s), "the fight is over");
    let use_row = &s.incense_rows(0)[0];
    assert!(!use_row.2, "not your turn");
}

#[test]
fn a_disabled_row_says_so_and_changes_nothing() {
    let mut s = in_a_fight();
    s.combat.as_mut().unwrap().combat.incense[0] = Some(IncenseId::Stone);
    s.combat.as_mut().unwrap().combat.phase = Phase::Won;
    let before = s.combat.as_ref().unwrap().combat.incense;
    // Row 0 is the use row, row 1 the discard: both are shut now.
    assert_eq!(s.incense_row(0, 1), IncenseTry::Refused);
    assert_eq!(s.notice.as_deref(), Some("You can't do that right now."));
    assert_eq!(s.combat.as_ref().unwrap().combat.incense, before);
    assert_eq!(s.incense_row(0, 9), IncenseTry::Missing);
}

#[test]
fn a_row_does_what_it_says() {
    let mut s = on_the_map();
    s.run.gain_incense(IncenseId::Stone).unwrap();
    assert_eq!(s.incense_row(0, 1), IncenseTry::Done, "Back");
    assert_eq!(s.run.incense[0], Some(IncenseId::Stone));
    assert_eq!(s.incense_row(0, 0), IncenseTry::Done, "Discard");
    assert_eq!(s.run.incense[0], None);

    let mut f = in_a_fight();
    f.combat.as_mut().unwrap().combat.incense[0] = Some(IncenseId::Stone);
    assert_eq!(f.incense_row(0, 1), IncenseTry::Done, "Discard in a fight");
    assert_eq!(f.combat.as_ref().unwrap().combat.incense[0], None);
}

// ---- score, quit, save ----

#[test]
fn the_score_is_the_cores_for_the_run_so_far() {
    let mut s = on_the_map();
    s.run_ms = 125_000;
    let want = score_for(
        &s.run.stats,
        s.run.won,
        s.run.hp,
        125,
        s.run.bosses_to_win(),
    );
    assert_eq!(s.score().total, want.total);
    assert_eq!(s.score().lines.len(), want.lines.len());
}

#[test]
fn the_score_table_has_a_row_for_each_bonus_earned() {
    let mut s = on_the_map();
    s.run.stats.clean_fights = 2;
    s.run.stats.best_turn_cards = 7;
    let table = s.score();
    let labels: Vec<_> = table.lines.iter().map(|l| l.label).collect();
    assert!(labels.contains(&"Flawless fights") && labels.contains(&"Combo turn"));
    assert!(!labels.contains(&"Relics found"), "nothing earned, no row");
    let points = |l: &str| table.lines.iter().find(|x| x.label == l).unwrap().points;
    assert_eq!((points("Flawless fights"), points("Combo turn")), (4, 9));
}

#[test]
fn quitting_on_the_victory_screen_keeps_the_win() {
    let mut s = won();
    s.quit_game();
    assert!(s.quit);
    assert!(s.recorded);
    assert_eq!(s.unsaved.len(), 1);
}

#[test]
fn quitting_anywhere_else_records_nothing() {
    let mut s = on_the_map();
    s.quit_game();
    assert!(s.quit);
    assert!(!s.recorded);
    assert!(s.unsaved.is_empty());
}

#[test]
fn leaving_the_run_keeps_its_save() {
    let mut s = on_the_map();
    s.queue_save();
    let first = s.take_effects();
    assert!(
        matches!(first.as_slice(), [Effect::SaveRun(_)]),
        "{first:?}"
    );
    s.apply(Command::BackToMenu);
    let effects = s.take_effects();
    assert!(
        matches!(effects.as_slice(), [Effect::SaveRun(_)]),
        "{effects:?}"
    );
    assert!(s.saved_on_disk());
    assert!(s.resume.is_some());
}

#[test]
fn leaving_a_run_that_was_never_saved_saves_it() {
    let mut s = on_the_map();
    s.apply(Command::BackToMenu);
    let effects = s.take_effects();
    assert!(
        matches!(effects.as_slice(), [Effect::SaveRun(_)]),
        "{effects:?}"
    );
}

#[test]
fn a_run_left_for_the_menu_can_be_continued_from_a_real_storage() {
    use gloam_middle::storage::{MemoryStorage, Storage, run_effects};
    let mut m = MemoryStorage::new();
    let mut s = on_the_map();
    s.queue_save();
    run_effects(&mut m, s.take_effects());
    s.apply(Command::BackToMenu);
    s.queue_save(); // a driver's usual call after input: nothing in the menu
    run_effects(&mut m, s.take_effects());
    let saved = m.load_run().unwrap().expect("the run is kept");
    let mut later = Session::new("K7QM-X2PA".parse().unwrap());
    later.load(&m);
    later.continue_run();
    assert_eq!(later.run.seed, saved.run.seed);
    assert_eq!(later.mode, Mode::Run);
}

#[test]
fn leaving_a_lost_run_clears_its_save() {
    let mut s = on_the_map();
    s.queue_save();
    s.take_effects();
    s.run.dead = true;
    s.apply(Command::BackToMenu);
    let effects = s.take_effects();
    assert!(
        matches!(effects.as_slice(), [Effect::ClearRun]),
        "{effects:?}"
    );
    assert!(!s.saved_on_disk());
}

#[test]
fn a_save_read_at_the_start_stays_when_that_run_is_left_for_the_menu() {
    use gloam_middle::storage::{MemoryStorage, Storage};
    let mut m = MemoryStorage::new();
    m.save_run(&gloam_middle::save::SavedRun::new(on_the_map().run, 7))
        .unwrap();
    let mut s = Session::new("K7QM-X2PA".parse().unwrap());
    s.load(&m);
    assert!(s.saved_on_disk());
    s.continue_run();
    s.apply(Command::BackToMenu);
    let effects = s.take_effects();
    assert!(
        matches!(effects.as_slice(), [Effect::SaveRun(_)]),
        "{effects:?}"
    );
    // And with nothing saved there is nothing on disk.
    let mut s = Session::new("K7QM-X2PA".parse().unwrap());
    s.load(&MemoryStorage::new());
    assert!(!s.saved_on_disk());
}

#[test]
fn after_input_scores_a_death_and_queues_the_save() {
    let mut s = on_the_map();
    s.run.dead = true;
    s.after_input();
    assert!(s.recorded, "a death is recorded");
    let effects = s.take_effects();
    assert!(effects.iter().any(|e| matches!(e, Effect::Record(_))));
    assert!(effects.iter().any(|e| matches!(e, Effect::ClearRun)));

    let mut s = on_the_map();
    s.after_input();
    assert!(!s.recorded);
    assert!(matches!(s.take_effects().as_slice(), [Effect::SaveRun(_)]));
}

#[test]
fn after_input_with_nothing_changed_queues_one_save() {
    let mut s = on_the_map();
    let mut saves = 0;
    for _ in 0..100 {
        s.after_input();
        saves += s
            .take_effects()
            .iter()
            .filter(|e| matches!(e, Effect::SaveRun(_)))
            .count();
    }
    assert_eq!(saves, 1);
}

#[test]
fn a_command_that_changes_the_run_queues_a_save_and_a_look_does_not() {
    let mut s = on_the_map();
    s.after_input();
    s.take_effects();
    // Only view state moves: no save.
    s.apply(Command::Tip(None));
    s.apply(Command::Look(Some(0)));
    s.apply(Command::ScrollLog(1));
    s.apply(Command::WheelGrid(1));
    s.after_input();
    assert!(s.take_effects().is_empty());
    // The run moves: a save.
    let node = s.available_nodes()[0];
    s.apply(Command::EnterNode(node));
    s.after_input();
    assert!(
        s.take_effects()
            .iter()
            .any(|e| matches!(e, Effect::SaveRun(_)))
    );
}

#[test]
fn a_fight_command_that_gives_nothing_queues_no_save_but_the_end_of_the_fight_does() {
    let mut s = in_a_fight();
    s.after_input();
    s.take_effects();
    // Looks inside the fight: the saved run is the checkpoint, which they cannot change.
    for c in [
        CombatCommand::HoverCard(0),
        CombatCommand::HoverAway,
        CombatCommand::Select(1),
        CombatCommand::MoveSelection(1),
        CombatCommand::CancelTargeting,
        CombatCommand::MoveTarget(1),
    ] {
        let events = s.apply(Command::Combat(c));
        s.after_input();
        assert!(
            events.is_empty() && s.take_effects().is_empty(),
            "{c:?}: {events:?}"
        );
    }
    // What the fight does is seen as events, and those still ask for a save.
    let events = s.apply(Command::Combat(CombatCommand::EndTurn));
    s.after_input();
    assert!(!events.is_empty());
    assert!(
        s.take_effects()
            .iter()
            .any(|e| matches!(e, Effect::SaveRun(_)))
    );
    // Leaving a won fight hands the result to the run: a save of the run as it is now.
    let ui = s.combat.as_mut().expect("still fighting");
    ui.combat.phase = Phase::Won;
    s.apply(Command::LeaveFight);
    s.after_input();
    assert!(
        s.take_effects()
            .iter()
            .any(|e| matches!(e, Effect::SaveRun(_)))
    );
}

// ---- the new-run dialog ----

#[test]
fn a_random_seed_replaces_the_field_and_ends_editing() {
    let mut s = Session::new("K7QM-X2PA".parse().unwrap());
    s.start_seed_edit();
    s.type_seed_char('a');
    s.randomize_seed();
    assert_ne!(s.menu.seed.to_string(), "K7QM-X2PA");
    assert_eq!(s.menu.editing, None);
}

#[test]
fn seed_typing_takes_letters_digits_and_dashes_up_to_eight_letters() {
    let mut s = Session::new("K7QM-X2PA".parse().unwrap());
    s.type_seed_char('x');
    assert_eq!(s.menu.editing, None, "not editing: the key does nothing");
    s.start_seed_edit();
    for c in "k7qm-x2pa!?q".chars() {
        s.type_seed_char(c);
    }
    assert_eq!(
        s.menu.editing.as_deref(),
        Some("K7QM-X2PA"),
        "9th letter and junk dropped"
    );
    s.seed_backspace();
    assert_eq!(s.menu.editing.as_deref(), Some("K7QM-X2P"));
    s.cancel_seed_edit();
    assert_eq!(s.menu.editing, None);
    assert_eq!(
        s.menu.seed.to_string(),
        "K7QM-X2PA",
        "the seed is unchanged"
    );
}

#[test]
fn a_typed_seed_is_set_or_refused_with_a_notice() {
    let mut s = Session::new("K7QM-X2PA".parse().unwrap());
    s.start_seed_edit();
    for c in "ABCD".chars() {
        s.type_seed_char(c);
    }
    s.commit_seed();
    assert!(s.menu.editing.is_some(), "still editing after a bad seed");
    assert!(s.notice.as_deref().unwrap().starts_with("Not a seed"));
    s.cancel_seed_edit();
    s.start_seed_edit();
    for c in "AAAA-BBBB".chars() {
        s.type_seed_char(c);
    }
    s.notice = None;
    s.commit_seed();
    // Either it was taken (the field closes) or a notice was left (it stays open).
    assert_eq!(s.menu.editing.is_none(), s.notice.is_none());
    if s.menu.editing.is_none() {
        assert_eq!(s.menu.seed.to_string(), "AAAA-BBBB");
    }
    // Nothing being edited: committing does nothing.
    s.cancel_seed_edit();
    s.notice = None;
    s.commit_seed();
    assert_eq!(s.notice, None);
}

#[test]
fn the_character_steps_and_wraps() {
    let mut s = Session::new("K7QM-X2PA".parse().unwrap());
    let all = Character::ALL;
    s.menu.character = all[0];
    s.step_character(-1);
    assert_eq!(s.menu.character, all[all.len() - 1]);
    s.step_character(1);
    assert_eq!(s.menu.character, all[0]);
    s.choose_character(1);
    assert_eq!(s.menu.character, all[1]);
    s.choose_character(99);
    assert_eq!(s.menu.character, all[1], "no such character: unchanged");
}

#[test]
fn the_screens_go_back_to_the_title_and_the_new_run_question_is_answered() {
    let mut s = Session::new("K7QM-X2PA".parse().unwrap());
    s.apply(Command::OpenLibrary);
    assert_eq!(s.mode, Mode::Library);
    s.close_screen();
    assert_eq!(s.mode, Mode::Menu);
    s.ui.confirm_new = true;
    s.answer_new_run(false);
    assert!(!s.ui.confirm_new);
    assert_eq!(s.mode, Mode::Menu);
    s.ui.confirm_new = true;
    s.answer_new_run(true);
    assert!(!s.ui.confirm_new);
    assert_eq!(s.mode, Mode::NewRun);
}

// ---- backing out of a pick, reopening the spoils ----

fn at_rest() -> Session {
    let mut s = on_the_map();
    s.run.room = Some(Room::Rest);
    s
}

#[test]
fn cancelling_a_pick_closes_it_or_just_its_preview() {
    let mut s = at_rest();
    assert_eq!(s.cancel_pick(), PickCancel::Nothing);
    s.apply(Command::RestUpgrade);
    assert_eq!(s.picking, Some(Pick::RestUpgrade));
    s.ui.pick_preview = Some(3);
    assert_eq!(s.cancel_pick(), PickCancel::Previewed(3));
    assert_eq!(s.picking, Some(Pick::RestUpgrade), "only the preview went");
    assert_eq!(s.cancel_pick(), PickCancel::Closed);
    assert_eq!(s.picking, None);
}

#[test]
fn the_lockets_pick_cannot_be_cancelled() {
    let mut s = on_the_map();
    s.picking = Some(Pick::Innate);
    assert_eq!(s.cancel_pick(), PickCancel::Refused);
    assert_eq!(
        s.notice.as_deref(),
        Some(run_error_text(RunError::InnatePending))
    );
    assert_eq!(s.picking, Some(Pick::Innate));
}

#[test]
fn the_spoils_reopen_only_when_there_are_some() {
    let mut s = on_the_map();
    s.run.rewards = None;
    assert!(!s.reopen_rewards());
    assert!(!s.rewards_open);
    s.run.rewards = Some(gloam_core::rewards::Rewards {
        gold: Some(10),
        cards: None,
        extra_cards: None,
        then_cards: None,
        relic: None,
        incense: None,
    });
    assert!(s.reopen_rewards());
    assert!(s.rewards_open);
}

// ---- what the screen's lists and numbers are made of ----

#[test]
fn damage_through_block_is_what_block_does_not_soak() {
    assert_eq!(damage_through_block(9, 1, 0), 9);
    assert_eq!(damage_through_block(4, 3, 5), 7);
    assert_eq!(damage_through_block(4, 3, 50), 0);
}

#[test]
fn only_a_card_the_game_will_take_can_be_chosen() {
    let mut s = in_a_fight();
    let ui = s.combat.as_mut().unwrap();
    assert!(ui.card_usable(0), "a card you can play");
    ui.combat.player.energy = 0;
    let costly = (0..ui.combat.hand.len()).find(|&i| ui.combat.cost_of(&ui.combat.hand[i]) > 0);
    if let Some(i) = costly {
        assert!(!ui.card_usable(i), "no energy");
        ui.combat.phase = Phase::Discarding { count: 1 };
        assert!(ui.card_usable(i), "while discarding any card will do");
    }
    assert!(!ui.card_usable(99), "no such card");
}

#[test]
fn a_pile_is_shown_by_name_so_it_gives_nothing_away() {
    let s = in_a_fight();
    let ui = s.combat.as_ref().unwrap();
    let names: Vec<&str> = ui
        .pile_view(0)
        .iter()
        .map(|(c, _)| c.id.def().name)
        .collect();
    let mut sorted = names.clone();
    sorted.sort();
    assert_eq!(names, sorted);
    assert_eq!(names.len(), ui.combat.draw.len());
}

#[test]
fn showing_upgrades_upgrades_every_card_and_drops_the_cost_note() {
    let mut items = vec![
        (CardRef::from(CardId::Cut), Some(0)),
        (CardRef::from(CardId::Cut), None),
    ];
    show_upgraded(&mut items);
    assert!(items.iter().all(|(c, cost)| c.upgraded && cost.is_none()));
}

#[test]
fn the_library_lists_every_card_and_a_filter_narrows_it() {
    let f = CardFilter::default();
    let plain = f.list(false);
    assert_eq!(plain.len(), CardId::ALL.len());
    assert!(plain.iter().all(|c| !c.upgraded));
    assert!(f.list(true).iter().all(|c| c.upgraded));
}

#[test]
fn a_seed_search_takes_seed_characters_only_and_at_most_nine() {
    assert!(is_seed_char('a') && is_seed_char('7') && is_seed_char('-'));
    assert!(!is_seed_char(' ') && !is_seed_char('!') && !is_seed_char('é'));
    let mut v = HistoryView::default();
    for c in "k7qm-x2pa-zz".chars() {
        v.push_search(c);
    }
    assert_eq!(v.search, "K7QM-X2PA");
}

#[test]
fn the_route_to_a_room_runs_through_the_rooms_ahead() {
    let s = on_the_map();
    let start = s.available_nodes()[0];
    assert_eq!(s.run.path_to(start), vec![start]);
    let next = s.run.map.node(start).next[0];
    let path = s.run.path_to(next);
    assert_eq!(path[0], next);
    assert!(path.contains(&start));
    // A room that can't be reached from here is only itself.
    let behind = s
        .run
        .map
        .start_nodes()
        .into_iter()
        .find(|n| !s.available_nodes().contains(n));
    if let Some(other) = behind {
        assert_eq!(s.run.path_to(other), vec![other]);
    }
}

// ---- words the fight and the map are told in ----

#[test]
fn a_fight_asks_for_what_it_waits_on() {
    use gloam_middle::combat_session::PromptKind;
    let mut s = in_a_fight();
    assert_eq!(s.combat.as_ref().unwrap().prompt(), None);
    s.combat.as_mut().unwrap().combat.phase = Phase::Discarding { count: 2 };
    let p = s.combat.as_ref().unwrap().prompt().unwrap();
    assert_eq!((p.kind, p.tag), (PromptKind::Discarding, "DISCARD"));
    assert_eq!(p.text, "Choose 2 cards to throw away: this is not a play.");
    s.combat.as_mut().unwrap().combat.phase = Phase::PickingIncense;
    assert_eq!(
        s.combat.as_ref().unwrap().prompt().unwrap().kind,
        PromptKind::PickingIncense
    );
}

#[test]
fn the_banner_and_the_room_blurbs_are_worded_here() {
    use gloam_core::rewards::RoomKind;
    use gloam_middle::text::{fight_banner, room_blurb};
    assert_eq!(fight_banner(false, RoomKind::Boss).0, "DEFEATED");
    assert_eq!(
        fight_banner(true, RoomKind::Elite),
        ("VICTORY", "A great foe falls.")
    );
    assert!(room_blurb(NodeKind::Shop, true).starts_with("A free shop"));
    assert!(room_blurb(NodeKind::Shop, false).starts_with("Spend gold"));
}

// ---- the entries the screens read (shop, picker, quick pool) ----

fn enabled(s: &Session) -> Vec<bool> {
    s.entries().iter().map(|e| e.enabled).collect()
}

#[test]
fn a_shop_entry_is_open_when_unsold_and_paid_for() {
    use gloam_core::shop::{Shop, ShopItem};
    let cut = CardRef::from(CardId::Cut);
    let item = |sold| ShopItem {
        item: cut,
        price: 40,
        was: None,
        sold,
    };
    let shop = |used| {
        Room::Shop(Shop {
            cards: vec![item(false), item(true)],
            relics: vec![ShopItem {
                item: gloam_core::relic::RelicId::PaleWick,
                price: 40,
                was: None,
                sold: false,
            }],
            incense: vec![],
            gray: vec![],
            removal_price: 75,
            removal_used: used,
        })
    };
    let mut s = on_the_map();
    s.run.room = Some(shop(false));
    s.run.gold = 39;
    assert_eq!(&enabled(&s)[..4], [false, false, false, false], "too poor");
    s.run.gold = 40;
    assert_eq!(
        &enabled(&s)[..4],
        [true, false, true, false],
        "sold stays shut; removal 75"
    );
    s.run.gold = 75;
    assert!(enabled(&s)[3], "the removal is paid for");
    s.run.room = Some(shop(true));
    assert!(!enabled(&s)[3], "the removal is spent");
}

#[test]
fn the_picker_greys_the_cards_the_pick_cannot_take() {
    // Upgrading: an upgraded card is shut.
    let mut s = at_rest();
    s.run.deck[0].upgraded = true;
    s.apply(Command::RestUpgrade);
    assert_eq!(s.picking, Some(Pick::RestUpgrade));
    let want: Vec<bool> = s.run.deck.iter().map(|c| c.upgradable()).collect();
    assert!(want.iter().any(|b| !b) && want.iter().any(|b| *b));
    assert_eq!(&enabled(&s)[..want.len()], want.as_slice());

    // Removing: an eternal card is shut.
    let eternal = CardId::ALL
        .iter()
        .map(|&id| CardRef::from(id))
        .find(|c| !c.removable());
    if let Some(card) = eternal {
        let mut s = on_the_map();
        s.run.deck.push(card);
        s.picking = Some(Pick::ShopRemoval);
        let want: Vec<bool> = s.run.deck.iter().map(|c| c.removable()).collect();
        assert!(want.iter().any(|b| !b));
        assert_eq!(&enabled(&s)[..want.len()], want.as_slice());
    }

    // The Locket: a card that is Innate already is shut, and there is no Back.
    let mut s = on_the_map();
    s.run.deck[0].innate = true;
    s.picking = Some(Pick::Innate);
    let want: Vec<bool> = s.run.deck.iter().map(|c| c.can_be_made_innate()).collect();
    assert!(!want[0]);
    assert_eq!(enabled(&s), want);
}

#[test]
fn a_full_quick_pool_shuts_the_cards_not_taken() {
    let seed: Seed = "K7QM-X2PA".parse().unwrap();
    let mut s = Session::new(seed);
    s.menu.quick = true;
    s.start_run();
    s.run.offers.clear();
    assert_eq!(s.screen(), Screen::QuickPool);
    let n = s.run.quick_pool.len();
    assert!(enabled(&s)[..n].iter().all(|b| *b), "room for more");
    for i in 0..gloam_core::quick::POOL_PICKS {
        s.apply(Command::PoolToggle(i));
    }
    let now = enabled(&s);
    for (i, open) in now[..n].iter().enumerate() {
        assert_eq!(*open, i < gloam_core::quick::POOL_PICKS, "card {i}");
    }
    s.apply(Command::PoolToggle(0));
    assert!(enabled(&s)[..n].iter().all(|b| *b), "a place is free again");
}

// ---- hovering, backing out, going back ----

#[test]
fn hovering_a_card_lifts_it_but_not_while_aiming_or_after_the_fight() {
    use gloam_middle::command::CombatCommand::{HoverAway, HoverCard, HoverOffer};
    let mut s = in_a_fight();
    s.apply(Command::Combat(HoverCard(2)));
    let ui = s.combat.as_ref().unwrap();
    assert_eq!((ui.selected, ui.focused), (2, true));
    s.apply(Command::Combat(HoverAway));
    assert!(!s.combat.as_ref().unwrap().focused);
    s.combat.as_mut().unwrap().targeting = Some(gloam_middle::combat_session::Targeting {
        hand_index: 0,
        cursor: 0,
        incense: None,
    });
    s.apply(Command::Combat(HoverCard(4)));
    assert_eq!(s.combat.as_ref().unwrap().selected, 2, "aiming: no change");
    s.combat.as_mut().unwrap().focused = true;
    s.apply(Command::Combat(HoverAway));
    assert!(
        s.combat.as_ref().unwrap().focused,
        "the aimed card stays up"
    );
    s.combat.as_mut().unwrap().targeting = None;
    s.apply(Command::Combat(HoverOffer(9)));
    assert_eq!(
        s.combat.as_ref().unwrap().offer_cursor,
        2,
        "clamped to the offer"
    );
    s.combat.as_mut().unwrap().combat.phase = Phase::Won;
    s.apply(Command::Combat(HoverCard(4)));
    assert_eq!(s.combat.as_ref().unwrap().selected, 2, "over: no change");
    s.apply(Command::Combat(HoverOffer(9)));
    assert_eq!(
        s.combat.as_ref().unwrap().offer_cursor,
        2,
        "clamped to the offer"
    );
}

#[test]
fn hovering_an_enemy_aims_only_at_a_living_one_while_aiming() {
    use gloam_middle::command::CombatCommand::Target;
    let mut s = in_a_fight();
    s.apply(Command::Combat(Target(0)));
    assert!(
        s.combat.as_ref().unwrap().targeting.is_none(),
        "not aiming: nothing"
    );
    s.combat.as_mut().unwrap().targeting = Some(gloam_middle::combat_session::Targeting {
        hand_index: 0,
        cursor: 0,
        incense: None,
    });
    s.apply(Command::Combat(Target(99)));
    assert_eq!(s.combat.as_ref().unwrap().targeting.unwrap().cursor, 0);
    assert!(s.combat.as_ref().unwrap().enemy_alive(0));
    assert!(!s.combat.as_ref().unwrap().enemy_alive(99));
}

#[test]
fn the_spoils_close_in_two_steps_by_command() {
    let mut s = on_the_map();
    s.run.rewards = Some(gloam_core::rewards::Rewards {
        gold: Some(10),
        cards: Some(vec![CardRef::from(CardId::Cut)]),
        extra_cards: None,
        then_cards: None,
        relic: None,
        incense: None,
    });
    s.rewards_open = true;
    s.apply(Command::RewardCards);
    assert!(s.reward_cards_open);
    s.apply(Command::CloseSpoils);
    assert!(!s.reward_cards_open && s.rewards_open, "the picker only");
    s.apply(Command::CloseSpoils);
    assert!(!s.rewards_open, "then the spoils");
    s.apply(Command::CloseSpoils);
    assert!(!s.rewards_open, "on the map: nothing");
}

#[test]
fn going_back_reopens_the_spoils_or_walks_into_the_room() {
    let mut s = on_the_map();
    assert!(s.apply(Command::GoBack).is_empty(), "nothing to go back to");
    s.run.rewards = Some(gloam_core::rewards::Rewards {
        gold: Some(10),
        cards: None,
        extra_cards: None,
        then_cards: None,
        relic: None,
        incense: None,
    });
    s.apply(Command::GoBack);
    assert!(s.rewards_open, "the spoils are back");
    // Not from a room of its own.
    let mut s = at_rest();
    s.apply(Command::GoBack);
    assert!(!s.rewards_open);
    // Where the spoils show the key is the same.
    let mut s = won();
    s.run.rewards = Some(gloam_core::rewards::Rewards {
        gold: Some(1),
        cards: None,
        extra_cards: None,
        then_cards: None,
        relic: None,
        incense: None,
    });
    s.apply(Command::GoBack);
    assert!(s.rewards_open);
}

#[test]
fn what_floats_up_the_floor_and_the_pile_names_are_worded_here() {
    use gloam_middle::event::ClaimKind;
    use gloam_middle::text::{PileKind, claim_float, shown_floor};
    assert_eq!(
        claim_float(ClaimKind::Gold(12)).as_deref(),
        Some("+12 gold")
    );
    assert_eq!(claim_float(ClaimKind::Relic).as_deref(), Some("New relic"));
    assert_eq!(
        claim_float(ClaimKind::Incense).as_deref(),
        Some("New incense")
    );
    assert_eq!(
        claim_float(ClaimKind::Card(CardRef::from(CardId::Cut))),
        None
    );
    assert_eq!(shown_floor(0), 1);
    let mut s = on_the_map();
    assert_eq!(s.floor_shown(), 0, "not set out yet");
    let n = s.available_nodes()[0];
    s.run.position = Some(n);
    assert_eq!(s.floor_shown(), shown_floor(s.run.map.node(n).floor));
    assert_eq!(PileKind::Draw.title(), "Draw pile");
    assert_eq!(PileKind::Discard.title(), "Discard pile");
    assert_eq!(PileKind::Exhaust.title(), "Exhaust pile");
    assert!(in_a_fight().combat.as_ref().unwrap().victorious());
}

// ---- a finished fight, and the fight's highlights as commands ----

#[test]
fn a_finished_fight_takes_no_input_but_the_four_the_rules_refuse_aloud() {
    use gloam_middle::command::CombatCommand::{
        AimAndConfirm, CancelTargeting, EndTurn, HoverCard, MoveSelection, Play, PlaySelected,
        Select,
    };
    let mut s = in_a_fight();
    assert!(s.combat.as_ref().unwrap().input_open());
    s.combat.as_mut().unwrap().combat.phase = Phase::Won;
    assert!(!s.combat.as_ref().unwrap().input_open());
    let before = s.combat.as_ref().unwrap().clone();
    for cmd in [
        Play(0),
        PlaySelected,
        Select(3),
        HoverCard(2),
        MoveSelection(1),
        AimAndConfirm(0),
        CancelTargeting,
    ] {
        assert!(s.apply(Command::Combat(cmd)).is_empty(), "{cmd:?}");
    }
    let after = s.combat.as_ref().unwrap();
    assert_eq!(after.selected, before.selected);
    assert_eq!(after.log, before.log, "nothing said, nothing done");
    assert_eq!(after.combat.hand, before.combat.hand);
    // End Turn is still refused with its line, as it always was.
    s.apply(Command::Combat(EndTurn));
    assert_eq!(
        s.combat.as_ref().unwrap().log.last().map(String::as_str),
        Some("! You can't do that right now.")
    );
    // And leaving it works.
    s.apply(Command::LeaveFight);
    assert!(s.combat.is_none());
}

#[test]
fn the_highlights_of_a_fight_are_commands() {
    use gloam_middle::combat_session::Targeting;
    use gloam_middle::command::CombatCommand::{
        AimAndConfirm, CancelTargeting, MoveOffer, MoveSelection, MoveTarget,
    };
    let mut s = in_a_fight();
    let hand = s.combat.as_ref().unwrap().combat.hand.len() as i32;
    s.apply(Command::Combat(MoveSelection(2)));
    let ui = s.combat.as_ref().unwrap();
    assert_eq!((ui.selected as i32, ui.focused), (2.min(hand - 1), true));
    s.apply(Command::Combat(MoveSelection(-9)));
    assert_eq!(s.combat.as_ref().unwrap().selected, 0);

    s.combat.as_mut().unwrap().combat.phase = Phase::Choosing {
        choices: [CardId::Cut, CardId::Cut, CardId::Cut],
    };
    s.apply(Command::Combat(MoveOffer(1)));
    s.apply(Command::Combat(MoveOffer(5)));
    assert_eq!(
        s.combat.as_ref().unwrap().offer_cursor,
        2,
        "to the last offer"
    );
    s.combat.as_mut().unwrap().combat.phase = Phase::PlayerTurn;

    let living = s.combat.as_ref().unwrap().combat.living_enemies();
    let aim = |s: &mut Session| {
        s.combat.as_mut().unwrap().targeting = Some(Targeting {
            hand_index: 0,
            cursor: living[0],
            incense: None,
        });
    };
    aim(&mut s);
    s.apply(Command::Combat(MoveTarget(1)));
    let want = living[1 % living.len()];
    assert_eq!(s.combat.as_ref().unwrap().targeting.unwrap().cursor, want);
    s.apply(Command::Combat(CancelTargeting));
    assert!(s.combat.as_ref().unwrap().targeting.is_none());

    // A click on an enemy that is not there (or when not aiming) does nothing; on a
    // living one while aiming it aims and plays.
    s.apply(Command::Combat(AimAndConfirm(living[0])));
    assert!(s.combat.as_ref().unwrap().targeting.is_none());
    let log = s.combat.as_ref().unwrap().log.len();
    aim(&mut s);
    s.apply(Command::Combat(AimAndConfirm(99)));
    assert!(
        s.combat.as_ref().unwrap().targeting.is_some(),
        "no such enemy"
    );
    assert_eq!(s.combat.as_ref().unwrap().log.len(), log);
    s.apply(Command::Combat(AimAndConfirm(living[0])));
    assert!(s.combat.as_ref().unwrap().targeting.is_none(), "played");
}

#[test]
fn a_session_hides_what_it_keeps_about_the_saved_run() {
    let mut s = on_the_map();
    assert!(s.pending_save().is_none());
    s.queue_save();
    assert!(s.pending_save().is_some() && s.saved_on_disk());
    s.drop_pending_save();
    assert!(s.pending_save().is_none());
    s.queue_save();
    assert!(s.take_pending_save().is_some() && s.take_pending_save().is_none());
}
