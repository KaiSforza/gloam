#[allow(unused_imports)]
use crate::{
    animation::*, common::*, events::*, events_more::*, fuzz::*, history::*, incense::*,
    keyboard::*, library_anim::*, menu_library::*, mouse::*, piles::*, pin::*, previews::*,
    quick_play::*, render::*, run_end::*, shop::*, upgrade_popup::*,
};

// ---- upgrades and card tooltips -------------------------------------------

/// A run standing at a rest site.
pub(crate) fn at_a_rest_site() -> App {
    let mut app = App::new(seed());
    app.session.run.offers.clear();
    app.session.run.room = Some(gloam_core::run::Room::Rest);
    assert_eq!(app.session.screen(), Screen::Rest);
    app
}

#[test]
pub(crate) fn rest_sites_offer_an_upgrade() {
    let mut app = at_a_rest_site();
    let text = render(&mut app);
    for want in ["Rest", "Upgrade a card", "Leave"] {
        assert!(text.contains(want), "{want} missing\n{text}");
    }
    let titles: Vec<String> = app
        .session
        .entries()
        .into_iter()
        .map(|e| e.full_title(&gloam_tui::icons::entry_icon))
        .collect();
    assert_eq!(
        titles,
        vec!["\u{f004} Rest", "\u{f062} Upgrade a card", "Leave"]
    );
}

#[test]
pub(crate) fn upgrading_a_card_at_a_rest_site() {
    let mut app = at_a_rest_site();
    let hp = app.session.run.hp;
    app.session.run.hp = hp - 10;
    ch(&mut app, '2'); // Upgrade a card
    key(&mut app, KeyCode::Enter);
    let text = render(&mut app);
    assert!(text.contains("Upgrade which card?"), "{text}");
    // The deck is shown as cards.
    assert!(text.contains("╭ Cut ") && text.contains("Deal 6"), "{text}");
    // Picking one shows it beside what it becomes, and nothing happens yet.
    key(&mut app, KeyCode::Enter);
    assert!(app.session.run.deck.iter().all(|c| !c.upgraded));
    let text = render(&mut app);
    assert!(text.contains("Deal 6") && text.contains("Deal 8"), "{text}");
    assert!(
        text.contains("Upgrade ") && text.contains("Back (Esc)"),
        "{text}"
    );
    assert!(text.contains("╭ Cut+ ") && text.contains("▶"), "{text}");
    // Enter again upgrades it.
    key(&mut app, KeyCode::Enter);
    assert_eq!(
        app.session.run.deck.iter().filter(|c| c.upgraded).count(),
        1
    );
    assert!(app.session.run.deck[0].upgraded);
    assert_eq!(
        app.session.run.hp,
        hp - 10,
        "upgrading is instead of resting"
    );
    assert_eq!(app.session.screen(), Screen::Map);
}

#[test]
pub(crate) fn you_rest_by_the_fire_in_your_resting_pose() {
    use gloam_tui::art::Pose;
    let mut app = at_a_rest_site();
    let screen = render(&mut app);
    let frame = gloam_tui::art::frame(app.session.run.character, Pose::Resting);
    let row = frame
        .art
        .iter()
        .find(|r| r.contains('─') && !r.contains('╭'))
        .map(|r| r.trim())
        .expect("the resting pose has its eyes shut");
    assert!(screen.contains(row), "no {row:?} on the screen:\n{screen}");
    // The standing pose is not there.
    let standing = gloam_tui::art::character(app.session.run.character)[4].trim();
    assert!(!screen.contains(standing), "{standing:?}");
}

#[test]
pub(crate) fn upgrade_picker_can_be_backed_out_of() {
    let mut app = at_a_rest_site();
    ch(&mut app, '2');
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Esc);
    assert_eq!(app.session.screen(), Screen::Rest);
    assert!(app.session.run.deck.iter().all(|c| !c.upgraded));
}

