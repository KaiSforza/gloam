#[allow(unused_imports)]
use crate::{
    animation::*, common::*, events::*, events_more::*, fuzz::*, history::*, incense::*,
    keyboard::*, library_anim::*, menu_library::*, mouse::*, piles::*, pin::*, previews::*,
    quick_play::*, render::*, shop::*, tooltips::*, upgrade_popup::*,
};

// ---- the end of the run --------------------------------------------------

pub(crate) fn won_run() -> App {
    let mut app = App::new(seed());
    app.session.run.offers.clear();
    app.session.run.stats = gloam_core::score::RunStats {
        rooms: 31,
        enemies: 60,
        elites: 4,
        bosses: 3,
        spent: 0,
        ..Default::default()
    };
    app.session.run.won = true;
    app.session.run.act_complete = true;
    app
}

#[test]
pub(crate) fn the_third_boss_leads_to_a_victory_screen_with_the_score() {
    let mut app = won_run();
    assert_eq!(app.session.screen(), Screen::Victory);
    let text = render(&mut app);
    for want in [
        "VICTORY",
        "Rooms climbed",
        "Enemies killed",
        "Elites killed",
        "Bosses killed",
        "HP left",
        "Speed",
        "Score",
        "Finish the run",
    ] {
        assert!(text.contains(want), "{want}\n{text}");
    }
    assert!(!text.contains("Keep going"), "endless mode is gone\n{text}");
    assert!(text.contains(&app.score().total.to_string()), "{text}");
}

/// A won run that has earned every bonus.
pub(crate) fn won_run_with_every_bonus() -> App {
    let mut app = won_run();
    let s = &mut app.session.run.stats;
    s.clean_fights = 5;
    s.clean_elites = 1;
    s.clean_bosses = 1;
    s.swift_wins = 6;
    s.close_shaves = 2;
    s.incense_used = 3;
    s.relics_found = 6;
    s.pruned = 2;
    s.spent = 300;
    s.best_turn_damage = 60;
    s.best_turn_cards = 8;
    app
}

#[test]
pub(crate) fn the_victory_screen_lists_the_bonuses_and_keeps_its_menu_at_150_by_40() {
    let mut app = won_run_with_every_bonus();
    let text = render_at(&mut app, 150, 40);
    for want in gloam_core::score::bonus_rules().iter().map(|r| r.label) {
        assert!(text.contains(want), "{want}\n{text}");
    }
    assert!(text.contains(&app.score().total.to_string()), "{text}");
    assert!(text.contains("Finish the run"), "{text}");
    assert!(!text.contains(" more "), "nothing is folded here\n{text}");
}

#[test]
pub(crate) fn a_lost_run_shows_its_bonuses_too() {
    let mut app = won_run_with_every_bonus();
    app.session.run.won = false;
    app.session.run.dead = true;
    app.session.run.hp = 0;
    assert_eq!(app.session.screen(), Screen::GameOver);
    let text = render_at(&mut app, 150, 40);
    for want in ["Flawless fights", "Combo turn", "Relics found", "Main menu"] {
        assert!(text.contains(want), "{want}\n{text}");
    }
    assert!(text.contains(&app.score().total.to_string()), "{text}");
}

#[test]
pub(crate) fn the_run_clock_runs_in_a_run_and_stops_when_it_ends() {
    let mut app = won_run();
    app.session.run_ms = 0;
    // On the victory screen the clock is stopped.
    app.tick(5000);
    assert_eq!(app.session.run_ms, 0);
    app.session.run.won = false;
    app.session.run.act_complete = false;
    assert_eq!(app.session.screen(), Screen::Map);
    app.tick(5000);
    assert_eq!(app.session.run_ms, 5000);
    // A faster run scores higher.
    app.session.run.won = true;
    app.session.run_ms = 300_000;
    let fast = app.score().total;
    app.session.run_ms = 1_800_000;
    assert!(fast > app.score().total);
}

