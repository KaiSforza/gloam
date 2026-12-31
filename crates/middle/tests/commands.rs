//! The map, the acts, the main menu and a fight's input, driven by commands on a bare
//! session.

use gloam_core::card::{Card, CardId, haunter_starter_deck};
use gloam_core::character::Character;
use gloam_core::combat::{Combat, Phase, PickPurpose};
use gloam_core::encounter::EncounterId;
use gloam_core::enemy::EnemyKind;
use gloam_core::incense::IncenseId;
use gloam_core::map::NodeKind;
use gloam_core::rewards::RoomKind;
use gloam_core::run::RunError;
use gloam_core::seed::Seed;
use gloam_middle::combat_session::CombatSession;
use gloam_middle::command::{CombatCommand, Command};
use gloam_middle::event::GameEvent;
use gloam_middle::session::{Mode, Overlay, Screen, Session};
use gloam_middle::text::run_error_text;

type S = Session;

fn seed() -> Seed {
    "K7QM-X2PA".parse().unwrap()
}

fn on_the_map() -> S {
    let mut s: S = Session::new(seed());
    s.start_run();
    s.run.offers.clear();
    assert_eq!(s.screen(), Screen::Map);
    s
}

// ---- the map ----------------------------------------------------------------------

#[test]
fn entering_a_node_walks_to_it_and_says_which_kind() {
    let mut s = on_the_map();
    let nodes = s.available_nodes();
    assert!(!nodes.is_empty());
    let kind = s.run.map.node(nodes[0]).kind;
    let events = s.apply(Command::EnterNode(nodes[0]));
    assert_eq!(events, vec![GameEvent::Entered(kind)]);
    assert_eq!(s.run.position, Some(nodes[0]));
    assert!(s.notice.is_none());
}

#[test]
fn entering_a_fight_node_starts_the_fight() {
    let mut s = on_the_map();
    let fight = s
        .available_nodes()
        .into_iter()
        .find(|&n| s.run.map.node(n).kind == NodeKind::Fight)
        .expect("the first floor has a fight");
    s.apply(Command::EnterNode(fight));
    assert!(s.combat.is_some());
    assert_eq!(s.screen(), Screen::Combat);
    assert!(s.checkpoint.is_some());
}

#[test]
fn entering_a_node_that_cannot_be_entered_leaves_a_notice() {
    let mut s = on_the_map();
    let node = s.available_nodes()[0];
    s.run.dead = true;
    assert!(s.apply(Command::EnterNode(node)).is_empty());
    assert_eq!(s.notice.as_deref(), Some(run_error_text(RunError::RunOver)));
    assert_eq!(s.run.position, None);
}

#[test]
fn returning_to_a_room_needs_one_that_was_left() {
    let mut s = on_the_map();
    assert!(s.apply(Command::ReturnToRoom).is_empty());
    assert!(s.notice.is_none());
}

// ---- acts --------------------------------------------------------------------------

#[test]
fn the_next_act_begins_when_the_act_is_complete() {
    let mut s = on_the_map();
    s.run.room = None;
    s.run.act_complete = true;
    assert_eq!(s.screen(), Screen::ActComplete);
    s.rewards_open = true;
    let act = s.run.act;
    assert_eq!(s.apply(Command::NextAct), vec![GameEvent::ActChanged]);
    assert_eq!(s.run.act, act + 1);
    assert!(!s.rewards_open);
    assert!(s.notice.is_none());
}

#[test]
fn the_next_act_is_refused_before_the_act_is_complete() {
    let mut s = on_the_map();
    s.rewards_open = true;
    assert!(s.apply(Command::NextAct).is_empty());
    assert_eq!(
        s.notice.as_deref(),
        Some(run_error_text(RunError::ActNotComplete))
    );
    assert_eq!(s.run.act, 1);
    // As before: the spoils close even when the act did not change.
    assert!(!s.rewards_open);
}

// ---- the main menu -----------------------------------------------------------------

#[test]
fn start_run_and_quick_play_open_the_new_run_dialog() {
    let mut s: S = Session::new(seed());
    s.menu.editing = Some("AB".into());
    assert!(s.apply(Command::StartRun).is_empty());
    assert_eq!(s.mode, Mode::NewRun);
    assert!(!s.menu.quick);
    assert!(s.menu.editing.is_none());
    s.mode = Mode::Menu;
    assert!(s.apply(Command::QuickPlay).is_empty());
    assert_eq!(s.mode, Mode::NewRun);
    assert!(s.menu.quick);
    s.mode = Mode::Menu;
    s.apply(Command::StartRun);
    assert!(!s.menu.quick, "Start run turns Quick Play off again");
}

