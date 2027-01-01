#[allow(unused_imports)]
use crate::{
    animation::*, common::*, events::*, events_more::*, fuzz::*, history::*, incense::*,
    keyboard::*, library_anim::*, menu_library::*, mouse::*, piles::*, pin::*, previews::*,
    quick_play::*, render::*, run_end::*, shop::*, tooltips::*,
};

// ---- the upgrade pop-up ---------------------------------------------------------

/// Animations on, the Smith's Anvil claimed from the spoils: two attacks upgrade.
pub(crate) fn after_the_anvil() -> App {
    let mut app = App::new(seed());
    app.set_anim_speed(AnimSpeed::Normal);
    app.session.run.offers.clear();
    app.session.run.rewards = Some(Rewards {
        gold: None,
        cards: None,
        extra_cards: None,
        then_cards: None,
        relic: Some(RelicId::SmithsAnvil),
        incense: None,
    });
    app.session.rewards_open = true;
    render(&mut app);
    app.cursor = app
        .session
        .entries()
        .iter()
        .position(|e| e.choice == Command::RewardRelic)
        .expect("the relic is on offer");
    key(&mut app, KeyCode::Enter);
    app
}

pub(crate) fn current(app: &App) -> gloam_middle::event::UpgradedCard {
    app.upgrade_pop
        .as_ref()
        .expect("a pop-up")
        .current()
        .unwrap()
}

pub(crate) fn name_of(c: gloam_core::card::CardRef) -> String {
    c.def().display_name()
}

/// Animations on, at a rest site, the first card picked for an upgrade.
pub(crate) fn after_a_rest_upgrade(speed: AnimSpeed) -> App {
    let mut app = at_a_rest_site();
    app.set_anim_speed(speed);
    ch(&mut app, '2');
    key(&mut app, KeyCode::Enter); // the picker
    key(&mut app, KeyCode::Enter); // the preview
    key(&mut app, KeyCode::Enter); // do it
    app
}

#[test]
pub(crate) fn the_anvil_pops_up_each_card_with_the_relic_then_flashes_then_shows_the_plus() {
    let mut app = after_the_anvil();
    assert!(app.upgrade_pop.is_some());
    let up = current(&app);
    assert_eq!(up.by, Some(RelicId::SmithsAnvil));
    // The claim's own float plays under the pop-up at the same time.
    assert!(app.anim.floaters().next().is_some());

    // 1. The card as it was, with who did it.
    let text = render(&mut app);
    assert!(text.contains("Smith's Anvil upgrades"), "{text}");
    assert!(text.contains(&name_of(up.before)), "{text}");
    assert!(!text.contains(&name_of(up.after)), "{text}");
    assert!(text.contains("1/2"), "{text}");

    // 2. The flash: still the old card, with glints around it.
    app.tick(SHOW_MS + FLASH_MS / 4);
    let text = render(&mut app);
    assert!(text.contains('✦'), "{text}");
    assert!(!text.contains(&name_of(up.after)), "{text}");

    // 3. The upgraded card.
    app.tick(FLASH_MS);
    let text = render(&mut app);
    assert!(text.contains(&name_of(up.after)), "{text}");
    assert!(text.contains("Smith's Anvil upgrades"), "{text}");
    assert!(!text.contains('✦'), "{text}");

    // Then the second card plays, and then it is gone.
    app.tick(CARD_MS);
    assert_eq!(app.upgrade_pop.as_ref().unwrap().position().0, 2);
    assert!(render(&mut app).contains("2/2"));
    app.tick(CARD_MS);
    assert!(app.upgrade_pop.is_none());
    assert!(!render(&mut app).contains("Smith's Anvil upgrades"));
}

#[test]
pub(crate) fn the_text_that_changed_is_marked_on_the_upgraded_card() {
    use ratatui::style::Modifier;
    let mut app = after_the_anvil();
    app.tick(SHOW_MS + FLASH_MS);
    let buf = render_buf(&mut app);
    let marked = buf
        .content()
        .iter()
        .filter(|c| c.modifier.contains(Modifier::UNDERLINED) && c.fg == theme::SELECT)
        .count();
    assert!(marked > 0, "an upgraded number is marked");
    let mut app = after_the_anvil();
    app.tick(SHOW_MS - 1);
    let buf = render_buf(&mut app);
    assert!(
        buf.content()
            .iter()
            .all(|c| !c.modifier.contains(Modifier::UNDERLINED)),
        "nothing is marked on the old card"
    );
}