#[test]
pub(crate) fn finishing_a_won_run_records_it_and_returns_to_the_menu() {
    let mut app = won_run();
    app.session.run_ms = 600_000;
    let expected = app.score().total;
    render(&mut app);
    // Finish is the first entry (nothing to collect).
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Title);
    assert_eq!(app.session.unsaved.len(), 1);
    let e = &app.session.unsaved[0].entry;
    assert!(e.won && e.score == expected && e.secs == 600 && e.bosses == 3);
    assert_eq!(app.session.scores, vec![e.clone()]);
    assert!(app.session.unsaved[0].score.total == expected);
    let text = render(&mut app);
    assert!(
        text.contains("Best runs") && text.contains(&expected.to_string()),
        "{text}"
    );
}

#[test]
pub(crate) fn leaving_the_victory_screen_any_way_keeps_the_win() {
    let mut app = won_run();
    render(&mut app);
    ch(&mut app, 'q');
    ch(&mut app, 'm'); // Menu
    assert_eq!(app.session.screen(), Screen::Title);
    assert_eq!(app.session.unsaved.len(), 1);
}

#[test]
pub(crate) fn dying_is_scored_too_and_recorded_once() {
    let mut app = App::new(seed());
    app.session.run.offers.clear();
    app.session.run.stats.rooms = 7;
    app.session.run.stats.enemies = 9;
    app.session.run.dead = true;
    let text = render(&mut app);
    assert_eq!(app.session.screen(), Screen::GameOver);
    assert!(
        text.contains("Rooms climbed") && text.contains("Score"),
        "{text}"
    );
    assert!(
        !text.contains("Speed"),
        "no speed bonus for a lost run\n{text}"
    );
    key(&mut app, KeyCode::Down);
    key(&mut app, KeyCode::Up);
    assert_eq!(app.session.unsaved.len(), 1);
    assert!(!app.session.unsaved[0].entry.won);
    assert_eq!(app.session.unsaved[0].entry.score, 7 * 10 + 9 * 3);
}

#[test]
pub(crate) fn the_best_list_keeps_the_top_five() {
    use gloam_core::score::ScoreEntry;
    let mut app = App::main_menu(seed());
    for i in 0..8 {
        app.session.add_score(ScoreEntry {
            seed: format!("SEED-000{i}"),
            won: false,
            score: i * 100,
            secs: 1,
            bosses: 0,
            rooms: 1,
            mode: gloam_core::run::RunMode::Normal,
        });
    }
    assert_eq!(app.session.scores.len(), 5);
    assert_eq!(app.session.scores[0].score, 700);
    let text = render(&mut app);
    assert!(
        text.contains("Best runs") && text.contains("SEED-0007"),
        "{text}"
    );
    assert!(!text.contains("SEED-0002"), "{text}");
}

#[test]
pub(crate) fn block_turns_the_whole_health_bar_blue_with_the_amount_inside() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    {
        let p = &mut app.session.combat.as_mut().unwrap().combat.player;
        p.hp = p.max_hp / 2;
        p.block = 7;
    }
    let buf = render_buf(&mut app);
    let text = render(&mut app);
    // Even the missing part of the bar is blue.
    assert!(count_fg(&buf, "░", theme::BLOCK) > 0);
    assert_eq!(count_fg(&buf, "░", theme::HP), 0, "no red left in the bar");
    assert!(count_fg(&buf, "█", theme::BLOCK) > 0);
    assert!(text.contains(" 7 "), "the amount is inside the bar\n{text}");
    // And without block it is the normal color again.
    app.session.combat.as_mut().unwrap().combat.player.block = 0;
    let buf = render_buf(&mut app);
    assert!(count_fg(&buf, "░", theme::HP) > 0);
    assert_eq!(count_fg(&buf, "░", theme::BLOCK), 0);
}

#[test]
pub(crate) fn intents_show_the_damage_number_and_nothing_more() {
    use gloam_core::enemy::EnemyKind;
    use gloam_tui::icons::INTENT_ATTACK;
    let mut app = fight_against(&[EnemyKind::HollowPilgrim, EnemyKind::RotHound]);
    {
        let c = &mut app.session.combat.as_mut().unwrap().combat;
        c.enemies[0].intent = gloam_core::enemy::hollow_pilgrim::STRIKE; // 4
        c.enemies[1].intent = gloam_core::enemy::rot_hound::LUNGE; // 3 x2
    }
    let text = render(&mut app);
    assert!(text.contains(&format!("{INTENT_ATTACK} 4")), "{text}");
    assert!(text.contains(&format!("{INTENT_ATTACK} 3x2")), "{text}");
    for name in ["Strike", "Lunge"] {
        assert!(!text.contains(name), "{name}\n{text}");
    }
}