#[test]
fn the_start_run_dialog_is_driven_by_commands() {
    let mut s: S = Session::new(seed());
    s.apply(Command::StartRun);
    assert_eq!(s.screen(), Screen::NewRun);
    s.apply(Command::PickCharacter(1));
    assert_eq!(s.menu.character, Character::ALL[1]);
    let before = s.menu.seed;
    s.apply(Command::RandomSeed);
    assert_ne!(s.menu.seed, before, "a fresh seed");
    s.apply(Command::EditSeed);
    assert!(s.menu.editing.is_some());
    for c in "K7QM".chars() {
        s.apply(Command::SeedChar(c));
    }
    assert_eq!(s.menu.editing.as_deref(), Some("K7QM"));
    s.apply(Command::SeedBackspace);
    assert_eq!(s.menu.editing.as_deref(), Some("K7Q"));
    s.apply(Command::CancelSeedEdit);
    assert!(
        s.menu.editing.is_none(),
        "giving up leaves the seed as it was"
    );
    s.apply(Command::EditSeed);
    s.apply(Command::CommitSeed);
    s.apply(Command::CloseScreen);
    assert_eq!(s.screen(), Screen::Title);
    s.apply(Command::StartRun);
    s.apply(Command::Begin);
    assert_eq!(s.mode, Mode::Run);
    assert_eq!(s.run.character, Character::ALL[1]);
}

#[test]
fn answering_the_new_run_question_opens_the_dialog_or_keeps_the_run() {
    let mut other: S = Session::new(seed());
    other.start_run();
    for (yes, mode) in [(true, Mode::NewRun), (false, Mode::Menu)] {
        let mut s: S = Session::new(seed());
        s.resume = Some(other.snapshot());
        s.apply(Command::StartRun);
        assert!(s.ui.confirm_new);
        s.apply(Command::AnswerNewRun(yes));
        assert!(!s.ui.confirm_new);
        assert_eq!(s.mode, mode);
        assert!(
            s.resume.is_some(),
            "the saved run is kept until a run begins"
        );
    }
}

#[test]
fn looking_at_a_room_is_forgotten_on_entering_one() {
    let mut s = on_the_map();
    let id = s.run.available_nodes()[0];
    s.apply(Command::PeekRoom(Some(id)));
    assert_eq!(s.ui.map_peek, Some(id));
    s.apply(Command::EnterNode(id));
    assert_eq!(s.ui.map_peek, None);
}

#[test]
fn resting_on_a_relic_gives_a_popup_and_a_fight_thing_needs_a_fight() {
    use gloam_middle::session::Tip;
    let mut s = on_the_map();
    s.apply(Command::Tip(Some(Tip::Relic(0))));
    let p = s.popup().expect("a popup for the first relic");
    assert_eq!(p.title, s.run.relics[0].name());
    s.apply(Command::Tip(Some(Tip::Player)));
    assert!(s.popup().is_none(), "you are not in a fight");
    s.apply(Command::Tip(None));
    assert!(s.ui.tip.is_none());
}

#[test]
fn the_incense_menu_opens_only_over_an_incense() {
    let mut s = on_the_map();
    s.apply(Command::OpenIncense(0));
    assert_eq!(s.ui.incense_menu, None, "no incense in the slot");
    s.apply(Command::CloseIncense);
}

#[test]
fn the_settings_open_close_and_step_by_commands() {
    let mut s: S = Session::new(seed());
    s.apply(Command::OpenSettings);
    assert!(s.options.open);
    s.apply(Command::StepSetting(0));
    assert_eq!(s.options.value(0), "Off");
    s.apply(Command::CloseSettings);
    assert!(!s.options.open);
}

#[test]
fn a_saved_run_is_asked_about_before_a_new_one() {
    let mut s: S = Session::new(seed());
    let mut other: S = Session::new(seed());
    other.start_run();
    s.resume = Some(other.snapshot());
    assert_eq!(s.apply(Command::QuickPlay), vec![GameEvent::AskNewRun]);
    assert!(s.ui.confirm_new);
    assert_eq!(s.mode, Mode::Menu);
    assert!(s.menu.quick);
    assert!(s.resume.is_some());
}

