#[allow(unused_imports)]
use crate::{
    common::*, events::*, events_more::*, fuzz::*, history::*, incense::*, keyboard::*,
    library_anim::*, menu_library::*, mouse::*, piles::*, pin::*, previews::*, quick_play::*,
    render::*, run_end::*, shop::*, tooltips::*, upgrade_popup::*,
};

// ---- animation ------------------------------------------------------------

/// A fight with animations on. Everything has been drawn once and the
/// opening cards are still in the air.
pub(crate) fn animated_fight(enemies: &[gloam_core::enemy::EnemyKind]) -> App {
    let mut app = fight_against(enemies);
    app.set_anim_speed(AnimSpeed::Normal);
    mouse(&mut app, MouseEventKind::Moved, 0, 0); // flushes the opening events
    render(&mut app); // records where everything is
    app
}

/// Let everything finish.
pub(crate) fn settle(app: &mut App) {
    for _ in 0..200 {
        app.tick(50);
        render(app);
        if !app.animating() {
            return;
        }
    }
    panic!("never settled");
}

/// Some intent icon is on screen.
pub(crate) fn shows_intent(text: &str) -> bool {
    use gloam_tui::icons::{INTENT_ATTACK, INTENT_BLOCK, INTENT_BUFF, INTENT_DEBUFF};
    [INTENT_ATTACK, INTENT_BLOCK, INTENT_BUFF, INTENT_DEBUFF]
        .iter()
        .any(|&i| text.contains(i))
}

#[test]
pub(crate) fn an_enemys_intent_is_hidden_once_it_has_acted_and_back_when_your_turn_begins() {
    use gloam_core::combat::Phase;
    use gloam_core::enemy::EnemyKind;
    let mut app = animated_fight(&[EnemyKind::MireLeech]);
    settle(&mut app);
    assert!(shows_intent(&render(&mut app)), "shown on your own turn");
    ch(&mut app, 'e');
    // Until it acts the intent is still there.
    app.tick(10);
    assert!(app.animating() && !app.anim.intent_hidden(0));
    assert!(
        shows_intent(&render(&mut app)),
        "still there before it acts"
    );
    let mut waited = 0;
    while !app.anim.intent_hidden(0) && waited < 40 {
        app.tick(25);
        waited += 1;
    }
    assert!(app.animating() && app.anim.intent_hidden(0));
    assert!(!shows_intent(&render(&mut app)), "gone once it has acted");
    // Still gone while the enemy is mid-attack.
    app.tick(300);
    assert!(app.animating());
    assert!(!shows_intent(&render(&mut app)), "gone while it acts");
    settle(&mut app);
    let c = &app.session.combat.as_ref().unwrap().combat;
    assert!(c.phase == Phase::PlayerTurn && c.enemies[0].is_alive());
    assert!(!app.anim.intent_hidden(0));
    assert!(shows_intent(&render(&mut app)), "back for your next turn");
}

#[test]
pub(crate) fn a_pilot_enemy_shows_the_frame_of_its_move_while_it_acts() {
    use gloam_core::enemy::{EnemyKind, rot_hound};
    let mut app = animated_fight(&[EnemyKind::RotHound]);
    settle(&mut app);
    let idle = render(&mut app);
    // A row only the `lunge` (or the `howl`) frame has, for the move it is going to make.
    let mv = app.session.combat.as_ref().unwrap().combat.enemies[0].intent;
    let row = if mv == rot_hound::LUNGE {
        "╱ ╱          ╲ ╲"
    } else {
        "│▼ ▲ ▼ ▼▒"
    };
    assert!(!idle.contains(row), "not before it acts");
    ch(&mut app, 'e');
    let mut seen = false;
    for _ in 0..80 {
        app.tick(15);
        seen |= render(&mut app).contains(row);
    }
    assert!(seen, "{mv:?}: its frame was on screen while it acted");
    settle(&mut app);
    assert!(!render(&mut app).contains(row), "and is gone afterwards");
}

#[test]
pub(crate) fn with_animations_off_a_pilot_enemy_never_leaves_its_idle_frame() {
    use gloam_core::enemy::EnemyKind;
    let mut app = fight_against(&[EnemyKind::RotHound]);
    assert!(!app.anim.enabled());
    ch(&mut app, 'e');
    for _ in 0..20 {
        app.tick(50);
        let text = render(&mut app);
        assert!(!text.contains("╱ ╱          ╲ ╲") && !text.contains("│▼ ▲ ▼ ▼▒"));
    }
}