#[test]
pub(crate) fn a_card_that_creates_cards_shows_a_ghost_of_them_in_its_hover() {
    use gloam_core::card::CardId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, &[CardId::SliverStorm, CardId::Cut]);
    ch(&mut app, '1');
    assert!(
        !render(&mut app).contains("Creates"),
        "not before the pause"
    );
    app.tick(700);
    let text = render(&mut app);
    assert!(text.contains("Creates"), "{text}");
    // The ghost is a faded Sliver card.
    // Its name is under the art, and the whole card is faded.
    let buf = render_buf(&mut app);
    let area = buf.area;
    let faded = (0..area.height).any(|y| {
        (0..area.width.saturating_sub(7)).any(|x| {
            let word: String = (x..x + 6).map(|i| buf[(i, y)].symbol()).collect();
            word == "Sliver"
                && buf[(x + 6, y)].symbol() == " "
                && buf[(x, y)].modifier.contains(ratatui::style::Modifier::DIM)
        })
    });
    assert!(faded, "a faded Sliver card\n{text}");
    // A card that creates nothing has no ghost.
    ch(&mut app, '2');
    app.tick(700);
    assert!(!render(&mut app).contains("Creates"));
}

#[test]
pub(crate) fn hovering_an_enemy_says_what_it_intends_in_words() {
    use gloam_core::enemy::EnemyKind;
    let mut app = fight_against(&[EnemyKind::RotHound]);
    app.session.combat.as_mut().unwrap().combat.enemies[0].intent =
        gloam_core::enemy::rot_hound::LUNGE; // 3 x2
    hover(&mut app, Hit::Enemy(0));
    app.tick(700);
    let text = render(&mut app);
    assert!(text.contains("Intends to deal 3 damage 2 times"), "{text}");
    assert!(!text.contains("Lunge"), "{text}");
}

#[test]
pub(crate) fn card_borders_are_the_character_color_or_gray_for_status_cards() {
    use gloam_core::card::CardId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, &[CardId::Cut, CardId::Cut, CardId::Sliver]);
    let buf = render_buf(&mut app);
    assert!(count_fg(&buf, "╭", theme::CHARACTER) >= 1);
    assert!(count_fg(&buf, "╭", theme::CARD_GRAY) >= 1);
    // The kind shows in the art, not the border.
    assert_eq!(count_fg(&buf, "╭", theme::ATTACK), 0);
}

#[test]
pub(crate) fn a_dead_enemy_leaves_no_defeated_text() {
    let mut app = fight_against(&[
        gloam_core::enemy::EnemyKind::HollowPilgrim,
        gloam_core::enemy::EnemyKind::RotHound,
    ]);
    app.session.combat.as_mut().unwrap().combat.enemies[0].hp = 0;
    settle(&mut app);
    let text = render(&mut app);
    assert!(!text.contains("defeated"), "{text}");
}

#[test]
pub(crate) fn enemy_portraits_fit_their_panels_and_bosses_have_full_height_art() {
    use gloam_core::enemy::EnemyKind::*;
    use gloam_tui::widgets::enemy_art;
    use ratatui::text::Line;
    for kind in gloam_core::enemy::EnemyKind::ALL {
        let art = enemy_art(kind);
        let heights = match kind {
            MotherMire | Lampwright | Sexton | CairnKing | AshenTempest | SlagTitan => 8..=18,
            // elites are up to 15 rows, everything else up to 11
            DrownedWarden | TwinBell | HexedStag | OssuaryKnight | Mortsafe | Pallbearer
            | Reliquary | Thunderhead | CinderColossus | ObsidianSentinel => 1..=15,
            _ => 1..=11,
        };
        assert!(heights.contains(&art.len()), "{kind:?}: {} rows", art.len());
        for &row in art {
            assert!(Line::raw(row).width() <= 28, "{kind:?}: {row}");
        }
    }
}