#[test]
pub(crate) fn upgraded_cards_are_greyed_out_in_the_upgrade_picker() {
    let mut app = at_a_rest_site();
    app.session.run.deck[0].upgraded = true;
    ch(&mut app, '2');
    key(&mut app, KeyCode::Enter);
    let entries = app.session.entries();
    assert!(!entries[0].enabled && entries[0].title.contains("Cut+"));
    assert!(entries[0].detail.contains("Already upgraded"));
    assert!(entries[1].enabled);
    // Choosing the disabled one does nothing.
    app.session.run.hp -= 1;
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Rest);
    assert!(app.session.notice.is_some());
}

#[test]
pub(crate) fn the_selected_hand_card_gets_a_tooltip_after_a_pause() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, &[gloam_core::card::CardId::Sting]);
    ch(&mut app, '1');
    let text = render(&mut app);
    assert!(!text.contains("25% less attack damage"), "not yet\n{text}");
    app.tick(500);
    assert!(!render(&mut app).contains("25% less attack damage"));
    app.tick(200);
    let text = render(&mut app);
    assert!(text.contains("25% less attack damage"), "Weak\n{text}");
    assert!(
        text.contains("Upgrade:") && text.contains("Apply 2 Weak"),
        "{text}"
    );
}

/// Where the card explanation starts: the (column, row) of its "Upgrade:" line.
pub(crate) fn tip_corner(text: &str) -> (usize, usize) {
    text.lines()
        .enumerate()
        .find_map(|(y, l)| l.find("Upgrade:").map(|b| (l[..b].chars().count(), y)))
        .expect("an explanation on screen")
}

#[test]
pub(crate) fn the_hand_card_explanation_is_beside_the_lifted_card() {
    use gloam_core::card::CardId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, &[CardId::Sting; 10]);
    app.session.combat.as_mut().unwrap().select(4);
    ch(&mut app, '5');
    render(&mut app);
    let card = app
        .hits
        .iter()
        .find(|h| h.hit == Hit::Card(4))
        .unwrap()
        .rect;
    app.tick(1000);
    let text = render(&mut app);
    let (x, y) = tip_corner(&text);
    let (x, y) = (x as u16, y as u16);
    assert!(
        x >= card.right() || x + 8 <= card.x,
        "beside, not over: {card:?} at {x}"
    );
    assert!(
        y >= card.y.saturating_sub(1),
        "not above the card: {card:?} at {y}"
    );
}

#[test]
pub(crate) fn a_shop_card_explanation_is_beside_it() {
    use gloam_middle::command::Command;
    let mut app = at_a_shop();
    let at = entry_index(&app, Command::BuyCard(1));
    look_at(&mut app, at);
    let text = render(&mut app);
    let (x, y) = tip_corner(&text);
    let (x, y) = (x as u16, y as u16);
    let card = app
        .hits
        .iter()
        .find(|h| h.hit == Hit::Choice(at))
        .unwrap()
        .rect;
    assert!(
        x >= card.right() || x + 8 <= card.x,
        "beside: {card:?} at {x}"
    );
    assert!(y < card.bottom(), "not below the card: {card:?} at {y}");
}

pub(crate) fn hover_card(app: &mut App, i: usize) {
    render(app);
    let (x, y) = center_of(app, Hit::Card(i));
    mouse(app, MouseEventKind::Moved, x, y);
}

#[test]
pub(crate) fn the_tooltip_follows_keys_and_mouse_each_after_its_own_pause() {
    use gloam_core::card::CardId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, &[CardId::Sting, CardId::Slink, CardId::Miasma]);
    ch(&mut app, '1');
    app.tick(700);
    let text = render(&mut app);
    assert!(
        text.contains("25% less attack damage") && !text.contains("Stays in your hand"),
        "{text}"
    );
    key(&mut app, KeyCode::Right);
    let text = render(&mut app);
    assert!(
        !text.contains("Stays in your hand") && !text.contains("25% less attack damage"),
        "moving starts the wait again\n{text}"
    );
    app.tick(700);
    let text = render(&mut app);
    assert!(text.contains("Stays in your hand"), "{text}");
    assert!(!text.contains("25% less attack damage"), "{text}");
    hover_card(&mut app, 2);
    assert!(!render(&mut app).contains("rest of the fight"), "not yet");
    app.tick(700);
    let text = render(&mut app);
    assert!(text.contains("rest of the fight"), "Power\n{text}");
    assert!(!text.contains("Stays in your hand"), "{text}");
}

