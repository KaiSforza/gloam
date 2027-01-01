#[allow(unused_imports)]
use crate::{
    animation::*, common::*, events::*, events_more::*, fuzz::*, history::*, incense::*,
    keyboard::*, library_anim::*, menu_library::*, piles::*, pin::*, previews::*, quick_play::*,
    render::*, run_end::*, shop::*, tooltips::*, upgrade_popup::*,
};

// ---- mouse --------------------------------------------------------------

#[test]
pub(crate) fn clicking_a_boon_chooses_it() {
    let mut app = App::new(seed());
    render(&mut app);
    click_hit(&mut app, Hit::Choice(0));
    assert!(app.session.run.offers.is_empty());
    assert_ne!(app.session.screen(), Screen::Ancient);
}

#[test]
pub(crate) fn the_ancient_offers_a_gift_and_two_bargains_that_say_what_they_cost() {
    let mut app = App::new(seed());
    let entries = app.session.entries();
    assert_eq!(entries.len(), 3);
    let text = render(&mut app);
    assert_eq!(text.matches(" Gift ").count(), 1, "{text}");
    assert_eq!(text.matches(" Bargain ").count(), 2, "{text}");
    assert!(text.contains("Lose "), "bargains show their cost\n{text}");
    assert!(entries[0].title.starts_with("[Gift]"));
    assert!(entries[1].title.starts_with("[Bargain]"));
}

#[test]
pub(crate) fn a_card_choice_boon_opens_the_card_rewards_screen() {
    use gloam_core::ancient::{Boon, Cost, Gain};
    let mut app = App::new(seed());
    app.session.run.offers = vec![Boon::bargain(
        Gain::CardChoice(Some(gloam_core::card::CardRarity::Rare)),
        Cost::Gold(75),
    )];
    let deck = app.session.run.deck.len();
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Rewards);
    let text = render(&mut app);
    assert!(text.contains("Add a card to your deck"), "{text}");
    key(&mut app, KeyCode::Enter); // opens the picker
    assert_eq!(app.session.run.deck.len(), deck, "nothing is taken yet");
    let text = render(&mut app);
    for c in app
        .session
        .run
        .rewards
        .as_ref()
        .unwrap()
        .cards
        .as_ref()
        .unwrap()
    {
        assert!(
            text.contains(c.def().name),
            "{} missing\n{text}",
            c.def().name
        );
    }
    key(&mut app, KeyCode::Enter); // first card
    assert_eq!(app.session.run.deck.len(), deck + 1);
    assert_eq!(app.session.screen(), Screen::Map, "nothing left to claim");
}

#[test]
pub(crate) fn a_card_choice_boon_can_be_set_aside_and_reopened() {
    use gloam_core::ancient::{Boon, Gain};
    let mut app = App::new(seed());
    app.session.run.offers = vec![Boon::gift(Gain::CardChoice(None))];
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Esc);
    assert_eq!(app.session.screen(), Screen::Map);
    let text = render(&mut app);
    assert!(text.contains("Unclaimed rewards"), "{text}");
    ch(&mut app, 'r');
    assert_eq!(app.session.screen(), Screen::Rewards);
}

#[test]
pub(crate) fn hovering_a_menu_entry_moves_the_cursor() {
    let mut app = App::new(seed());
    render(&mut app);
    let (x, y) = center_of(&app, Hit::Choice(2));
    mouse(&mut app, MouseEventKind::Moved, x, y);
    assert_eq!(app.cursor, 2);
}

#[test]
pub(crate) fn clicking_a_map_node_enters_it() {
    let mut app = App::new(seed());
    take_first_boon(&mut app);
    render(&mut app);
    click_hit(&mut app, Hit::Node(1));
    assert_eq!(app.session.screen(), Screen::Combat);
    let second = app.session.run.map.start_nodes()[1];
    assert_eq!(app.session.run.position, Some(second));
}

#[test]
pub(crate) fn hovering_a_card_selects_it() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    render(&mut app);
    let (x, y) = center_of(&app, Hit::Card(3));
    mouse(&mut app, MouseEventKind::Moved, x, y);
    assert_eq!(app.session.combat.as_ref().unwrap().selected, 3);
}

#[test]
pub(crate) fn clicking_a_card_plays_it() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    {
        // Make card 0 a Shroud so it needs no target.
        let ui = app.session.combat.as_mut().unwrap();
        ui.combat_mut().hand[0].id = gloam_core::card::CardId::Shroud;
    }
    render(&mut app);
    click_hit(&mut app, Hit::Card(0));
    let ui = app.session.combat.as_ref().unwrap();
    assert_eq!(ui.combat.player.block, 5);
}