#[test]
pub(crate) fn key_words_in_the_intent_hover_are_colored() {
    use gloam_core::enemy::EnemyKind;
    let mut app = fight_against(&[EnemyKind::RotHound]);
    app.session.combat.as_mut().unwrap().combat.enemies[0].intent =
        gloam_core::enemy::rot_hound::LUNGE;
    hover(&mut app, Hit::Enemy(0));
    app.tick(700);
    let buf = render_buf(&mut app);
    // "damage" is red; the rest of the sentence is plain text.
    assert!(count_fg(&buf, "m", theme::ATTACK) >= 1);

    let mut app = fight_against(&[EnemyKind::BogWisp]);
    app.session.combat.as_mut().unwrap().combat.enemies[0].intent =
        gloam_core::enemy::bog_wisp::FLICKER;
    hover(&mut app, Hit::Enemy(0));
    app.tick(700);
    let text = render(&mut app);
    assert!(text.contains("gain block"), "{text}");
    let buf = render_buf(&mut app);
    assert!(count_fg(&buf, "k", theme::BLOCK) >= 1);
}

#[test]
pub(crate) fn choices_that_give_a_card_or_relic_show_it_beside_the_option() {
    use gloam_core::ancient::{Boon, Gain};
    use gloam_core::card::CardId;
    use gloam_core::relic::RelicId;
    let mut app = App::new(seed());
    app.session.run.offers = vec![
        Boon::gift(Gain::GainCard(CardId::VenomKiss)),
        Boon::gift(Gain::Relic(RelicId::BloodiedBanner)),
        Boon::gift(Gain::Gold(50)),
    ];
    let card = format!("╭ {} ", CardId::VenomKiss.def().name);
    key(&mut app, KeyCode::Up); // start looking at the first choice
    assert!(!render(&mut app).contains(&card), "not before the pause");
    app.tick(700);
    let text = render(&mut app);
    assert!(text.contains(&card), "the card is shown\n{text}");
    // Its explanation comes with it.
    assert!(text.contains("Poison"), "{text}");

    key(&mut app, KeyCode::Down);
    let name = RelicId::BloodiedBanner.name();
    assert_eq!(render(&mut app).matches(name).count(), 1, "waits again");
    app.tick(700);
    let text = render(&mut app);
    assert!(!text.contains(&card), "the card is gone");
    assert_eq!(text.matches(name).count(), 2, "the relic's popup\n{text}");

    // The offers are along the bottom: the popup sits above its tile, not over its text.
    let tags = text.matches(" Gift ").count() + text.matches(" Bargain ").count();
    assert_eq!(tags, 3, "every tile intact\n{text}");
    let lines: Vec<&str> = text.lines().collect();
    let first = lines.iter().position(|l| l.contains(name)).unwrap();
    let last = lines.iter().rposition(|l| l.contains(name)).unwrap();
    assert!(last - first > 3, "popup well above the tile\n{text}");

    // Gold has nothing to show.
    key(&mut app, KeyCode::Down);
    app.tick(700);
    let text = render(&mut app);
    assert!(!text.contains(&card) && text.matches(name).count() == 1);
}

#[test]
pub(crate) fn the_upgrade_preview_can_be_backed_out_of_to_the_grid() {
    let mut app = at_a_rest_site();
    ch(&mut app, '2');
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Right);
    key(&mut app, KeyCode::Enter); // the second card
    assert_eq!(app.session.ui.pick_preview, Some(1));
    key(&mut app, KeyCode::Esc);
    assert_eq!(app.session.ui.pick_preview, None);
    assert!(app.session.picking.is_some(), "still choosing");
    assert_eq!(app.cursor, 1, "on the same card");
    key(&mut app, KeyCode::Esc);
    assert_eq!(app.session.screen(), Screen::Rest);
}

#[test]
pub(crate) fn the_card_pickers_move_in_a_grid() {
    let mut app = at_a_rest_site();
    ch(&mut app, '2'); // Upgrade a card
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Down);
    assert_eq!(app.cursor, gloam_tui::app::LIB_COLS, "down is a row");
    key(&mut app, KeyCode::Right);
    assert_eq!(app.cursor, gloam_tui::app::LIB_COLS + 1);
    let text = render(&mut app);
    assert!(text.contains("Upgrade which card?"), "{text}");
    key(&mut app, KeyCode::Enter);
    assert_eq!(
        app.session.ui.pick_preview,
        Some(gloam_tui::app::LIB_COLS + 1)
    );
}