#[test]
pub(crate) fn moving_the_mouse_off_the_cards_dismisses_the_tooltip() {
    use gloam_core::card::CardId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, &[CardId::Sting, CardId::Slink]);
    hover_card(&mut app, 0);
    app.tick(700);
    assert!(render(&mut app).contains("25% less attack damage"));
    mouse(&mut app, MouseEventKind::Moved, 3, 3);
    let text = render(&mut app);
    assert!(!text.contains("25% less attack damage"), "{text}");
    app.tick(5000);
    assert!(!render(&mut app).contains("25% less attack damage"));
    hover_card(&mut app, 0);
    assert!(!render(&mut app).contains("25% less attack damage"));
    app.tick(700);
    assert!(render(&mut app).contains("25% less attack damage"));
}

#[test]
pub(crate) fn resting_on_one_card_counts_even_if_the_mouse_jiggles() {
    use gloam_core::card::CardId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, &[CardId::Sting, CardId::Slink]);
    hover_card(&mut app, 0);
    app.tick(400);
    let (x, y) = center_of(&app, Hit::Card(0));
    mouse(&mut app, MouseEventKind::Moved, x + 1, y);
    app.tick(250);
    assert!(render(&mut app).contains("25% less attack damage"));
}

#[test]
pub(crate) fn going_from_one_card_to_another_restarts_the_wait() {
    use gloam_core::card::CardId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, &[CardId::Sting, CardId::Slink]);
    hover_card(&mut app, 0);
    app.tick(500);
    hover_card(&mut app, 1);
    app.tick(500);
    let text = render(&mut app);
    assert!(!text.contains("Stays in your hand"), "{text}");
    app.tick(200);
    assert!(render(&mut app).contains("Stays in your hand"));
}

#[test]
pub(crate) fn no_tooltip_while_aiming_so_the_enemies_stay_visible() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, &[gloam_core::card::CardId::Sting]);
    ch(&mut app, '1');
    app.tick(700);
    assert!(render(&mut app).contains("25% less attack damage"));
    key(&mut app, KeyCode::Enter);
    assert!(app.session.combat.as_ref().unwrap().targeting.is_some());
    app.tick(700);
    let text = render(&mut app);
    assert!(!text.contains("25% less attack damage"), "{text}");
}

#[test]
pub(crate) fn upgraded_cards_in_hand_show_their_upgrade() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, &[gloam_core::card::CardId::Cut]);
    app.session.combat.as_mut().unwrap().combat.hand[0].upgraded = true;
    app.session.combat.as_mut().unwrap().combat.enemies[0].hp = 40;
    let text = render(&mut app);
    assert!(text.contains("Cut+") && text.contains("Deal 8"), "{text}");
    ch(&mut app, '1');
    app.tick(700);
    let text = render(&mut app);
    assert!(text.contains("Upgraded"), "the tooltip says so\n{text}");
    let enemy_hp = app.session.combat.as_ref().unwrap().combat.enemies[0].hp;
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Enter);
    assert_eq!(
        app.session.combat.as_ref().unwrap().combat.enemies[0].hp,
        enemy_hp - 8
    );
}

#[test]
pub(crate) fn the_card_rewards_explain_the_card_you_look_at_after_a_pause() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    win_the_fight(&mut app);
    assert_eq!(app.session.screen(), Screen::Rewards);
    app.tick(2000);
    let text = render(&mut app);
    assert!(!text.contains("Upgrade"), "{text}");
    key(&mut app, KeyCode::Down); // the way to the cards
    key(&mut app, KeyCode::Enter);
    assert!(!render(&mut app).contains("Upgrade"), "not yet");
    app.tick(700);
    let text = render(&mut app);
    assert!(text.contains("Upgrade"), "{text}");
}