#[test]
pub(crate) fn a_key_moves_to_the_next_card_and_escape_skips_them_all() {
    let mut app = after_the_anvil();
    let screen = app.session.screen();
    ch(&mut app, 'x');
    assert_eq!(app.upgrade_pop.as_ref().unwrap().position().0, 2);
    assert!(render(&mut app).contains("2/2"));
    ch(&mut app, 'x');
    assert!(app.upgrade_pop.is_none(), "the last card ends it");
    assert_eq!(app.session.screen(), screen, "the keys did nothing else");

    let mut app = after_the_anvil();
    key(&mut app, KeyCode::Esc);
    assert!(app.upgrade_pop.is_none());
    assert!(!render(&mut app).contains("upgrades"));
}

#[test]
pub(crate) fn a_click_skips_a_card_too() {
    let mut app = after_the_anvil();
    click(&mut app, 3, 3);
    assert_eq!(app.upgrade_pop.as_ref().unwrap().position().0, 2);
}

#[test]
pub(crate) fn a_rest_site_upgrade_shows_the_card_with_no_relic() {
    let mut app = after_a_rest_upgrade(AnimSpeed::Normal);
    let up = current(&app);
    assert_eq!(up.by, None);
    let text = render(&mut app);
    assert!(text.contains("Deal 6"), "{text}");
    assert!(!text.contains("upgrades"), "{text}");
    app.tick(SHOW_MS + FLASH_MS);
    let text = render(&mut app);
    assert!(text.contains("Deal 8"), "{text}");
    assert!(text.contains(&name_of(up.after)), "{text}");
    app.tick(CARD_MS);
    assert!(app.upgrade_pop.is_none());
    assert_eq!(app.session.screen(), Screen::Map, "the map carries on");
}

#[test]
pub(crate) fn fast_animations_play_the_card_in_half_the_time() {
    let mut app = after_a_rest_upgrade(AnimSpeed::Fast);
    app.tick(CARD_MS / 2 - 1);
    assert!(app.upgrade_pop.is_some());
    app.tick(1);
    assert!(app.upgrade_pop.is_none());
}

#[test]
pub(crate) fn input_does_not_reach_the_screen_under_the_pop_up() {
    let mut app = after_a_rest_upgrade(AnimSpeed::Normal);
    render(&mut app);
    assert_eq!(app.session.screen(), Screen::Map);
    let floor = app.session.run.position;
    // Enter would walk to the first room, and the mouse would click on it.
    key(&mut app, KeyCode::Enter);
    assert!(app.upgrade_pop.is_none(), "the press only skipped the card");
    assert_eq!(app.session.run.position, floor);
    assert_eq!(app.session.screen(), Screen::Map);

    // Moving the mouse and keys the pop-up takes go nowhere either.
    let mut app = after_a_rest_upgrade(AnimSpeed::Normal);
    mouse(&mut app, MouseEventKind::Moved, 10, 10);
    assert!(app.upgrade_pop.is_some());
    ch(&mut app, 'd'); // would open the deck
    assert_eq!(app.session.ui.viewer.open, None);
}

#[test]
pub(crate) fn quitting_still_works_while_the_pop_up_plays() {
    let mut app = after_a_rest_upgrade(AnimSpeed::Normal);
    app.handle_event(&Event::Key(KeyEvent::new(
        KeyCode::Char('c'),
        KeyModifiers::CONTROL,
    )));
    assert!(app.confirm_quit);
}

#[test]
pub(crate) fn with_animations_off_there_is_no_pop_up() {
    let mut app = after_a_rest_upgrade(AnimSpeed::Off);
    assert!(app.upgrade_pop.is_none());
    assert!(app.session.run.deck[0].upgraded, "it still happened");
    assert!(!render(&mut app).contains("any key"));
    let mut app = App::new(seed());
    app.session.run.offers.clear();
    assert!(app.upgrade_pop.is_none());
}

#[test]
pub(crate) fn a_fight_never_shows_it() {
    let mut app = animated_fight(&[gloam_core::enemy::EnemyKind::MireLeech]);
    for _ in 0..3 {
        ch(&mut app, '1');
        key(&mut app, KeyCode::Enter);
        app.tick(300);
        assert!(app.upgrade_pop.is_none());
        assert!(!render(&mut app).contains("any key"));
    }
    ch(&mut app, 'e');
    app.tick(2000);
    assert!(app.upgrade_pop.is_none());
}

#[test]
pub(crate) fn clicking_life_incense_on_the_map_burns_it_and_heals() {
    use gloam_core::incense::IncenseId;
    let mut app = App::new(seed());
    take_first_boon(&mut app);
    assert_eq!(app.session.screen(), Screen::Map);
    app.session.run.max_hp = 70;
    app.session.run.hp = 30;
    app.session.run.incense = [Some(IncenseId::Life), None, None];
    render(&mut app);
    click_hit(&mut app, Hit::Incense(0));
    let text = render(&mut app);
    assert!(app.incense_menu.is_some());
    assert!(text.contains("Burn") && text.contains("Discard"), "{text}");
    key(&mut app, KeyCode::Enter); // Burn, the first row
    assert!(app.incense_menu.is_none());
    assert_eq!(app.session.run.hp, 44);
    assert_eq!(app.session.run.incense, [None; 3]);
    assert!(app.session.notice.is_none());
}