#[test]
fn continue_picks_up_the_saved_run() {
    let mut s: S = Session::new(seed());
    assert!(s.apply(Command::Continue).is_empty(), "nothing to continue");
    assert_eq!(s.mode, Mode::Menu);
    let mut other: S = Session::new(seed());
    other.start_run();
    other.run_ms = 5000;
    s.resume = Some(other.snapshot());
    assert_eq!(s.apply(Command::Continue), vec![GameEvent::RunResumed]);
    assert_eq!(s.mode, Mode::Run);
    assert_eq!(s.run_ms, 5000);
    assert!(s.resume.is_none());
}

#[test]
fn library_and_history_are_screens_of_the_menu() {
    let mut s: S = Session::new(seed());
    assert_eq!(
        s.apply(Command::OpenLibrary),
        vec![GameEvent::Opened(Mode::Library)]
    );
    assert_eq!(s.screen(), Screen::Library);
    s.mode = Mode::Menu;
    assert_eq!(
        s.apply(Command::OpenHistory),
        vec![GameEvent::Opened(Mode::History)]
    );
    assert_eq!(s.screen(), Screen::History);
}

#[test]
fn settings_are_a_screens_own_state() {
    let mut s: S = Session::new(seed());
    assert!(s.apply(Command::OpenSettings).is_empty());
    assert_eq!(s.mode, Mode::Menu);
}

#[test]
fn quit_asks_to_close() {
    let mut s: S = Session::new(seed());
    assert!(!s.quit);
    assert!(s.apply(Command::Quit).is_empty());
    assert!(s.quit);
}

#[test]
fn quit_commands_do_nothing_when_the_game_cannot_be_quit() {
    let mut s: S = Session::new(seed());
    assert!(s.can_quit, "quitting is on by default");
    s.can_quit = false;
    assert!(s.apply(Command::Quit).is_empty());
    assert!(!s.quit);
    assert!(s.apply(Command::QuitGame).is_empty());
    assert!(!s.quit);
    s.quit_game();
    assert!(!s.quit);
}

#[test]
fn the_title_offers_no_quit_when_the_game_cannot_be_quit() {
    let mut s: S = Session::new(seed());
    let has_quit = |s: &S| s.entries().iter().any(|e| e.choice == Command::Quit);
    assert!(has_quit(&s));
    s.can_quit = false;
    assert!(!has_quit(&s));
    assert!(!s.entries().is_empty());
}

#[test]
fn back_to_menu_leaves_the_run_saved_and_keeps_its_seed() {
    let mut s = on_the_map();
    assert_eq!(s.apply(Command::BackToMenu), vec![GameEvent::LeftRun]);
    assert_eq!(s.mode, Mode::Menu);
    assert_eq!(s.menu.seed, s.run.seed);
    assert!(s.resume.is_some(), "Continue picks it up");
    assert!(s.combat.is_none());
}

#[test]
fn back_to_menu_from_a_lost_run_leaves_nothing_to_continue() {
    let mut s = on_the_map();
    s.run.dead = true;
    s.apply(Command::BackToMenu);
    assert_eq!(s.mode, Mode::Menu);
    assert!(s.resume.is_none());
}

#[test]
fn finishing_a_won_run_goes_back_to_the_menu() {
    let mut s = on_the_map();
    s.run.won = true;
    s.run.room = None;
    s.run.act = 3;
    s.run.act_complete = true;
    assert_eq!(s.apply(Command::FinishRun), vec![GameEvent::LeftRun]);
    assert_eq!(s.screen(), Screen::Title);
    assert_eq!(s.menu.seed, seed());
    assert!(s.resume.is_none());
}

// ---- a fight's input ---------------------------------------------------------------

const LEECH: EnemyKind = EnemyKind::MireLeech;

fn fight_with(enemies: &[EnemyKind], incense: &[IncenseId], hand: &[CardId]) -> S {
    let mut c = Combat::with_character(
        Seed::from_bits(1),
        0,
        &haunter_starter_deck(),
        70,
        70,
        enemies,
        &[],
        Character::Haunter,
    );
    for (slot, id) in incense.iter().enumerate() {
        c.incense[slot] = Some(*id);
    }
    c.hand = hand
        .iter()
        .enumerate()
        .map(|(i, &id)| Card {
            uid: 500 + i as u32,
            id,
            upgraded: false,
        })
        .collect();
    let mut s: S = Session::new(seed());
    s.start_run();
    s.run.offers.clear();
    s.combat = Some(CombatSession::new(
        c,
        RoomKind::Normal,
        EncounterId::LeechPair,
    ));
    s
}