#[test]
pub(crate) fn the_piles_viewer_has_a_tab_for_each_pile() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    ch(&mut app, 'p');
    ch(&mut app, '2');
    assert_eq!(app.session.ui.viewer.tab, 1);
    key(&mut app, KeyCode::Tab);
    assert_eq!(app.session.ui.viewer.tab, 2);
    let text = render(&mut app);
    assert!(
        text.contains("Exhausted (0)") && text.contains("empty"),
        "{text}"
    );
    ch(&mut app, '1');
    let n = app.session.combat.as_ref().unwrap().combat.draw.len();
    let text = render(&mut app);
    assert!(text.contains(&format!("Draw pile ({n})")), "{text}");
}

#[test]
pub(crate) fn intents_are_solid_badges_that_dim_when_your_block_soaks_them_up() {
    use gloam_core::enemy::EnemyKind;
    use gloam_tui::icons::INTENT_ATTACK;
    use ratatui::style::Color;
    let mut app = fight_against(&[EnemyKind::RotHound]);
    app.session.combat.as_mut().unwrap().combat.enemies[0].intent =
        gloam_core::enemy::rot_hound::LUNGE; // 3 x2
    let badge_bg = |app: &mut App| -> Color {
        let buf = render_buf(app);
        let icon = INTENT_ATTACK.to_string();
        let area = buf.area;
        let (x, y) = (0..area.height)
            .flat_map(|y| (0..area.width).map(move |x| (x, y)))
            .find(|&(x, y)| buf[(x, y)].symbol() == icon)
            .expect("the attack badge");
        buf[(x, y)].bg
    };
    let text = render(&mut app);
    assert!(text.contains(&format!("▐ {INTENT_ATTACK} 3x2 ▌")), "{text}");
    let hurting = badge_bg(&mut app);
    assert_ne!(hurting, Color::Reset, "a solid block");
    // Block that covers all six damage mutes it.
    app.session.combat.as_mut().unwrap().combat.player.block = 20;
    let soaked = badge_bg(&mut app);
    let Color::Rgb(r1, ..) = hurting else {
        panic!("{hurting:?}")
    };
    let Color::Rgb(r2, ..) = soaked else {
        panic!("{soaked:?}")
    };
    assert!(r2 < r1, "{soaked:?} should be darker than {hurting:?}");
}

#[test]
pub(crate) fn block_dims_only_the_attacks_it_actually_soaks_up() {
    use gloam_core::enemy::EnemyKind;
    use gloam_tui::icons::INTENT_ATTACK;
    use ratatui::style::Color;
    let mut app = fight_against(&[EnemyKind::RotHound, EnemyKind::RotHound]);
    {
        let c = &mut app.session.combat.as_mut().unwrap().combat;
        c.enemies[0].intent = gloam_core::enemy::rot_hound::LUNGE; // 3 x 2 = 6
        c.enemies[1].intent = gloam_core::enemy::rot_hound::LUNGE;
        c.player.block = 6; // exactly the first one
    }
    let buf = render_buf(&mut app);
    let icon = INTENT_ATTACK.to_string();
    let area = buf.area;
    let mut bgs: Vec<(u16, Color)> = (0..area.height)
        .flat_map(|y| (0..area.width).map(move |x| (x, y)))
        .filter(|&(x, y)| buf[(x, y)].symbol() == icon)
        .map(|(x, y)| (x, buf[(x, y)].bg))
        .collect();
    bgs.sort_by_key(|(x, _)| *x);
    assert_eq!(bgs.len(), 2, "two attack badges");
    let red = |c: Color| match c {
        Color::Rgb(r, ..) => r,
        other => panic!("{other:?}"),
    };
    assert!(
        red(bgs[0].1) < red(bgs[1].1),
        "{bgs:?}: the first is soaked, the second hurts"
    );
}