/// Burn a Talon in the first fight, so that it is offering three cards.
pub(crate) fn into_choosing(app: &mut App) -> [CardId; 3] {
    into_fight(app);
    app.session.combat.as_mut().unwrap().combat.incense[0] =
        Some(gloam_core::incense::IncenseId::Talon);
    app.session.combat.as_mut().unwrap().use_incense(0);
    let Phase::Choosing { choices } = app.session.combat.as_ref().unwrap().combat.phase else {
        panic!("not choosing");
    };
    choices
}

#[test]
pub(crate) fn an_offered_card_is_taken_by_key() {
    let mut app = App::new(seed());
    let choices = into_choosing(&mut app);
    let hand = app.session.combat.as_ref().unwrap().combat.hand.len();
    let text = render(&mut app);
    assert!(text.contains("CHOOSE"), "{text}");
    // Nothing else acts, and Esc does nothing.
    key(&mut app, KeyCode::Esc);
    ch(&mut app, 'e');
    key(&mut app, KeyCode::Enter);
    let ui = app.session.combat.as_ref().unwrap();
    assert_eq!(ui.combat.hand.len(), hand + 1, "Enter takes the first");
    assert_eq!(ui.combat.hand.last().unwrap().id, choices[0]);
    // Another round: right moves, a number takes.
    let mut app = App::new(seed());
    let choices = into_choosing(&mut app);
    key(&mut app, KeyCode::Right);
    key(&mut app, KeyCode::Right);
    key(&mut app, KeyCode::Enter);
    assert_eq!(
        app.session
            .combat
            .as_ref()
            .unwrap()
            .combat
            .hand
            .last()
            .unwrap()
            .id,
        choices[2]
    );
    let mut app = App::new(seed());
    let choices = into_choosing(&mut app);
    ch(&mut app, '2');
    let ui = app.session.combat.as_ref().unwrap();
    assert_eq!(ui.combat.hand.last().unwrap().id, choices[1]);
    assert_eq!(ui.combat.phase, Phase::PlayerTurn);
}

#[test]
pub(crate) fn an_offered_card_is_taken_by_click() {
    let mut app = App::new(seed());
    let choices = into_choosing(&mut app);
    let hand = app.session.combat.as_ref().unwrap().combat.hand.len();
    render(&mut app);
    // The hand and the end-turn button do nothing meanwhile.
    click_hit(&mut app, Hit::Card(0));
    click_hit(&mut app, Hit::EndTurn);
    assert!(matches!(
        app.session.combat.as_ref().unwrap().combat.phase,
        Phase::Choosing { .. }
    ));
    click_hit(&mut app, Hit::Offer(1));
    let ui = app.session.combat.as_ref().unwrap();
    assert_eq!(ui.combat.hand.len(), hand + 1);
    assert_eq!(ui.combat.hand.last().unwrap().id, choices[1]);
}

#[test]
pub(crate) fn clicking_a_card_then_an_enemy_attacks_it() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    {
        let ui = app.session.combat.as_mut().unwrap();
        ui.combat_mut().hand[0].id = gloam_core::card::CardId::Cut;
        if ui.combat.enemies.len() < 2 {
            return;
        }
    }
    render(&mut app);
    click_hit(&mut app, Hit::Card(0));
    assert!(app.session.combat.as_ref().unwrap().targeting.is_some());
    render(&mut app);
    let last = app.session.combat.as_ref().unwrap().combat.enemies.len() - 1;
    let hp = app.session.combat.as_ref().unwrap().combat.enemies[last].hp;
    click_hit(&mut app, Hit::Enemy(last));
    let ui = app.session.combat.as_ref().unwrap();
    assert!(ui.targeting.is_none());
    assert!(ui.combat.enemies[last].hp < hp);
}

#[test]
pub(crate) fn right_click_cancels_targeting() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    {
        let ui = app.session.combat.as_mut().unwrap();
        ui.combat_mut().hand[0].id = gloam_core::card::CardId::Cut;
        if ui.combat.enemies.len() < 2 {
            return;
        }
    }
    render(&mut app);
    click_hit(&mut app, Hit::Card(0));
    mouse(&mut app, MouseEventKind::Down(MouseButton::Right), 5, 5);
    assert!(app.session.combat.as_ref().unwrap().targeting.is_none());
}