fn fight(s: &S) -> &CombatSession {
    s.combat.as_ref().unwrap()
}

fn combat(cmd: CombatCommand) -> Command {
    Command::Combat(cmd)
}

#[test]
fn a_fight_command_with_no_fight_does_nothing() {
    let mut s = on_the_map();
    assert!(s.apply(combat(CombatCommand::EndTurn)).is_empty());
    assert!(s.apply(combat(CombatCommand::Play(0))).is_empty());
}

#[test]
fn select_highlights_a_card_and_stays_in_the_hand() {
    let mut s = fight_with(&[LEECH], &[], &[CardId::Cut, CardId::Cut, CardId::Cut]);
    assert!(s.apply(combat(CombatCommand::Select(2))).is_empty());
    assert_eq!(fight(&s).selected, 2);
    s.apply(combat(CombatCommand::Select(9)));
    assert_eq!(
        fight(&s).selected,
        2,
        "past the end it stops at the last card"
    );
}

#[test]
fn play_aims_a_card_at_an_enemy_and_confirm_plays_it() {
    let mut s = fight_with(&[LEECH, LEECH], &[], &[CardId::Cut, CardId::Cut]);
    let hp = fight(&s).combat.enemies[1].hp;
    // Asking for a target is no event: nothing has happened yet.
    assert!(s.apply(combat(CombatCommand::Play(0))).is_empty());
    assert!(fight(&s).targeting.is_some());
    assert!(s.apply(combat(CombatCommand::Target(1))).is_empty());
    assert_eq!(fight(&s).targeting.unwrap().cursor, 1);
    let events = s.apply(combat(CombatCommand::ConfirmTarget));
    assert!(!events.is_empty());
    assert!(events.iter().all(|e| matches!(e, GameEvent::Combat(_))));
    assert!(fight(&s).combat.enemies[1].hp < hp);
    assert_eq!(fight(&s).combat.hand.len(), 1);
    assert!(fight(&s).targeting.is_none());
}

#[test]
fn the_confirm_cards_setting_makes_a_play_wait_for_the_confirm_command() {
    let mut s = fight_with(&[LEECH], &[], &[CardId::Shroud, CardId::Shroud]);
    // Off: played at once.
    s.apply(combat(CombatCommand::Play(0)));
    assert_eq!(fight(&s).combat.hand.len(), 1);
    // On: it waits, and cancelling keeps it.
    s.apply(Command::StepSetting(2));
    assert_eq!(s.options.value(2), "On");
    assert!(s.apply(combat(CombatCommand::Play(0))).is_empty());
    assert_eq!(fight(&s).confirming, Some(0));
    s.apply(combat(CombatCommand::CancelTargeting));
    assert!(fight(&s).confirming.is_none());
    assert_eq!(fight(&s).combat.hand.len(), 1);
    s.apply(combat(CombatCommand::Play(0)));
    let events = s.apply(combat(CombatCommand::ConfirmTarget));
    assert!(!events.is_empty());
    assert!(fight(&s).combat.hand.is_empty());
}

#[test]
fn a_numbered_play_is_a_whole_play_even_with_confirm_cards_on() {
    let mut s = fight_with(&[LEECH], &[], &[CardId::Shroud, CardId::Shroud]);
    s.apply(Command::StepSetting(2));
    s.play_numbered(1, None).unwrap();
    assert!(fight(&s).confirming.is_none());
    assert_eq!(fight(&s).combat.hand.len(), 1);
}

#[test]
fn target_skips_an_enemy_that_is_gone_and_a_fight_not_aiming() {
    let mut s = fight_with(&[LEECH, LEECH], &[], &[CardId::Cut]);
    s.apply(combat(CombatCommand::Target(1)));
    assert!(fight(&s).targeting.is_none());
    s.apply(combat(CombatCommand::PlaySelected));
    let first = fight(&s).targeting.unwrap().cursor;
    s.apply(combat(CombatCommand::Target(7)));
    assert_eq!(fight(&s).targeting.unwrap().cursor, first);
}