#[test]
pub(crate) fn u_shows_the_deck_upgraded_and_back() {
    let mut app = App::new(seed());
    key(&mut app, KeyCode::Enter);
    ch(&mut app, 'd');
    let text = render(&mut app);
    assert!(!text.contains("Cut+") && text.contains("Deal 6"), "{text}");
    ch(&mut app, 'u');
    assert!(app.session.ui.viewer.upgrades);
    assert_eq!(
        app.session.ui.viewer.open,
        Some(Overlay::Deck),
        "u does not close it"
    );
    let text = render(&mut app);
    assert!(text.contains("Cut+") && text.contains("Deal 8"), "{text}");
    assert!(text.contains("showing every card upgraded"), "{text}");
    ch(&mut app, 'u');
    let text = render(&mut app);
    assert!(!text.contains("Cut+"), "{text}");
}

#[test]
pub(crate) fn the_deck_lists_real_upgrades_separately() {
    let mut app = App::new(seed());
    app.session.run.offers.clear();
    app.session.run.deck[0].upgraded = true; // one of the five Cuts
    ch(&mut app, 'd');
    let text = render(&mut app);
    assert!(text.contains("Cut+"), "{text}");
    assert!(!text.contains('×'), "{text}");
}

#[test]
pub(crate) fn the_upgrade_preview_resets_when_the_viewer_reopens() {
    let mut app = App::new(seed());
    key(&mut app, KeyCode::Enter);
    ch(&mut app, 'd');
    ch(&mut app, 'u');
    key(&mut app, KeyCode::Esc);
    ch(&mut app, 'd');
    assert!(!app.session.ui.viewer.upgrades);
}

#[test]
pub(crate) fn u_shows_the_library_upgraded() {
    let mut app = App::main_menu(seed());
    ch(&mut app, '3');
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Library);
    let text = render(&mut app);
    assert!(text.contains("Deal 6") && !text.contains("Cut+"), "{text}");
    assert!(text.contains("u: show upgraded cards"), "{text}");
    ch(&mut app, 'u');
    assert!(app.session.ui.library.upgraded);
    let text = render(&mut app);
    assert!(text.contains("Cut+") && text.contains("Deal 8"), "{text}");
    assert!(text.contains("u: showing upgraded cards"), "{text}");
    // The panel for the selected card explains keywords.
    key(&mut app, KeyCode::Right);
    key(&mut app, KeyCode::Right);
    key(&mut app, KeyCode::Right); // Sting
    let text = render(&mut app);
    assert!(text.contains("25% less attack damage"), "{text}");
    assert!(text.contains("Upgraded"), "{text}");
    // It survives changing tabs and back.
    ch(&mut app, '2');
    ch(&mut app, '1');
    assert!(app.session.ui.library.upgraded);
}

#[test]
pub(crate) fn the_library_panel_follows_the_selected_card() {
    let mut app = App::main_menu(seed());
    ch(&mut app, '3');
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Library);
    let text = render(&mut app);
    assert!(
        text.contains("Upgrade:") && text.contains("Deal 8 damage."),
        "{text}"
    );
    for _ in 0..3 {
        key(&mut app, KeyCode::Right);
    }
    let text = render(&mut app);
    assert!(text.contains("Apply 2 Weak"), "Sting's upgrade\n{text}");
}

// ---- relics ---------------------------------------------------------------

#[test]
pub(crate) fn the_library_lists_every_relic_including_ancient_relics() {
    use gloam_core::relic::RelicId;
    let mut app = App::main_menu(seed());
    ch(&mut app, '3');
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Library);
    ch(&mut app, '2');
    let text = render(&mut app);
    assert!(
        text.contains(&format!("Relics ({})", RelicId::ALL.len())),
        "{text}"
    );
    for (i, r) in RelicId::ALL.iter().enumerate() {
        app.session.ui.library.cursor = i;
        let text = render(&mut app);
        assert!(text.contains(r.name()), "{} missing\n{text}", r.name());
    }
    assert!(text.contains("Ancient"), "{text}");
    // The last one is far down the list and still on screen when it is picked.
    app.session.ui.library.cursor = RelicId::ALL.len() - 1;
    let text = render(&mut app);
    assert!(text.contains("> "), "{text}");
}