// ---- the Cancel button and the "Confirm choices" option ---------------------------

/// A fight with `cards` in hand and "Confirm choices" as given.
pub(crate) fn confirm_fight(confirm: bool, cards: &[gloam_core::card::CardId]) -> App {
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, cards);
    if confirm {
        let _ = app
            .session
            .apply(gloam_middle::command::Command::StepSetting(2));
    }
    render(&mut app);
    app
}

pub(crate) fn hand_len(app: &App) -> usize {
    app.session.combat.as_ref().unwrap().combat.hand.len()
}

pub(crate) fn confirming(app: &App) -> Option<usize> {
    app.session.combat.as_ref().unwrap().confirming
}

#[test]
pub(crate) fn with_confirm_cards_off_a_click_plays_the_card_at_once() {
    use gloam_core::card::CardId;
    let mut app = confirm_fight(false, &[CardId::Shroud, CardId::Shroud]);
    click_hit(&mut app, Hit::Card(0));
    assert_eq!(hand_len(&app), 1);
    assert_eq!(confirming(&app), None);
    render(&mut app);
    assert!(!app.hits.iter().any(|h| h.hit == Hit::Cancel));
}

#[test]
pub(crate) fn with_confirm_cards_on_a_click_arms_the_card_and_a_second_click_plays_it() {
    use gloam_core::card::CardId;
    let mut app = confirm_fight(true, &[CardId::Shroud, CardId::Shroud]);
    click_hit(&mut app, Hit::Card(0));
    assert_eq!(hand_len(&app), 2, "not played yet");
    assert_eq!(confirming(&app), Some(0));
    let text = render(&mut app);
    assert!(text.contains("Confirm to play this card"), "{text}");
    click_hit(&mut app, Hit::Card(0));
    assert_eq!(hand_len(&app), 1);
    assert_eq!(confirming(&app), None);
}

#[test]
pub(crate) fn a_card_that_waits_is_played_by_enter_or_space_or_the_message() {
    use gloam_core::card::CardId;
    let mut app = confirm_fight(true, &[CardId::Shroud; 3]);
    key(&mut app, KeyCode::Enter);
    assert_eq!(confirming(&app), Some(0));
    assert_eq!(hand_len(&app), 3);
    key(&mut app, KeyCode::Enter);
    assert_eq!(hand_len(&app), 2);
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Char(' '));
    assert_eq!(hand_len(&app), 1);
    render(&mut app);
    click_hit(&mut app, Hit::Card(0));
    render(&mut app);
    click_hit(&mut app, Hit::Message);
    assert_eq!(hand_len(&app), 0);
}

#[test]
pub(crate) fn escape_and_right_click_put_a_waiting_card_back() {
    use gloam_core::card::CardId;
    let mut app = confirm_fight(true, &[CardId::Shroud, CardId::Shroud]);
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Esc);
    assert_eq!(confirming(&app), None);
    assert_eq!(hand_len(&app), 2);
    key(&mut app, KeyCode::Enter);
    mouse(&mut app, MouseEventKind::Down(MouseButton::Right), 5, 5);
    assert_eq!(confirming(&app), None);
    assert_eq!(hand_len(&app), 2);
}

#[test]
pub(crate) fn the_cancel_button_shows_while_a_card_waits_and_puts_it_back() {
    use gloam_core::card::CardId;
    let mut app = confirm_fight(true, &[CardId::Shroud, CardId::Shroud]);
    assert!(
        !app.hits.iter().any(|h| h.hit == Hit::Cancel),
        "nothing yet"
    );
    click_hit(&mut app, Hit::Card(0));
    let text = render(&mut app);
    assert!(text.contains("Cancel"), "{text}");
    let at = app.hits.iter().find(|h| h.hit == Hit::Cancel).unwrap().rect;
    assert_eq!(at.y, 0, "in the top bar");
    for other in [Hit::MapButton, Hit::Deck, Hit::Options, Hit::Log] {
        let r = app.hits.iter().find(|h| h.hit == other).unwrap().rect;
        assert!(r.x >= at.right() || r.right() <= at.x, "{other:?} overlaps");
    }
    click_hit(&mut app, Hit::Cancel);
    assert_eq!(confirming(&app), None);
    assert_eq!(hand_len(&app), 2, "the card stays in the hand");
    render(&mut app);
    assert!(
        !app.hits.iter().any(|h| h.hit == Hit::Cancel),
        "hidden again"
    );
}