#[test]
pub(crate) fn with_animations_off_the_intent_is_there_at_once_on_the_new_turn() {
    use gloam_core::combat::Phase;
    use gloam_core::enemy::EnemyKind;
    let mut app = fight_against(&[EnemyKind::MireLeech]);
    assert!(!app.anim.enabled());
    ch(&mut app, 'e');
    assert!(!app.anim.intent_hidden(0));
    let c = &app.session.combat.as_ref().unwrap().combat;
    assert!(c.phase == Phase::PlayerTurn);
    assert!(shows_intent(&render(&mut app)));
}

#[test]
pub(crate) fn animations_are_off_unless_asked_for() {
    assert_eq!(App::new(seed()).anim.speed(), AnimSpeed::Off);
    assert_eq!(App::main_menu(seed()).anim.speed(), AnimSpeed::Off);
    let mut app = fight_against(&[gloam_core::enemy::EnemyKind::MireLeech]);
    set_hand(&mut app, &[gloam_core::card::CardId::Cut]);
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Enter);
    assert!(!app.animating(), "nothing is scheduled");
    assert_eq!(app.anim.flights().count(), 0);
}

#[test]
pub(crate) fn the_menu_steps_through_animation_speeds() {
    let mut app = App::main_menu(seed());
    let text = render(&mut app);
    assert!(text.contains("Settings"), "{text}");
    ch(&mut app, '5'); // Settings
    key(&mut app, KeyCode::Enter);
    assert!(app.options.is_some());
    let text = render(&mut app);
    assert!(
        text.contains("Settings") && text.contains("Tooltip delay"),
        "{text}"
    );
    assert!(
        !text.contains("Abandon") && !text.contains("Quit game"),
        "{text}"
    );
    for want in [AnimSpeed::Fast, AnimSpeed::Normal, AnimSpeed::Off] {
        key(&mut app, KeyCode::Enter);
        assert_eq!(app.anim.speed(), want);
        let text = render(&mut app);
        assert!(text.contains(&format!("◂ {} ▸", want.name())), "{text}");
    }
    // Down stops at the last setting; q does not quit from here.
    key(&mut app, KeyCode::Down);
    key(&mut app, KeyCode::Down);
    ch(&mut app, 'q');
    assert!(!app.session.quit && !app.confirm_quit);
    key(&mut app, KeyCode::Esc);
    assert!(app.options.is_none());
    assert_eq!(app.session.screen(), Screen::Title);
}

#[test]
pub(crate) fn the_opening_hand_is_dealt_card_by_card() {
    let mut app = animated_fight(&[gloam_core::enemy::EnemyKind::MireLeech]);
    let hand = &app.session.combat.as_ref().unwrap().combat.hand;
    assert!(hand.len() >= 5);
    assert!(
        hand.iter().all(|c| app.anim.hidden(c.uid)),
        "none has arrived yet"
    );
    assert!(app.animating());
    app.tick(150);
    assert!(app.anim.flights().count() >= 1);
}

/// A card's cost block is on the screen.
pub(crate) fn has_card_cost(text: &str) -> bool {
    (0..=3).any(|n| text.contains(&format!("▐ {n} ▌")))
}

#[test]
pub(crate) fn drawn_cards_arrive_and_become_visible() {
    let mut app = animated_fight(&[gloam_core::enemy::EnemyKind::MireLeech]);
    let before = render(&mut app);
    assert!(
        !has_card_cost(&before),
        "no card is on screen yet\n{before}"
    );
    settle(&mut app);
    let after = render(&mut app);
    assert!(has_card_cost(&after), "{after}");
    let hand = &app.session.combat.as_ref().unwrap().combat.hand;
    assert!(hand.iter().all(|c| !app.anim.hidden(c.uid)));
}