#[test]
fn play_selected_plays_the_highlighted_card() {
    let mut s = fight_with(&[LEECH], &[], &[CardId::Cut, CardId::Shroud]);
    s.apply(combat(CombatCommand::Select(1)));
    let events = s.apply(combat(CombatCommand::PlaySelected));
    // Shroud needs no target: it is played at once.
    assert!(!events.is_empty());
    assert_eq!(fight(&s).combat.hand.len(), 1);
    assert_eq!(fight(&s).combat.hand[0].id, CardId::Cut);
}

#[test]
fn end_turn_hands_the_turn_over() {
    let mut s = fight_with(&[LEECH], &[], &[CardId::Cut]);
    let events = s.apply(combat(CombatCommand::EndTurn));
    assert!(!events.is_empty());
    assert!(events.iter().all(|e| matches!(e, GameEvent::Combat(_))));
    // Events stay queued for the animator.
    assert!(!fight(&s).queued_events().is_empty());
}

#[test]
fn only_the_new_events_are_reported() {
    let mut s = fight_with(&[LEECH], &[], &[CardId::Shroud, CardId::Shroud]);
    let first = s.apply(combat(CombatCommand::Play(0)));
    let second = s.apply(combat(CombatCommand::Play(0)));
    let queued = fight(&s).queued_events().len();
    assert!(first.len() + second.len() <= queued);
    assert!(!first.is_empty() && !second.is_empty());
}

#[test]
fn use_incense_burns_one_that_needs_no_target() {
    let mut s = fight_with(&[LEECH], &[IncenseId::Stone], &[CardId::Cut]);
    let events = s.apply(combat(CombatCommand::UseIncense {
        slot: 0,
        target: None,
    }));
    assert!(!events.is_empty());
    assert_eq!(fight(&s).combat.player.block, 14);
    assert!(fight(&s).combat.incense[0].is_none());
}

#[test]
fn use_incense_aims_a_thrown_one_and_a_target_throws_it() {
    let mut s = fight_with(&[LEECH, LEECH], &[IncenseId::Needle], &[CardId::Cut]);
    assert!(
        s.apply(combat(CombatCommand::UseIncense {
            slot: 0,
            target: None
        }))
        .is_empty()
    );
    assert!(fight(&s).targeting.is_some(), "it asks for a target");
    s.apply(combat(CombatCommand::ConfirmTarget));
    assert!(fight(&s).combat.incense[0].is_none());

    let mut t = fight_with(&[LEECH, LEECH], &[IncenseId::Needle], &[CardId::Cut]);
    let events = t.apply(combat(CombatCommand::UseIncense {
        slot: 0,
        target: Some(1),
    }));
    assert!(!events.is_empty());
    // 20 damage fells a leech; the other is untouched.
    assert!(!fight(&t).combat.enemies[1].is_alive());
    assert!(fight(&t).combat.enemies[0].is_alive());
    assert!(fight(&t).targeting.is_none());
}

#[test]
fn choose_offered_takes_one_of_the_three_cards() {
    let mut s = fight_with(&[LEECH], &[], &[CardId::Cut]);
    s.combat.as_mut().unwrap().combat.phase = Phase::Choosing {
        choices: [CardId::Shroud, CardId::Fade, CardId::Sting],
    };
    let events = s.apply(combat(CombatCommand::ChooseOffered(1)));
    assert!(!events.is_empty());
    assert_eq!(fight(&s).combat.phase, Phase::PlayerTurn);
    assert!(fight(&s).combat.hand.iter().any(|c| c.id == CardId::Fade));
}

#[test]
fn choose_offered_without_an_offer_does_nothing() {
    let mut s = fight_with(&[LEECH], &[], &[CardId::Cut]);
    assert!(s.apply(combat(CombatCommand::ChooseOffered(1))).is_empty());
    assert_eq!(fight(&s).combat.hand.len(), 1);
}

#[test]
fn discard_throws_away_the_chosen_card() {
    let mut s = fight_with(&[LEECH], &[], &[CardId::Cut, CardId::Shroud]);
    s.combat.as_mut().unwrap().combat.phase = Phase::Discarding { count: 1 };
    let events = s.apply(combat(CombatCommand::Discard(1)));
    assert!(!events.is_empty());
    assert_eq!(fight(&s).combat.hand.len(), 1);
    assert_eq!(fight(&s).combat.hand[0].id, CardId::Cut);
    assert_eq!(fight(&s).combat.phase, Phase::PlayerTurn);
}