#[test]
pub(crate) fn the_cancel_button_shows_while_aiming_and_stops_it() {
    use gloam_core::card::CardId;
    use gloam_core::enemy::EnemyKind;
    let mut app = fight_against(&[EnemyKind::MireLeech, EnemyKind::MireLeech]);
    set_hand(&mut app, &[CardId::Cut, CardId::Cut]);
    render(&mut app);
    assert!(!app.hits.iter().any(|h| h.hit == Hit::Cancel));
    click_hit(&mut app, Hit::Card(0));
    assert!(app.session.combat.as_ref().unwrap().targeting.is_some());
    render(&mut app);
    click_hit(&mut app, Hit::Cancel);
    assert!(app.session.combat.as_ref().unwrap().targeting.is_none());
    assert_eq!(hand_len(&app), 2);
}

#[test]
pub(crate) fn the_cancel_button_closes_a_viewer_the_options_and_the_quit_question() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    ch(&mut app, 'd');
    assert!(app.session.ui.viewer.open.is_some());
    render(&mut app);
    click_hit(&mut app, Hit::Cancel);
    assert!(app.session.ui.viewer.open.is_none());
    ch(&mut app, 'o');
    render(&mut app);
    click_hit(&mut app, Hit::Cancel);
    assert!(app.options.is_none());
    ch(&mut app, 'q');
    assert!(app.confirm_quit);
    render(&mut app);
    click_hit(&mut app, Hit::Cancel);
    assert!(!app.confirm_quit);
    render(&mut app);
    assert!(!app.hits.iter().any(|h| h.hit == Hit::Cancel));
}

#[test]
pub(crate) fn the_options_menu_toggles_confirm_cards() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    ch(&mut app, 'o');
    let text = render(&mut app);
    assert!(text.contains("Confirm choices"), "{text}");
    assert_eq!(app.session.options.value(2), "Off");
    click_hit(&mut app, Hit::OptRow(2));
    assert_eq!(app.session.options.value(2), "On");
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.options.value(2), "Off");
}

#[test]
pub(crate) fn clicking_end_turn_ends_the_turn() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    render(&mut app);
    click_hit(&mut app, Hit::EndTurn);
    assert_eq!(app.session.combat.as_ref().unwrap().combat.turn, 2);
}

#[test]
pub(crate) fn the_scroll_wheel_moves_the_selection() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    mouse(&mut app, MouseEventKind::ScrollDown, 10, 10);
    assert_eq!(app.session.combat.as_ref().unwrap().selected, 1);
    mouse(&mut app, MouseEventKind::ScrollUp, 10, 10);
    assert_eq!(app.session.combat.as_ref().unwrap().selected, 0);
}

#[test]
pub(crate) fn the_scroll_wheel_moves_the_options_row() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    app.options = Some(0);
    mouse(&mut app, MouseEventKind::ScrollDown, 10, 10);
    assert_eq!(app.options, Some(1));
    mouse(&mut app, MouseEventKind::ScrollDown, 10, 10);
    assert_eq!(app.options, Some(2));
    mouse(&mut app, MouseEventKind::ScrollUp, 10, 10);
    assert_eq!(app.options, Some(1));
    mouse(&mut app, MouseEventKind::ScrollUp, 10, 10);
    mouse(&mut app, MouseEventKind::ScrollUp, 10, 10);
    assert_eq!(app.options, Some(0));
}

#[test]
pub(crate) fn the_scroll_wheel_moves_the_incense_menu_row() {
    use gloam_core::incense::IncenseId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    app.session.combat.as_mut().unwrap().combat.incense[0] = Some(IncenseId::Needle);
    key(&mut app, KeyCode::F(1));
    assert_eq!(app.incense_menu.map(|m| m.sel), Some(0));
    mouse(&mut app, MouseEventKind::ScrollDown, 10, 10);
    assert_eq!(app.incense_menu.map(|m| m.sel), Some(1));
    mouse(&mut app, MouseEventKind::ScrollUp, 10, 10);
    assert_eq!(app.incense_menu.map(|m| m.sel), Some(0));
}

#[test]
pub(crate) fn clicks_on_nothing_do_nothing() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    render(&mut app);
    let turn = app.session.combat.as_ref().unwrap().combat.turn;
    click(&mut app, 0, 0);
    click(&mut app, W - 1, H - 1);
    assert_eq!(app.session.combat.as_ref().unwrap().combat.turn, turn);
}