#[test]
pub(crate) fn the_chalice_disables_resting_at_a_rest_site() {
    let mut app = at_a_rest_site();
    app.session
        .run
        .gain_relic(gloam_core::relic::RelicId::ChaliceOfRot);
    let entries = app.session.entries();
    assert!(!entries[0].enabled, "Rest is off");
    assert!(entries[0].detail.contains("Chalice"));
    assert!(entries[1].enabled, "upgrading is still fine");
    let text = render(&mut app);
    assert!(text.contains("forbids healing"), "{text}");
}

#[test]
pub(crate) fn relic_effects_show_up_in_the_combat_log() {
    use gloam_core::relic::RelicId;
    let mut app = App::new(seed());
    app.session.run.offers.clear();
    app.session.run.gain_relic(RelicId::BloodiedBanner);
    let first = app.session.run.available_nodes()[0];
    app.session.run.enter_node(first).unwrap();
    // The first fight starts with the Banner's Strength.
    key(&mut app, KeyCode::Char('x')); // let the app sync
    let ui = app.session.combat.as_ref().expect("in a fight");
    assert_eq!(
        ui.combat
            .player
            .statuses
            .get(gloam_core::status::Status::Strength),
        3
    );
}

// ---- new enemies ---------------------------------------------------------

/// A fight against exactly these enemies.
pub(crate) fn fight_against(enemies: &[gloam_core::enemy::EnemyKind]) -> App {
    use gloam_core::card::haunter_starter_deck;
    use gloam_core::combat::Combat;
    use gloam_core::encounter::EncounterId;
    use gloam_core::rewards::RoomKind;
    let mut app = App::new(seed());
    app.session.run.offers.clear();
    let combat = Combat::new(seed(), 0, &haunter_starter_deck(), 70, 70, enemies);
    app.session.combat = Some(gloam_middle::combat_session::CombatSession::new(
        combat,
        RoomKind::Normal,
        EncounterId::LeechPair,
    ));
    app
}

#[test]
pub(crate) fn burn_shows_as_an_unplayable_status_card_and_refuses_to_play() {
    use gloam_core::card::CardId;
    use gloam_core::enemy::EnemyKind;
    let mut app = fight_against(&[EnemyKind::CinderMoth]);
    set_hand(&mut app, &[CardId::Burn]);
    let text = render(&mut app);
    assert!(
        text.contains("Burn") && text.contains("Unplayable"),
        "{text}"
    );
    assert!(text.contains("Status"), "{text}");
    // The text wraps at 12 columns, so "Take 2" and "damage." are on separate lines.
    assert!(
        text.contains("Take 2") && text.contains("damage."),
        "{text}"
    );
    key(&mut app, KeyCode::Enter);
    let ui = app.session.combat.as_ref().unwrap();
    assert_eq!(ui.combat.hand.len(), 1, "it stays in hand");
    assert!(ui.targeting.is_none());
}

#[test]
pub(crate) fn new_intents_have_labels() {
    use gloam_core::enemy::EnemyKind;
    let mut app = fight_against(&[
        EnemyKind::GutterRat,
        EnemyKind::MotherMire,
        EnemyKind::LanternToad,
    ]);
    {
        let c = &mut app.session.combat.as_mut().unwrap().combat;
        c.enemies[0].intent = gloam_core::enemy::gutter_rat::STEAL_MOVE;
        c.enemies[1].intent = gloam_core::enemy::mother_mire::SUMMON;
        c.enemies[2].intent = gloam_core::enemy::lantern_toad::CROAK;
    }
    let text = render(&mut app);
    use gloam_tui::icons::{INTENT_ATTACK, INTENT_BLOCK, INTENT_BUFF, INTENT_DEBUFF};
    // The intents are icons only: no move names, no words.
    for icon in [INTENT_ATTACK, INTENT_BLOCK, INTENT_BUFF, INTENT_DEBUFF] {
        assert!(text.contains(icon), "{icon} missing\n{text}");
    }
    for word in ["Steal", "Summon", "Buff", "Croak", "Debuff"] {
        assert!(!text.contains(word), "{word} should not be shown\n{text}");
    }
}