#[test]
pub(crate) fn playing_a_card_sends_it_to_its_target_and_shows_the_hit_landing() {
    use gloam_core::card::CardId;
    use gloam_core::event::Combatant;
    let mut app = animated_fight(&[gloam_core::enemy::EnemyKind::MireLeech]);
    settle(&mut app);
    app.session.combat.as_mut().unwrap().combat_mut().enemies[0].hp = 90;
    app.session.combat.as_mut().unwrap().combat_mut().enemies[0].max_hp = 90;
    set_hand(&mut app, &[CardId::Cut]);
    render(&mut app);
    key(&mut app, KeyCode::Enter); // aim
    key(&mut app, KeyCode::Enter); // play on the first enemy
    assert_eq!(
        app.session.combat.as_ref().unwrap().combat.enemies[0].hp,
        84
    );
    assert!(app.animating());

    // The card is in the air toward the enemy.
    let to: Vec<Anchor> = app.anim.flights().map(|f| f.to).collect();
    assert!(to.contains(&Anchor::Enemy(0)), "{to:?}");
    // The bar hasn't drained yet and the number hasn't appeared.
    assert_eq!(app.anim.hp(Combatant::Enemy(0), 84), 90);
    // Part-way through, the number is floating and the bar is draining.
    app.tick(330);
    let text = render(&mut app);
    assert!(text.contains("-6"), "{text}");
    app.tick(100);
    let mid = app.anim.hp(Combatant::Enemy(0), 84);
    assert!((84..=90).contains(&mid), "{mid}");
    settle(&mut app);
    assert_eq!(app.anim.hp(Combatant::Enemy(0), 84), 84);
}

#[test]
pub(crate) fn the_played_card_ends_up_in_the_discard_pile() {
    use gloam_core::card::CardId;
    let mut app = animated_fight(&[gloam_core::enemy::EnemyKind::MireLeech]);
    settle(&mut app);
    app.session.combat.as_mut().unwrap().combat_mut().enemies[0].hp = 90;
    set_hand(&mut app, &[CardId::Cut]);
    render(&mut app);
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Enter);
    app.tick(400);
    let last: Vec<Anchor> = app.anim.flights().map(|f| f.to).collect();
    assert!(last.contains(&Anchor::DiscardPile), "{last:?}");
}

#[test]
pub(crate) fn any_key_skips_the_animation_but_the_mouse_moving_does_not() {
    use gloam_core::card::CardId;
    let mut app = animated_fight(&[gloam_core::enemy::EnemyKind::MireLeech]);
    settle(&mut app);
    app.session.combat.as_mut().unwrap().combat_mut().enemies[0].hp = 90;
    set_hand(&mut app, &[CardId::Cut, CardId::Shroud]);
    render(&mut app);
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Enter);
    assert!(app.animating());
    mouse(&mut app, MouseEventKind::Moved, 3, 3);
    assert!(app.animating(), "hovering leaves it playing");
    ch(&mut app, 'x'); // any key
    assert!(!app.animating());
    assert_eq!(app.anim.flights().count(), 0);
}

#[test]
pub(crate) fn a_click_also_skips() {
    use gloam_core::card::CardId;
    let mut app = animated_fight(&[gloam_core::enemy::EnemyKind::MireLeech]);
    settle(&mut app);
    app.session.combat.as_mut().unwrap().combat_mut().enemies[0].hp = 90;
    set_hand(&mut app, &[CardId::Cut]);
    render(&mut app);
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Enter);
    assert!(app.animating());
    click(&mut app, 140, 2);
    assert!(!app.animating());
}

#[test]
pub(crate) fn skipping_never_changes_the_outcome() {
    use gloam_core::card::CardId;
    // The same plays with and without animation leave the same state.
    let play = |speed| {
        let mut app = fight_against(&[gloam_core::enemy::EnemyKind::MireLeech]);
        app.set_anim_speed(speed);
        mouse(&mut app, MouseEventKind::Moved, 0, 0);
        render(&mut app);
        app.session.combat.as_mut().unwrap().combat_mut().enemies[0].hp = 90;
        set_hand(&mut app, &[CardId::Cut, CardId::Cut, CardId::Shroud]);
        for _ in 0..2 {
            key(&mut app, KeyCode::Enter);
            key(&mut app, KeyCode::Enter);
        }
        ch(&mut app, 'e');
        let ui = app.session.combat.as_ref().unwrap();
        (
            ui.combat.enemies[0].hp,
            ui.combat.player.hp,
            ui.combat.hand.len(),
            ui.combat.turn,
        )
    };
    assert_eq!(play(AnimSpeed::Off), play(AnimSpeed::Normal));
    assert_eq!(play(AnimSpeed::Off), play(AnimSpeed::Fast));
}