#[test]
fn pick_card_picks_from_the_hand_while_asked() {
    let mut s = fight_with(&[LEECH], &[], &[CardId::Cut, CardId::Shroud]);
    s.combat.as_mut().unwrap().combat.phase = Phase::PickingCard {
        purpose: PickPurpose::CostCut { amount: 1 },
    };
    // Cutting a cost is no event of the rules.
    s.apply(combat(CombatCommand::PickCard(0)));
    assert_eq!(fight(&s).combat.phase, Phase::PlayerTurn);
    assert_eq!(fight(&s).combat.hand.len(), 2, "nothing was played");
}

#[test]
fn pick_incense_picks_a_held_one_while_asked() {
    let mut s = fight_with(&[LEECH], &[IncenseId::Stone], &[CardId::Cut]);
    s.combat.as_mut().unwrap().combat.phase = Phase::PickingIncense;
    let events = s.apply(combat(CombatCommand::PickIncense(0)));
    assert!(!events.is_empty());
    assert_eq!(fight(&s).combat.phase, Phase::PlayerTurn);
    assert_eq!(fight(&s).combat.player.block, 14);
    assert_eq!(fight(&s).combat.incense[0], Some(IncenseId::Stone), "kept");
}

#[test]
fn discard_incense_throws_one_away() {
    let mut s = fight_with(&[LEECH], &[IncenseId::Stone], &[CardId::Cut]);
    s.apply(combat(CombatCommand::DiscardIncense(0)));
    assert!(fight(&s).combat.incense[0].is_none());
    assert_eq!(fight(&s).combat.player.block, 0, "unused");
}

// ---- the viewers ------------------------------------------------------------------

#[test]
fn the_deck_viewer_lists_the_deck_and_upgrades_show_every_card_upgraded() {
    let mut s = on_the_map();
    s.apply(Command::OpenViewer(Overlay::Deck));
    assert_eq!(s.viewer_cards().len(), s.run.deck.len());
    assert!(s.viewer_cards().iter().all(|(c, _)| !c.upgraded));
    s.apply(Command::ViewerUpgrades);
    assert!(s.viewer_cards().iter().all(|(c, _)| c.upgraded));
    s.apply(Command::CloseViewer);
    assert_eq!(s.ui.viewer.open, None);
}

#[test]
fn the_piles_viewer_switches_piles_and_the_log_scrolls_within_its_lines() {
    let mut s = fight_with(&[LEECH], &[], &[CardId::Cut]);
    s.apply(Command::OpenViewer(Overlay::Piles));
    s.apply(Command::ViewerTab(5));
    assert_eq!(s.ui.viewer.tab, 2);
    s.apply(Command::OpenViewer(Overlay::Log));
    s.apply(Command::ScrollLog(1000));
    assert_eq!(s.ui.viewer.scroll, s.log_lines().len().saturating_sub(1));
    s.apply(Command::ScrollLog(-1000));
    assert_eq!(s.ui.viewer.scroll, 0);
}

#[test]
fn the_history_asks_for_the_runs_and_types_a_seed_search_only_when_asked_to() {
    let mut s: S = Session::new(seed());
    s.apply(Command::OpenHistory);
    assert!(s.history_wanted);
    s.set_history(Vec::new());
    assert!(!s.history_wanted);
    s.apply(Command::SearchChar('k'));
    assert_eq!(s.ui.history.view.search, "");
    s.apply(Command::HistoryChip(2));
    s.apply(Command::SearchChar('k'));
    s.apply(Command::SearchChar('7'));
    assert_eq!(s.ui.history.view.search, "K7");
    s.apply(Command::SearchBackspace);
    s.apply(Command::SearchDone);
    assert_eq!(
        (s.ui.history.view.search.as_str(), s.ui.history.searching),
        ("K", false)
    );
    s.apply(Command::HistoryChip(2));
    s.apply(Command::SearchChar('k'));
    s.apply(Command::SearchCancel);
    assert_eq!(
        (s.ui.history.view.search.as_str(), s.ui.history.searching),
        ("", false)
    );
    s.apply(Command::HistoryChip(0));
    assert_eq!(s.ui.history.view.sort, 1);
    s.apply(Command::HistoryClear);
    assert_eq!(s.ui.history.view.sort, 0);
    s.apply(Command::HistoryMove(5));
    assert_eq!(s.ui.history.cursor, 0);
}

// ---- the library screen -----------------------------------------------------

