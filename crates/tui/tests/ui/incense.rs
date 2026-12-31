#[allow(unused_imports)]
use crate::{
    animation::*, common::*, events::*, events_more::*, fuzz::*, history::*, keyboard::*,
    library_anim::*, menu_library::*, mouse::*, piles::*, pin::*, previews::*, quick_play::*,
    render::*, run_end::*, shop::*, tooltips::*, upgrade_popup::*,
};

// ---- incense ----------------------------------------------------------

#[test]
pub(crate) fn the_top_bar_has_three_empty_incense_slots_and_the_seed_sits_under_the_version() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    let text = render(&mut app);
    let mut rows = text.lines();
    let bar = rows.next().unwrap();
    assert!(bar.contains("◌ ◌ ◌"), "{bar}");
    assert!(!bar.contains("Seed"), "the seed has left the bar: {bar}");
    // The seed is two rows down at the right, under the version.
    let seed_row = text.lines().nth(2).unwrap();
    assert!(
        seed_row.trim_end().ends_with(&seed().to_string()),
        "{seed_row}"
    );
}

#[test]
pub(crate) fn a_held_incense_shows_its_icon_and_a_free_slot_stays_dashed() {
    use gloam_core::incense::IncenseId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    app.session.combat.as_mut().unwrap().combat.incense[1] = Some(IncenseId::Needle);
    let text = render(&mut app);
    let bar = text.lines().next().unwrap();
    assert!(
        bar.contains(gloam_tui::icons::incense(IncenseId::Needle)),
        "{bar}"
    );
    assert_eq!(bar.matches('◌').count(), 2, "{bar}");
}

#[test]
pub(crate) fn clicking_an_incense_opens_its_menu_and_burning_it_uses_it_up() {
    use gloam_core::incense::IncenseId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    app.session.combat.as_mut().unwrap().combat.incense[0] = Some(IncenseId::Stone);
    render(&mut app);
    click_hit(&mut app, Hit::Incense(0));
    assert!(app.incense_menu.is_some());
    let text = render(&mut app);
    assert!(text.contains("Stone Incense") && text.contains("Burn: gain 14 Block."));
    assert!(text.contains("Burn") && text.contains("Discard") && text.contains("Back"));
    // Burn is the first row.
    key(&mut app, KeyCode::Enter);
    assert!(app.incense_menu.is_none());
    let ui = app.session.combat.as_ref().unwrap();
    assert_eq!(ui.combat.player.block, 14);
    assert_eq!(ui.combat.incense[0], None);
    assert!(
        render(&mut app)
            .lines()
            .next()
            .unwrap()
            .matches('◌')
            .count()
            == 3
    );
}

#[test]
pub(crate) fn throwing_an_incense_asks_for_a_target_first() {
    use gloam_core::incense::IncenseId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    app.session.combat.as_mut().unwrap().combat.incense[2] = Some(IncenseId::Needle);
    let hp = app.session.combat.as_ref().unwrap().combat.enemies[0].hp;
    key(&mut app, KeyCode::F(3));
    assert!(app.incense_menu.is_some());
    let rows: Vec<String> = app
        .incense_rows(2)
        .into_iter()
        .map(|(_, label, _)| label)
        .collect();
    assert_eq!(rows, vec!["Throw", "Discard", "Back"]);
    key(&mut app, KeyCode::Enter);
    let ui = app.session.combat.as_ref().unwrap();
    assert_eq!(ui.targeting.map(|t| t.incense), Some(Some(2)));
    assert_eq!(ui.combat.enemies[0].hp, hp, "nothing is spent until aimed");
    assert!(render(&mut app).contains("THROWING"));
    key(&mut app, KeyCode::Enter);
    let ui = app.session.combat.as_ref().unwrap();
    assert!(ui.targeting.is_none());
    assert_eq!(ui.combat.incense[2], None);
    assert!(ui.combat.enemies[0].hp < hp || ui.combat.is_over());
}

#[test]
pub(crate) fn escape_stops_aiming_an_incense_and_keeps_it() {
    use gloam_core::incense::IncenseId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    app.session.combat.as_mut().unwrap().combat.incense[0] = Some(IncenseId::Needle);
    key(&mut app, KeyCode::F(1));
    key(&mut app, KeyCode::Enter);
    assert!(app.session.combat.as_ref().unwrap().targeting.is_some());
    key(&mut app, KeyCode::Esc);
    let ui = app.session.combat.as_ref().unwrap();
    assert!(ui.targeting.is_none());
    assert_eq!(ui.combat.incense[0], Some(IncenseId::Needle));
}

#[test]
pub(crate) fn each_incense_has_its_own_icon_color_and_none_is_the_names() {
    use gloam_core::incense::IncenseId;
    let mut seen = Vec::new();
    for id in IncenseId::ALL {
        let color = theme::incense_color(id);
        assert!(!seen.contains(&color), "{id:?} shares a color");
        assert_ne!(color, theme::INCENSE);
        seen.push(color);
    }
    assert_ne!(theme::INCENSE, theme::ACCENT, "not a relic's color");
}