#[test]
pub(crate) fn the_end_turn_plays_the_enemy_moves_one_after_another() {
    use gloam_core::enemy::EnemyKind;
    let mut app = animated_fight(&[EnemyKind::MireLeech, EnemyKind::MireLeech]);
    settle(&mut app);
    {
        let c = app.session.combat.as_mut().unwrap().combat_mut();
        c.enemies[0].intent = gloam_core::enemy::mire_leech::BITE;
        c.enemies[1].intent = gloam_core::enemy::mire_leech::BITE;
    }
    render(&mut app);
    ch(&mut app, 'e');
    assert!(app.animating());
    // The player's HP bar hasn't dropped at the start...
    let real = app.session.combat.as_ref().unwrap().combat.player.hp;
    assert!(real <= 80 - 10 || real < 80);
    let shown_first = app.anim.hp(gloam_core::event::Combatant::Player, real);
    assert!(shown_first > real, "{shown_first} vs {real}");
    // ... and the hand is empty until the new cards are dealt.
    let hand = app.session.combat.as_ref().unwrap().combat.hand.clone();
    assert!(hand.iter().all(|c| app.anim.hidden(c.uid)), "not dealt yet");
    settle(&mut app);
    let text = render(&mut app);
    assert!(has_card_cost(&text), "the new hand has arrived\n{text}");
    assert!(hand.iter().all(|c| !app.anim.hidden(c.uid)));
    assert_eq!(
        app.anim.hp(gloam_core::event::Combatant::Player, real),
        real
    );
}

#[test]
pub(crate) fn the_victory_banner_waits_for_the_fight_to_finish_playing() {
    use gloam_core::card::CardId;
    let mut app = animated_fight(&[gloam_core::enemy::EnemyKind::MireLeech]);
    settle(&mut app);
    app.session.combat.as_mut().unwrap().combat_mut().enemies[0].hp = 1;
    set_hand(&mut app, &[CardId::Cut]);
    render(&mut app);
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Enter);
    assert!(app.session.combat.as_ref().unwrap().is_over());
    let text = render(&mut app);
    assert!(!text.contains("VICTORY"), "not yet\n{text}");
    settle(&mut app);
    let text = render(&mut app);
    assert!(text.contains("VICTORY"), "{text}");
}

#[test]
pub(crate) fn a_dying_enemy_crumbles_before_it_is_gone() {
    use gloam_core::card::CardId;
    use gloam_core::enemy::EnemyKind;
    let mut app = animated_fight(&[EnemyKind::SporeCluster, EnemyKind::MireLeech]);
    settle(&mut app);
    app.session.combat.as_mut().unwrap().combat_mut().enemies[0].hp = 1;
    set_hand(&mut app, &[CardId::Cut]);
    render(&mut app);
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Enter);
    // The logic already says Sporeling; the screen still shows the cluster.
    assert_eq!(
        app.session.combat.as_ref().unwrap().combat.enemies[0].kind,
        EnemyKind::Sporeling
    );
    app.tick(120);
    render(&mut app);
    assert!(app.animating(), "still crumbling");
    settle(&mut app);
    let text = render(&mut app);
    // The cluster's art has a rim the Sporeling's doesn't.
    assert!(
        text.contains("│◉◉▒▒│") && !text.contains("╭─┴───┴──╮"),
        "{text}"
    );
}

#[test]
pub(crate) fn an_enemy_that_will_die_to_thorns_keeps_its_bar_until_it_does() {
    use gloam_core::enemy::EnemyKind;
    use gloam_core::status::Status;
    let mut app = animated_fight(&[EnemyKind::MireLeech, EnemyKind::MireLeech]);
    settle(&mut app);
    {
        let c = app.session.combat.as_mut().unwrap().combat_mut();
        c.enemies[0].hp = 1;
        c.enemies[0].max_hp = 41;
        c.enemies[0].intent = gloam_core::enemy::mire_leech::BITE;
        c.enemies[1].intent = gloam_core::enemy::mire_leech::BITE;
        c.player.statuses.add(Status::Thorns, 5);
    }
    render(&mut app);
    ch(&mut app, 'e');
    let c = &app.session.combat.as_ref().unwrap().combat;
    assert!(!c.enemies[0].is_alive(), "the thorns already killed it");
    let text = render(&mut app);
    assert!(text.contains("1/41"), "its bar is still there\n{text}");
    settle(&mut app);
    let text = render(&mut app);
    assert!(!text.contains("1/41"), "and gone once it has died\n{text}");
}

#[test]
pub(crate) fn changing_screens_wipes_from_the_old_picture() {
    let mut app = App::new(seed());
    app.set_anim_speed(AnimSpeed::Normal);
    let before = render(&mut app); // the ancient
    assert!(before.contains(app.session.run.ancient.name()));
    app.session.run.offers.clear();
    mouse(&mut app, MouseEventKind::Moved, 0, 0);
    let wiping = render(&mut app); // now the map
    assert!(app.anim.in_transition());
    assert!(
        wiping.contains(app.session.run.ancient.name()) || wiping.contains("Act 1"),
        "still partly the old screen"
    );
    settle(&mut app);
    let after = render(&mut app);
    assert!(!app.anim.in_transition());
    assert!(
        !after.contains(app.session.run.ancient.greeting(app.session.run.character)),
        "{after}"
    );
}