#[test]
pub(crate) fn life_incense_at_full_hp_is_refused_with_a_notice_and_kept() {
    use gloam_core::incense::IncenseId;
    let mut app = App::new(seed());
    take_first_boon(&mut app);
    app.session.run.hp = app.session.run.max_hp;
    app.session.run.incense = [None, Some(IncenseId::Life), None];
    key(&mut app, KeyCode::F(2));
    assert!(app.incense_menu.is_some(), "F2 opens it outside a fight");
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.run.incense[1], Some(IncenseId::Life));
    let text = render(&mut app);
    assert!(text.contains("full HP"), "{text}");
}

#[test]
pub(crate) fn a_combat_only_incense_is_dim_outside_a_fight_and_cannot_be_burned() {
    use gloam_core::incense::IncenseId;
    let mut app = App::new(seed());
    take_first_boon(&mut app);
    app.session.run.hp = 1;
    app.session.run.incense = [Some(IncenseId::Stone), None, None];
    render(&mut app);
    let buf = render_buf(&mut app);
    let icon = gloam_tui::icons::incense(IncenseId::Stone).to_string();
    assert!(
        count_fg(&buf, &icon, gloam_tui::theme::DIM) >= 1,
        "dim outside a fight"
    );
    click_hit(&mut app, Hit::Incense(0));
    let text = render(&mut app);
    assert!(text.contains("Discard"), "{text}");
    let labels: Vec<String> = app.incense_rows(0).into_iter().map(|r| r.1).collect();
    assert_eq!(labels, ["Discard", "Back"]);
    key(&mut app, KeyCode::Char('b')); // Back
    assert_eq!(app.session.run.incense[0], Some(IncenseId::Stone));
    assert_eq!(app.session.run.hp, 1);
}

#[test]
pub(crate) fn clicking_the_player_plays_a_waiting_self_card_and_clicking_elsewhere_does_not() {
    use gloam_core::card::CardId;
    let mut app = confirm_fight(true, &[CardId::Shroud, CardId::Shroud]);
    // Nothing waits: a click on yourself is nothing new.
    click_hit(&mut app, Hit::Player);
    assert_eq!((hand_len(&app), confirming(&app)), (2, None));
    click_hit(&mut app, Hit::Card(0));
    assert_eq!(confirming(&app), Some(0));
    let text = render(&mut app);
    assert!(text.contains("click yourself"), "{text}");
    // The player is lit in the good colour while the card waits.
    let buf = render_buf(&mut app);
    assert!(
        (0..H)
            .flat_map(|y| (0..W).map(move |x| (x, y)))
            .any(|(x, y)| buf[(x, y)].fg == theme::GOOD && x < 40),
        "the player is highlighted"
    );
    click_hit(&mut app, Hit::Enemy(0));
    assert_eq!(
        (hand_len(&app), confirming(&app)),
        (2, Some(0)),
        "an enemy is not it"
    );
    click_hit(&mut app, Hit::Player);
    assert_eq!((hand_len(&app), confirming(&app)), (1, None));
    assert!(app.session.combat.as_ref().unwrap().combat.player.block > 0);
}

#[test]
pub(crate) fn an_attack_on_every_enemy_waits_shows_each_hit_and_any_enemy_click_plays_it() {
    use gloam_core::card::CardId;
    use gloam_core::status::Status;
    let mut app = confirm_fight(true, &[CardId::EmberRain]);
    {
        let c = app.session.combat.as_mut().unwrap().combat_mut();
        c.player.energy = 3;
        c.enemies[1].statuses.add(Status::Vulnerable, 2);
    }
    click_hit(&mut app, Hit::Card(0));
    assert_eq!(confirming(&app), Some(0));
    // (The lifted card covers the first enemy's line; the middle test checks its 3x3.)
    let text = render(&mut app);
    assert!(text.contains("Takes 4x3"), "{text}");
    assert!(text.contains("every enemy"), "{text}");
    let n = app.session.combat.as_ref().unwrap().combat.enemies.len();
    // Clicking yourself is not for this card; any enemy is.
    click_hit(&mut app, Hit::Player);
    assert_eq!(confirming(&app), Some(0));
    click_hit(&mut app, Hit::Enemy(n - 1));
    assert_eq!(confirming(&app), None);
    let c = &app.session.combat.as_ref().unwrap().combat;
    assert!(c.hand.is_empty());
    assert!(
        c.enemies.iter().all(|e| e.hp < e.max_hp),
        "all of them were hit"
    );
}