#[test]
pub(crate) fn a_dying_cluster_is_replaced_on_screen_and_logged() {
    use gloam_core::card::CardId;
    use gloam_core::enemy::EnemyKind;
    let mut app = fight_against(&[EnemyKind::SporeCluster, EnemyKind::MireLeech]);
    app.session.combat.as_mut().unwrap().combat.enemies[0].hp = 1;
    set_hand(&mut app, &[CardId::Cut]);
    key(&mut app, KeyCode::Enter); // aim
    key(&mut app, KeyCode::Enter); // at the first enemy
    let text = render(&mut app);
    assert!(!text.contains("Spore Cluster"), "{text}");
    ch(&mut app, 'c');
    let text = render(&mut app);
    assert!(text.contains("A Sporeling appears"), "{text}");
}

#[test]
pub(crate) fn stealing_is_logged_and_the_card_comes_back() {
    use gloam_core::card::CardId;
    use gloam_core::enemy::EnemyKind;
    let mut app = fight_against(&[EnemyKind::GutterRat]);
    {
        let c = &mut app.session.combat.as_mut().unwrap().combat;
        c.enemies[0].hp = 40;
        c.enemies[0].intent = gloam_core::enemy::gutter_rat::STEAL_MOVE;
    }
    ch(&mut app, 'e');
    ch(&mut app, 'c');
    let text = render(&mut app);
    assert!(text.contains("steals"), "{text}");
    ch(&mut app, 'c');
    {
        let c = &mut app.session.combat.as_mut().unwrap().combat;
        c.enemies[0].hp = 1;
    }
    set_hand(&mut app, &[CardId::Cut]);
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Enter);
    ch(&mut app, 'c');
    let text = render(&mut app);
    assert!(text.contains("returned to your discard pile"), "{text}");
}

#[test]
pub(crate) fn the_library_describes_every_enemy_and_its_moves() {
    use gloam_core::enemy::EnemyKind;
    let mut app = App::main_menu(seed());
    ch(&mut app, '3');
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Library);
    ch(&mut app, '3');
    for (i, k) in EnemyKind::ALL.iter().enumerate() {
        app.session.ui.library.cursor = i;
        let text = render(&mut app);
        assert!(text.contains(k.name()), "{} missing\n{text}", k.name());
    }
    app.session.ui.library.cursor = 0;
    // Look at the rat.
    let rat = EnemyKind::ALL
        .iter()
        .position(|k| *k == EnemyKind::GutterRat)
        .unwrap();
    for _ in 0..rat {
        key(&mut app, KeyCode::Down);
    }
    let text = render(&mut app);
    assert!(text.contains("Steal a card from"), "{text}");
    assert!(text.contains("get the card back"), "{text}");
    // And the boss.
    let boss = EnemyKind::ALL
        .iter()
        .position(|k| *k == EnemyKind::MotherMire)
        .unwrap();
    key(&mut app, KeyCode::Home);
    for _ in 0..boss {
        key(&mut app, KeyCode::Down);
    }
    let text = render(&mut app);
    assert!(text.contains("Summon a Mire Leech"), "{text}");
    assert!(text.contains("Mother Mire (boss)"), "{text}");
}

#[test]
pub(crate) fn every_group_renders_without_overflowing_the_stage() {
    use gloam_core::encounter::EncounterId;
    for enc in EncounterId::ALL {
        let mut app = fight_against(enc.enemies());
        let text = render(&mut app);
        for e in app.session.combat.as_ref().unwrap().combat.enemies.iter() {
            let hp = format!("HP {}/{}", e.hp, e.max_hp);
            assert!(text.contains(&hp), "{enc:?}: {hp} missing\n{text}");
        }
        // One click region per enemy.
        let regions = app
            .hits
            .iter()
            .filter(|h| matches!(h.hit, Hit::Enemy(_)))
            .count();
        assert_eq!(regions, enc.enemies().len(), "{enc:?}");
    }
}