#[test]
pub(crate) fn a_stunned_enemy_shows_that_as_its_intent_not_its_next_move() {
    use gloam_core::enemy::EnemyKind;
    use gloam_core::status::Status;
    use gloam_tui::icons::INTENT_ATTACK;
    let mut app = fight_against(&[EnemyKind::RotHound]);
    {
        let e = &mut app.session.combat.as_mut().unwrap().combat.enemies[0];
        e.intent = gloam_core::enemy::rot_hound::LUNGE;
        e.statuses.add(Status::Stunned, 1);
    }
    let text = render(&mut app);
    assert!(text.contains("Stunned"), "{text}");
    assert!(
        !text.contains(INTENT_ATTACK),
        "its next attack is not shown\n{text}"
    );
    // The hover says so too, instead of describing the move.
    hover(&mut app, Hit::Enemy(0));
    app.tick(700);
    let text = render(&mut app);
    assert!(text.contains("skip its turn"), "{text}");
    assert!(!text.contains("deal 3 damage"), "{text}");
}

#[test]
pub(crate) fn a_minion_wears_a_minion_label_with_a_hover() {
    use gloam_core::enemy::EnemyKind;
    use gloam_core::status::Status;
    let mut app = fight_against(&[EnemyKind::RotHound, EnemyKind::RotHound]);
    let before = render(&mut app);
    assert!(!before.contains("Minion"), "{before}");
    {
        let e = &mut app.session.combat.as_mut().unwrap().combat.enemies[0];
        e.minion = true;
        e.statuses.add(Status::Minion, 1);
    }
    let text = render(&mut app);
    assert!(
        text.contains("Minion"),
        "the label is on its status row\n{text}"
    );
    hover(&mut app, Hit::Enemy(0));
    app.tick(700);
    let text = render(&mut app);
    assert!(text.contains("It runs away when the last"), "{text}");
    assert!(text.contains("kill-based relics"), "{text}");
}

#[test]
pub(crate) fn a_run_is_kept_as_it_goes_and_resumes_from_the_main_menu() {
    use gloam_middle::session::SaveOp;
    let mut a = App::new(seed());
    into_fight(&mut a);
    let hand = a.session.combat.as_ref().unwrap().combat.hand.clone();
    let fights = a.session.run.fights;
    let saved = match a.session.take_pending_save() {
        Some(SaveOp::Write(s)) => *s,
        other => panic!("{other:?}"),
    };
    // A fight is saved as it was before it began, so it starts over.
    assert_eq!(saved.run.fights, fights - 1);
    let saved: gloam_middle::save::SavedRun =
        serde_json::from_str(&serde_json::to_string(&saved).unwrap()).unwrap();

    let mut b = App::main_menu(Seed::from_bits(99));
    b.session.resume = Some(saved);
    let text = render(&mut b);
    assert!(text.contains("Continue run"), "{text}");
    assert!(text.contains("Start new run"), "{text}");
    assert!(text.contains("replaces the saved run"), "{text}");
    key(&mut b, KeyCode::Enter); // Continue run
    assert_eq!(b.session.screen(), Screen::Combat);
    assert_eq!(b.session.run.seed, seed());
    assert_eq!(b.session.run.fights, fights);
    assert_eq!(
        b.session.combat.as_ref().unwrap().combat.hand,
        hand,
        "the same fight, with the same draws"
    );
    assert!(b.session.resume.is_none());
}

#[test]
pub(crate) fn the_saved_run_follows_the_run_and_goes_when_it_ends() {
    use gloam_middle::session::SaveOp;
    let mut app = App::new(seed());
    into_fight(&mut app);
    assert!(matches!(app.session.pending_save(), Some(SaveOp::Write(_))));
    // Dying clears it.
    app.session.combat.as_mut().unwrap().combat.phase = Phase::Lost;
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::GameOver);
    assert!(matches!(app.session.pending_save(), Some(SaveOp::Clear)));
    // Leaving one for the menu keeps it, for Continue.
    let mut app = App::new(seed());
    app.session.drop_pending_save();
    ch(&mut app, 'q');
    ch(&mut app, 'm');
    assert!(matches!(app.session.pending_save(), Some(SaveOp::Write(_))));
    assert!(app.session.resume.is_some());
    // Starting another puts a new one in its place.
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Enter);
    assert!(matches!(app.session.pending_save(), Some(SaveOp::Write(_))));
}

#[test]
pub(crate) fn a_menu_without_a_saved_run_has_no_continue() {
    let mut app = App::main_menu(seed());
    let text = render(&mut app);
    assert!(!text.contains("Continue run"), "{text}");
    assert!(text.contains("Start run"), "{text}");
}