#[test]
pub(crate) fn an_attack_on_every_enemy_plays_at_once_with_the_option_off_and_cancel_keeps_it() {
    use gloam_core::card::CardId;
    let mut app = confirm_fight(false, &[CardId::EmberRain]);
    app.session
        .combat
        .as_mut()
        .unwrap()
        .combat_mut()
        .player
        .energy = 3;
    click_hit(&mut app, Hit::Card(0));
    assert_eq!((hand_len(&app), confirming(&app)), (0, None));
    let mut app = confirm_fight(true, &[CardId::EmberRain]);
    app.session
        .combat
        .as_mut()
        .unwrap()
        .combat_mut()
        .player
        .energy = 3;
    click_hit(&mut app, Hit::Card(0));
    assert_eq!(confirming(&app), Some(0));
    render(&mut app);
    click_hit(&mut app, Hit::Cancel);
    assert_eq!((hand_len(&app), confirming(&app)), (1, None));
}

#[test]
pub(crate) fn a_dead_enemy_is_not_lit_or_clickable_while_an_attack_on_all_waits() {
    use gloam_core::card::CardId;
    let mut app = confirm_fight(true, &[CardId::EmberRain]);
    {
        let c = app.session.combat.as_mut().unwrap().combat_mut();
        c.player.energy = 3;
        c.enemies[0].hp = 0;
    }
    render(&mut app);
    click_hit(&mut app, Hit::Card(0));
    let text = render(&mut app);
    assert_eq!(text.matches("Takes ").count(), 1, "{text}");
    let ui = app.session.combat.as_ref().unwrap();
    assert!(!ui.confirm_hits_enemy(0) && ui.confirm_hits_enemy(1));
    assert!(!app.hits.iter().any(|h| h.hit == Hit::Enemy(0)));
}

#[test]
pub(crate) fn debt_shows_its_icon_and_explains_itself_on_hover() {
    use gloam_core::status::Status;
    let mut app = App::new(seed());
    into_fight(&mut app);
    app.session
        .combat
        .as_mut()
        .unwrap()
        .combat
        .player
        .statuses
        .add(Status::Debt, 12);
    let glyph = gloam_tui::icons::status_glyphs(Status::Debt);
    let text = render(&mut app);
    assert!(text.contains(&glyph) && text.contains("12"), "{text}");
    hover(&mut app, Hit::Player);
    app.tick(700);
    let text = render(&mut app);
    assert!(
        text.contains("Debt") && text.contains("You owe 12 gold"),
        "{text}"
    );
}

#[test]
pub(crate) fn debt_is_paid_from_the_spoils_and_the_spoils_screen_says_so() {
    use gloam_core::status::Status;
    let mut app = App::new(seed());
    into_fight(&mut app);
    app.session
        .combat
        .as_mut()
        .unwrap()
        .combat
        .player
        .statuses
        .add(Status::Debt, 5);
    let purse = app.session.run.gold;
    win_the_fight(&mut app);
    assert_eq!(app.session.screen(), Screen::Rewards);
    let text = render(&mut app);
    assert!(text.contains("Debt paid: 5 from the spoils."), "{text}");
    assert_eq!(app.session.run.gold, purse, "the purse is untouched");
}

#[test]
pub(crate) fn debt_beyond_the_spoils_comes_out_of_the_purse_and_the_rest_is_forgiven() {
    use gloam_core::status::Status;
    let mut app = App::new(seed());
    into_fight(&mut app);
    app.session
        .combat
        .as_mut()
        .unwrap()
        .combat
        .player
        .statuses
        .add(Status::Debt, 1000);
    app.session.run.gold = 30;
    win_the_fight(&mut app);
    let text = render(&mut app);
    assert!(text.contains("from your purse"), "{text}");
    assert!(text.contains("forgiven"), "{text}");
    assert_eq!(app.session.run.gold, 0, "never below 0");
}

#[test]
pub(crate) fn debt_in_a_lost_fight_is_not_paid_and_says_nothing() {
    use gloam_core::status::Status;
    let mut app = App::new(seed());
    into_fight(&mut app);
    {
        let c = app.session.combat.as_mut().unwrap().combat_mut();
        c.player.statuses.add(Status::Debt, 50);
        c.phase = Phase::Lost;
    }
    let purse = app.session.run.gold;
    key(&mut app, KeyCode::Enter);
    let text = render(&mut app);
    assert!(!text.contains("Debt paid"), "{text}");
    assert_eq!(app.session.run.gold, purse);
    assert_eq!(app.session.debt_paid, None);
}