#[test]
pub(crate) fn no_wipe_when_animations_are_off() {
    let mut app = App::new(seed());
    render(&mut app);
    app.session.run.offers.clear();
    render(&mut app);
    assert!(!app.anim.in_transition());
    assert!(!app.animating());
}

#[test]
pub(crate) fn claiming_a_reward_card_flies_it_to_the_deck() {
    let mut app = App::new(seed());
    app.set_anim_speed(AnimSpeed::Normal);
    into_fight(&mut app);
    win_the_fight(&mut app);
    assert_eq!(app.session.screen(), Screen::Rewards);
    settle(&mut app);
    key(&mut app, KeyCode::Down); // the way to the cards
    key(&mut app, KeyCode::Enter); // the picker; its first card is picked out
    render(&mut app);
    let deck = app.session.run.deck.len();
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.run.deck.len(), deck + 1);
    let to: Vec<Anchor> = app.anim.flights().map(|f| f.to).collect();
    assert!(to.contains(&Anchor::Deck), "{to:?}");
    // The top bar shows the deck count it is flying to.
    let text = render(&mut app);
    assert!(
        text.contains(&format!("Deck {}", app.session.run.deck.len())),
        "{text}"
    );
}

#[test]
pub(crate) fn gold_and_relic_claims_float_a_label() {
    let mut app = App::new(seed());
    app.set_anim_speed(AnimSpeed::Normal);
    into_fight(&mut app);
    win_the_fight(&mut app);
    settle(&mut app);
    render(&mut app);
    key(&mut app, KeyCode::Enter); // the gold is first
    let labels: Vec<String> = app.anim.floaters().map(|(f, _)| f.text.clone()).collect();
    assert!(labels.iter().any(|l| l.contains("gold")), "{labels:?}");
}

#[test]
pub(crate) fn the_menu_highlight_pulses_when_it_moves() {
    let mut app = App::main_menu(seed());
    app.set_anim_speed(AnimSpeed::Normal);
    render(&mut app);
    key(&mut app, KeyCode::Down);
    render(&mut app);
    assert!(app.anim.pulse(1) > 0.5);
    assert_eq!(app.anim.pulse(0), 0.0);
    settle(&mut app);
    assert_eq!(app.anim.pulse(1), 0.0);
}

#[test]
pub(crate) fn the_pile_counters_are_where_cards_fly_to() {
    let mut app = animated_fight(&[gloam_core::enemy::EnemyKind::MireLeech]);
    let a = &app.anchors;
    for (name, r) in [
        ("draw", a.draw_pile),
        ("discard", a.discard_pile),
        ("exhaust", a.exhaust_pile),
    ] {
        assert!(r.width > 0 && r.y > 20, "{name}: {r:?}");
    }
    assert!(a.draw_pile.x < a.exhaust_pile.x && a.exhaust_pile.x < a.discard_pile.x);
    assert_eq!(a.enemies.len(), 1);
    assert!(a.hand.len() >= 5);
    assert!(a.deck.width > 0 && a.gold.width > 0 && a.relics.width > 0);
    let _ = &mut app;
}

#[test]
pub(crate) fn random_play_with_animations_and_time_never_panics() {
    use gloam_core::encounter::EncounterId;
    let mut state = 0x9E37_79B9_7F4A_7C15u64;
    let mut next = move |n: u64| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state % n
    };
    for enc in EncounterId::ALL {
        for speed in [AnimSpeed::Fast, AnimSpeed::Normal] {
            let mut app = fight_against(enc.enemies());
            app.set_anim_speed(speed);
            app.session.combat.as_mut().unwrap().combat_mut().player.hp = 500;
            for _ in 0..250 {
                if app.session.screen() != Screen::Combat {
                    break;
                }
                match next(6) {
                    0 => key(&mut app, KeyCode::Enter),
                    1 => key(&mut app, KeyCode::Right),
                    2 => ch(&mut app, 'e'),
                    3 => mouse(
                        &mut app,
                        MouseEventKind::Moved,
                        next(150) as u16,
                        next(40) as u16,
                    ),
                    4 => click(&mut app, next(150) as u16, next(40) as u16),
                    _ => {}
                }
                app.tick(next(120));
                render(&mut app);
            }
        }
    }
}