fn library() -> Session {
    let mut s = Session::new(seed());
    s.apply(Command::OpenLibrary);
    s
}

#[test]
fn library_tab_switch_resets_the_cursor() {
    let mut s = library();
    s.apply(Command::LibraryMove(7));
    assert_eq!(s.ui.library.cursor, 7);
    s.apply(Command::LibraryTab(1));
    assert_eq!(s.ui.library.tab, gloam_middle::session::LibTab::Relics);
    assert_eq!(s.ui.library.cursor, 0);
    assert_eq!(s.ui.library.scroll, 0);
}

#[test]
fn library_move_clamps_at_both_ends() {
    let mut s = library();
    let len = s.library_len();
    s.apply(Command::LibraryMove(-5));
    assert_eq!(s.ui.library.cursor, 0);
    s.apply(Command::LibraryMove(100_000));
    assert_eq!(s.ui.library.cursor, len - 1);
    s.apply(Command::LibrarySelect(usize::MAX));
    assert_eq!(s.ui.library.cursor, len - 1);
}

#[test]
fn library_filters_shrink_the_cards_and_clear_restores_them() {
    let mut s = library();
    let all = s.library_rows().len();
    assert_eq!(all, s.library_len());
    let item = s
        .library_filter_rows()
        .iter()
        .find(|r| !r.group && r.label == "Attack")
        .and_then(|r| r.index)
        .expect("a type filter");
    s.apply(Command::LibraryFilter(item));
    let kept = s.library_rows().len();
    assert!(kept > 0 && kept < all);
    s.apply(Command::LibraryClearFilters);
    assert_eq!(s.library_rows().len(), all);
}

#[test]
fn library_detail_is_filled_for_every_tab() {
    let mut s = library();
    (0..gloam_middle::session::LibTab::ALL.len()).for_each(|i| {
        s.apply(Command::LibraryTab(i));
        let d = s.library_detail();
        assert!(!d.title.is_empty(), "tab {i}");
        assert!(!d.lines.is_empty(), "tab {i}");
    });
}

#[test]
fn library_upgraded_shows_upgraded_cards() {
    let mut s = library();
    assert!(s.library_rows().iter().all(|r| !r.card.unwrap().upgraded));
    s.apply(Command::LibraryUpgraded);
    assert!(s.library_rows().iter().all(|r| r.card.unwrap().upgraded));
}

#[test]
fn library_focus_goes_to_the_filters_only_where_there_are_some_and_the_highlight_stays_in_them() {
    use gloam_middle::session::LibFocus;
    let mut s = library();
    s.apply(Command::LibraryFocus(LibFocus::Filters));
    assert_eq!(s.ui.library.focus, LibFocus::Filters);
    let n = s
        .library_filter_rows()
        .iter()
        .filter(|r| r.index.is_some())
        .count();
    s.apply(Command::LibraryFilterMove(100_000));
    assert_eq!(s.ui.library.filter_cursor, n - 1);
    s.apply(Command::LibraryFilterMove(-100_000));
    assert_eq!(s.ui.library.filter_cursor, 0);
    s.apply(Command::LibraryFilterLook(usize::MAX));
    assert_eq!(s.ui.library.filter_cursor, n - 1);
    s.apply(Command::LibraryFocus(LibFocus::List));
    assert_eq!(s.ui.library.focus, LibFocus::List);
    // The ancients have no filters, so the keys stay on the list.
    s.apply(Command::LibraryTab(3));
    s.apply(Command::LibraryFocus(LibFocus::Filters));
    assert_eq!(s.ui.library.focus, LibFocus::List);
    s.apply(Command::LibraryFilterMove(1));
    assert_eq!(s.ui.library.filter_cursor, 0);
}

#[test]
fn the_quit_question_names_the_seed_of_the_run_it_keeps() {
    let s = on_the_map();
    let q = s.quit_dialog();
    assert!(q.question.ends_with('?'));
    assert!(q.saved.contains(&s.run.seed.to_string()), "{}", q.saved);
    assert!(q.menu.starts_with("Menu"));
    assert!(q.can_quit);
}

#[test]
fn the_quit_question_without_quit_only_offers_the_menu() {
    let mut s = on_the_map();
    s.can_quit = false;
    let q = s.quit_dialog();
    assert!(!q.can_quit);
    assert!(q.question.contains("menu") && !q.question.contains("Leave"));
    assert!(q.menu.starts_with("Menu"));
}