#[test]
pub(crate) fn a_reward_incense_has_a_colored_icon_and_a_name_in_the_incense_color() {
    use gloam_core::incense::IncenseId;
    use gloam_middle::command::Command;
    let mut app = App::new(seed());
    into_fight(&mut app);
    win_the_fight(&mut app);
    app.session.run.rewards.as_mut().unwrap().incense = Some(IncenseId::Venom);
    // Park the cursor elsewhere so the incense row is not highlighted.
    app.cursor = 0;
    let text = render(&mut app);
    let (x, y) = text
        .lines()
        .enumerate()
        .find_map(|(y, l)| {
            l.find(gloam_tui::icons::incense(IncenseId::Venom))
                .map(|b| (l[..b].chars().count() as u16, y as u16))
        })
        .unwrap();
    let at = app
        .session
        .entries()
        .iter()
        .position(|e| e.choice == Command::RewardIncense)
        .unwrap();
    assert_ne!(app.cursor, at);
    assert_eq!(
        fg_at(&mut app, x, y),
        theme::incense_color(IncenseId::Venom)
    );
    assert_eq!(fg_at(&mut app, x + 2, y), theme::INCENSE);
}

#[test]
pub(crate) fn an_empty_slot_has_no_menu() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    key(&mut app, KeyCode::F(1));
    assert!(app.incense_menu.is_none());
}

#[test]
pub(crate) fn discarding_in_a_fight_goes_through_the_fight() {
    use gloam_core::incense::IncenseId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    app.session.combat.as_mut().unwrap().combat.incense[1] = Some(IncenseId::Venom);
    key(&mut app, KeyCode::F(2));
    key(&mut app, KeyCode::Char('d'));
    assert!(app.incense_menu.is_none());
    assert_eq!(app.session.combat.as_ref().unwrap().combat.incense[1], None);
}

#[test]
pub(crate) fn between_fights_an_incense_can_only_be_discarded() {
    use gloam_core::incense::IncenseId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    win_the_fight(&mut app);
    key(&mut app, KeyCode::Esc);
    app.session.run.gain_incense(IncenseId::Stone).unwrap();
    // The map, no fight: Burn is not on offer.
    assert!(app.session.combat.is_none());
    let rows: Vec<String> = app
        .incense_rows(0)
        .into_iter()
        .map(|(_, label, _)| label)
        .collect();
    assert_eq!(rows, vec!["Discard", "Back"]);
    key(&mut app, KeyCode::F(1));
    assert!(app.incense_menu.is_some());
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.run.incense[0], None);
}

#[test]
pub(crate) fn a_dropped_incense_is_a_reward_and_needs_a_free_slot() {
    use gloam_core::incense::IncenseId;
    use gloam_middle::command::Command;
    let mut app = App::new(seed());
    into_fight(&mut app);
    win_the_fight(&mut app);
    for id in [IncenseId::Stone, IncenseId::Life, IncenseId::Hex] {
        app.session.run.gain_incense(id).unwrap();
    }
    app.session.run.rewards.as_mut().unwrap().incense = Some(IncenseId::Venom);
    let text = render(&mut app);
    assert!(text.contains("Venom Incense"), "{text}");
    assert!(text.contains("Your incense is full"), "{text}");
    let at = app
        .session
        .entries()
        .iter()
        .position(|e| e.choice == Command::RewardIncense)
        .unwrap();
    app.cursor = at;
    key(&mut app, KeyCode::Enter);
    assert!(
        app.session
            .notice
            .as_deref()
            .unwrap()
            .contains("incense is full")
    );
    assert_eq!(
        app.session.run.rewards.as_ref().unwrap().incense,
        Some(IncenseId::Venom)
    );
    // Discard one (the first slot), then take it.
    app.session.run.discard_incense(0).unwrap();
    assert_eq!(app.session.screen(), Screen::Rewards);
    app.cursor = app
        .session
        .entries()
        .iter()
        .position(|e| e.choice == Command::RewardIncense)
        .unwrap();
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.run.incense[0], Some(IncenseId::Venom));
}

#[test]
pub(crate) fn rewards_have_no_separate_skip_button() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    win_the_fight(&mut app);
    let text = render(&mut app);
    assert!(!text.contains("Skip"), "{text}");
    assert!(text.contains("Continue to the map"), "{text}");
}

#[test]
pub(crate) fn the_rewards_hint_is_clickable() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    win_the_fight(&mut app);
    key(&mut app, KeyCode::Esc);
    render(&mut app);
    click_hit(&mut app, Hit::Rewards);
    assert_eq!(app.session.screen(), Screen::Rewards);
}

#[test]
pub(crate) fn continuing_is_also_a_menu_entry_and_a_click() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    win_the_fight(&mut app);
    let text = render(&mut app);
    assert!(text.contains("Continue to the map"), "{text}");
    let last = app.session.entries().len() - 1;
    click_hit(&mut app, Hit::Choice(last));
    assert_eq!(app.session.screen(), Screen::Map);
    assert!(app.session.run.rewards.is_some());
}

#[test]
pub(crate) fn entering_the_next_room_forfeits_what_you_skipped() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    win_the_fight(&mut app);
    key(&mut app, KeyCode::Esc);
    assert!(app.session.run.rewards.is_some());
    key(&mut app, KeyCode::Enter); // next node
    assert!(app.session.run.rewards.is_none());
    // Back out of that fight's screen: 'r' has nothing to reopen.
    assert_ne!(app.session.screen(), Screen::Rewards);
    assert!(!app.session.rewards_open);
}

#[test]
pub(crate) fn claiming_everything_returns_to_the_map_by_itself() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    win_the_fight(&mut app);
    app.session.run.claim_gold().unwrap();
    app.session.run.skip_cards().unwrap();
    // Nothing is left, so even with the screen "open" we land on the map.
    key(&mut app, KeyCode::Down);
    assert_eq!(app.session.screen(), Screen::Map);
    let text = render(&mut app);
    assert!(!text.contains("Unclaimed rewards"), "{text}");
}
