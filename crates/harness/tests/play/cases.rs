use gloam_harness::{GameFile, INTENTS_CHANGED};
use gloam_core::character::Character;
use gloam_core::seed::Seed;
use gloam_middle::command::Command;
use gloam_middle::session::Screen;

fn seed() -> Seed {
    "3JTR-5BWM".parse().unwrap()
}

/// What a very simple player would do next, as a command.
fn next_command(g: &Game) -> String {
    let session = g.session();
    match session.screen() {
        Screen::Combat => {
            let ui = session.combat.as_ref().unwrap();
            if ui.is_over() {
                return "continue".into();
            }
            if matches!(
                ui.combat.phase,
                gloam_core::combat::Phase::Discarding { .. }
            ) {
                return "discard 1".into();
            }
            if ui.offered().is_some() {
                return "choose 1".into();
            }
            if matches!(
                ui.combat.phase,
                gloam_core::combat::Phase::PickingCard { .. }
            ) {
                return "pick 1".into();
            }
            if ui.combat.phase == gloam_core::combat::Phase::PickingIncense {
                let slot = ui
                    .combat
                    .incense
                    .iter()
                    .position(|i| i.is_some_and(|i| i.reach() != gloam_core::incense::Reach::Ally))
                    .map_or(1, |s| s + 1);
                return format!("pick {slot}");
            }
            let n = (0..ui.combat.hand.len()).find(|&i| ui.combat.can_play(i));
            match n {
                Some(i) => {
                    let target = ui.combat.living_enemies().first().map_or(0, |&e| e) + 1;
                    format!("play {} {target}", i + 1)
                }
                None => "end".into(),
            }
        }
        Screen::Map => "node 1".into(),
        // Onward, the last entry: the rewards before it lead back here.
        Screen::ActComplete => format!("choose {}", session.entries().len()),
        Screen::QuickPool => {
            // Toggle three cards, then set out.
            if session.quick_selected.len() >= 3 {
                "choose done".into()
            } else {
                let n = (0..session.run.quick_pool.len())
                    .find(|i| !session.quick_selected.contains(i))
                    .unwrap();
                format!("choose {}", n + 1)
            }
        }
        Screen::QuickShop => {
            // Take what is on offer that can be taken, then leave.
            // The shop stays open after the third pick: it is for the player to leave.
            if session.picking.is_some() {
                // A deck card for an offer: the first one, shown, then confirmed.
                return "choose 1".into();
            }
            let entries = session.entries();
            let taken = entries
                .iter()
                .filter(|e| e.title.starts_with("TAKEN"))
                .count();
            match entries
                .iter()
                .position(|e| matches!(e.choice, Command::TakeOffer(_)) && e.enabled)
            {
                Some(i) if taken < 3 => format!("choose {}", i + 1),
                _ => "choose leave".into(),
            }
        }
        screen => {
            let entries = session.entries();
            let leave = matches!(screen, Screen::Shop | Screen::Rest);
            let n = if leave {
                entries.len()
            } else {
                // Not an incense with no slot for it: that needs a discard first.
                entries
                    .iter()
                    .position(|e| e.enabled && !e.detail.contains("incense is full"))
                    .unwrap_or(0)
                    + 1
            };
            format!("choose {n}")
        }
    }
}

fn play_out(character: Character) -> Game {
    finish_game(Game::new(seed(), character))
}

fn play_out_quick(character: Character) -> Game {
    finish_game(Game::new_with_mode(seed(), character, "quick").unwrap())
}

fn finish_game(mut g: Game) -> Game {
    for _ in 0..6000 {
        if g.is_over() {
            return g;
        }
        let c = next_command(&g);
        if let Err(e) = g.apply(&c) {
            // A choice that can't be taken: try the next one, or give up on a loop.
            let _ = e;
            assert!(
                g.apply("choose 1").is_ok() || g.apply("end anyway").is_ok(),
                "stuck on {c}"
            );
        }
    }
    g
}

#[test]
fn a_whole_run_can_be_played_with_commands_alone() {
    for who in Character::ALL {
        let g = play_out(who);
        assert!(g.is_over() || g.session().run.dead, "{who:?} never ended");
        let result = g.result();
        println!("{result}");
        assert!(result.starts_with("RESULT {"), "{result}");
        assert!(
            result.contains(&format!("\"seed\":\"{}\"", seed())),
            "{result}"
        );
        assert!(g.session().run.stats.rooms >= 1, "{who:?} fought nothing");
    }
}

/// The run of `g` played back from its log, which the same head start (`boost` HP) is given.
fn replayed(g: &Game, boost: i32) -> gloam_core::run::Run {
    let run = &g.session().run;
    let mut replayer =
        gloam_core::run::Replayer::new(run.seed, run.character, run.mode, &run.log);
    replayer.run.hp += boost;
    replayer.run.max_hp += boost;
    while replayer
        .step()
        .unwrap_or_else(|e| panic!("{e}\n{}", g.view()))
        .is_some()
    {}
    replayer.finish()
}

fn same_run(a: &gloam_core::run::Run, b: &gloam_core::run::Run, who: &str) {
    assert_eq!(
        serde_json::to_value(a).unwrap(),
        serde_json::to_value(b).unwrap(),
        "{who}"
    );
}

#[test]
fn a_run_played_by_commands_replays_from_its_log() {
    for who in Character::ALL {
        for g in [play_out(who), play_out_quick(who)] {
            let run = &g.session().run;
            assert!(run.log_complete && !run.log.is_empty(), "{who:?}");
            same_run(run, &replayed(&g, 0), &format!("{who:?}"));
        }
    }
}

#[test]
fn a_run_that_goes_all_the_way_replays_from_its_log() {
    for who in Character::ALL {
        for mode in ["normal", "quick"] {
            let mut g = Game::new_with_mode(seed(), who, mode).unwrap();
            g.session_mut().run.hp += 5000;
            g.session_mut().run.max_hp += 5000;
            let g = finish_game(g);
            let run = &g.session().run;
            assert!(run.won, "{who:?} {mode}");
            same_run(run, &replayed(&g, 5000), &format!("{who:?} {mode}"));
        }
    }
}

#[test]
fn a_game_file_plays_back_to_the_same_game() {
    for who in Character::ALL {
        let g = play_out(who);
        let text = serde_json::to_string(&g.file).unwrap();
        let again = Game::load(serde_json::from_str::<GameFile>(&text).unwrap()).unwrap();
        assert_eq!(g.view(), again.view(), "{who:?}");
        assert_eq!(g.result(), again.result(), "{who:?}");
        assert_eq!(g.file.commands, again.file.commands, "{who:?}");
    }
}

#[test]
fn a_whole_quick_run_can_be_played_with_commands_alone() {
    for who in Character::ALL {
        let mut g = Game::new_with_mode(seed(), who, "quick").unwrap();
        g.apply("choose 1").unwrap();
        assert_eq!(g.session().screen(), Screen::QuickPool, "{who:?}");
        for n in 1..=3 {
            g.apply(&format!("choose {n}")).unwrap();
        }
        g.apply("choose done").unwrap();
        assert_eq!(g.session().screen(), Screen::Map, "{who:?}");
        let g = finish_game(g);
        assert!(
            g.is_over() || g.session().run.dead,
            "{who:?} never ended\n{}",
            g.view()
        );
        let result = g.result();
        println!("{result}");
        assert!(
            result.contains("\"outcome\":\"won\"") || result.contains("\"outcome\":\"lost\""),
            "{result}"
        );
        assert!(g.session().run.stats.rooms >= 1, "{who:?} fought nothing");
    }
}

#[test]
fn a_sturdy_bot_plays_all_three_quick_acts_for_every_character() {
    for who in Character::ALL {
        let mut g = Game::new_with_mode(seed(), who, "quick").unwrap();
        // The simple bot would die early; make it too sturdy to, so it reaches the end.
        g.session_mut().run.max_hp = 9999;
        g.session_mut().run.hp = 9999;
        let mut acts_seen = std::collections::BTreeSet::new();
        let mut act_complete_screens = 0;
        for _ in 0..20_000 {
            if g.is_over() {
                break;
            }
            // Keep it standing, even through a fight the simple bot plays badly.
            g.session_mut().run.hp = 9999;
            if let Some(ui) = g.session_mut().combat.as_mut()
                && ui.combat.player.hp > 0
            {
                ui.combat.player.hp = 9999;
            }
            acts_seen.insert(g.session().run.act);
            if g.session().screen() == Screen::ActComplete {
                act_complete_screens += 1;
            }
            let c = next_command(&g);
            if g.apply(&c).is_err() {
                assert!(
                    g.apply("choose 1").is_ok() || g.apply("end anyway").is_ok(),
                    "{who:?} stuck on {c}\n{}",
                    g.view()
                );
            }
        }
        assert!(g.is_over(), "{who:?} never ended\n{}", g.view());
        assert!(!g.session().run.dead, "{who:?} died\n{}", g.view());
        assert!(g.session().run.won, "{who:?}");
        assert_eq!(g.session().run.stats.bosses, 3, "{who:?}");
        assert_eq!(acts_seen.into_iter().collect::<Vec<_>>(), vec![1, 2, 3]);
        assert!(act_complete_screens >= 2, "{who:?}");
        assert!(g.result().contains("\"outcome\":\"won\""), "{}", g.result());
    }
}

#[test]
fn a_quick_game_file_plays_back_the_same() {
    for who in Character::ALL {
        let g = play_out_quick(who);
        assert_eq!(g.file.mode, "quick");
        let text = serde_json::to_string(&g.file).unwrap();
        let again = Game::load(serde_json::from_str::<GameFile>(&text).unwrap()).unwrap();
        assert_eq!(g.view(), again.view(), "{who:?}");
        assert_eq!(g.result(), again.result(), "{who:?}");
        assert_eq!(g.file.commands, again.file.commands, "{who:?}");
    }
}

#[test]
fn an_old_game_file_with_no_mode_is_a_normal_run() {
    let old = r#"{"seed":"3JTR-5BWM","character":"The Keeper","commands":[]}"#;
    let file: GameFile = serde_json::from_str(old).unwrap();
    assert_eq!(file.mode, "normal");
    assert!(Game::load(file).is_ok());
}

#[test]
fn show_lists_the_pool_and_the_offers() {
    let mut g = Game::new_with_mode(seed(), Character::Witch, "quick").unwrap();
    g.apply("choose 1").unwrap();
    let v = g.view();
    assert!(v.contains("QuickPool"), "{v}");
    assert!(
        v.contains("20. ") && v.contains("21. Confirm") && !v.contains("22. "),
        "{v}"
    );
    assert!(v.contains("Confirm (0/3)"), "{v}");
    g.apply("choose 2").unwrap();
    assert!(g.view().contains("2. [x] "), "{}", g.view());
    g.apply("choose 2").unwrap();
    assert!(!g.view().contains("[x]"));
    g.apply("choose done").unwrap();
    assert!(g.session().screen() == Screen::Map);
    // Get to the shop by playing on.
    for _ in 0..6000 {
        if g.session().screen() == Screen::QuickShop || g.is_over() {
            break;
        }
        let c = next_command(&g);
        if g.apply(&c).is_err() {
            let _ = g.apply("choose 1");
        }
    }
    if g.session().screen() == Screen::QuickShop {
        let v = g.view();
        assert!(v.contains("QuickShop") && v.contains("6. "), "{v}");
        g.apply("choose 1").ok();
        assert!(g.view().contains("TAKEN") || g.session().screen() != Screen::QuickShop);
        g.apply("choose leave").ok();
    }
}

#[test]
fn the_map_of_a_quick_run_lists_its_floors() {
    let mut g = Game::new_with_mode(seed(), Character::Haunter, "quick").unwrap();
    let m = g.apply("map").unwrap();
    assert!(
        m.contains(" 1: ") && m.contains(" 7: ") && !m.contains(" 8: "),
        "{m}"
    );
}

#[test]
fn the_start_says_what_to_do() {
    let g = Game::new(seed(), Character::Keeper);
    let v = g.view();
    assert!(
        v.contains("The Keeper") && v.contains(&seed().to_string()),
        "{v}"
    );
    assert!(v.contains("1. ") && v.contains("choose N"), "{v}");
}

#[test]
fn bad_commands_say_why_and_change_nothing() {
    let mut g = Game::new(seed(), Character::Haunter);
    let before = g.view();
    for (cmd, want) in [
        ("play 1", "not in a fight"),
        ("end", "not in a fight"),
        ("node 1", "not on the map"),
        ("choose 0", "option 1 to"),
        ("choose 99", "option 1 to"),
        ("choose x", "not a number"),
        ("dance", "unknown command"),
    ] {
        let e = g.apply(cmd).unwrap_err();
        assert!(e.contains(want), "{cmd}: {e}");
    }
    assert_eq!(g.view(), before);
    assert!(
        g.file.commands.is_empty(),
        "only commands that worked are kept"
    );
}

#[test]
fn looking_changes_nothing_and_is_not_kept() {
    let mut g = Game::new(seed(), Character::Keeper);
    for c in ["deck", "relics", "map", "help", "piles", "log"] {
        assert!(g.apply(c).is_ok(), "{c}");
    }
    assert!(g.file.commands.is_empty());
    assert!(g.apply("deck").unwrap().contains("Deck (12)"));
    assert!(g.apply("map").unwrap().contains("boss"));
}

#[test]
fn help_lists_pick_and_borrowed_hand() {
    let mut g = Game::new(seed(), Character::Keeper);
    let h = g.apply("help").unwrap();
    assert!(h.contains("pick H|S"), "{h}");
    assert!(h.contains("Borrowed Hand"), "{h}");
}

#[test]
fn fights_list_hands_and_enemies_and_ask_for_targets() {
    let mut g = Game::new(seed(), Character::Keeper);
    g.apply("choose 1").unwrap(); // the ancient's gift: a relic
    g.apply("node 1").unwrap();
    let v = g.view();
    assert!(
        v.contains("Enemies:") && v.contains("Hand:") && v.contains("next:"),
        "{v}"
    );
    assert!(v.contains("Energy") && v.contains("Piles: draw"), "{v}");
    // An attack says what it would do to each living enemy.
    assert!(v.contains("[damage vs 1:"), "{v}");
    // A card that needs a target, with several enemies, asks which.
    let ui = g.session().combat.as_ref().unwrap();
    let aimed = (0..ui.combat.hand.len())
        .find(|&i| ui.combat.hand[i].def().target == gloam_core::card::CardTarget::Enemy)
        .map(|i| i + 1);
    if let Some(h) = aimed {
        let many = ui.combat.living_enemies().len() > 1;
        let r = g.apply(&format!("play {h}"));
        assert_eq!(r.is_err(), many, "{r:?}");
        if many {
            assert!(g.apply(&format!("play {h} 99")).is_err());
            assert!(
                g.session().combat.as_ref().unwrap().targeting.is_none(),
                "left aiming"
            );
        }
    }
}

#[test]
fn incense_is_listed_burned_thrown_and_dropped_by_command() {
    use gloam_core::incense::IncenseId;
    let mut g = Game::new(seed(), Character::Haunter);
    assert!(g.apply("incense").unwrap().contains("1. (empty)"));
    assert!(g.view().contains("incense: [- | - | -]"));
    g.apply("choose 1").unwrap();
    g.apply("node 1").unwrap();
    {
        let held = &mut g.session_mut().combat.as_mut().unwrap().combat.incense;
        *held = [
            Some(IncenseId::Stone),
            Some(IncenseId::Needle),
            Some(IncenseId::Hex),
        ];
    }
    let v = g.view();
    assert!(
        v.contains("Incense:") && v.contains("Stone Incense (burn)"),
        "{v}"
    );
    assert!(v.contains("Needle Incense (throw)"), "{v}");
    assert!(g.apply("incense").unwrap().contains("2. Needle Incense"));
    // The right word for each.
    assert!(g.apply("throw 1").unwrap_err().contains("burn 1"));
    assert!(g.apply("burn 2").unwrap_err().contains("throw 2"));
    assert!(g.apply("burn 4").unwrap_err().contains("slot 1 to 3"));
    let before = g.session().combat.as_ref().unwrap().combat.player.block;
    let said = g.apply("burn 1").unwrap();
    assert!(said.contains("You burn Stone Incense"), "{said}");
    // 14, plus whatever the ancient's gift adds to Block gained.
    assert!(g.session().combat.as_ref().unwrap().combat.player.block >= before + 14);
    assert!(g.apply("burn 1").unwrap_err().contains("empty"));
    // A thrown one needs its target when there is more than one enemy.
    let many = g
        .session()
        .combat
        .as_ref()
        .unwrap()
        .combat
        .living_enemies()
        .len()
        > 1;
    let r = g.apply("throw 2");
    assert_eq!(r.is_err(), many, "{r:?}");
    let said = g.apply("throw 2 1").unwrap();
    assert!(said.contains("You throw Needle Incense at"), "{said}");
    assert!(g.apply("drop 3").unwrap().contains("discard Hex Incense"));
    assert!(g.view().contains("incense: [- | - | -]"));
    // These commands are kept in the game's file, so it plays back.
    assert_eq!(g.file.commands.len(), 5);
}

#[test]
fn the_result_follows_the_fight_it_is_in() {
    let mut g = Game::new(seed(), Character::Keeper);
    g.apply("choose 1").unwrap();
    g.apply("node 1").unwrap();
    let before = g.result();
    assert!(before.contains(r#""outcome":"ongoing""#), "{before}");
    // Hurt in the fight: the result reads the fight's HP, as the header does.
    g.session_mut().combat.as_mut().unwrap().combat.player.hp = 5;
    let r = g.result();
    assert!(r.contains(r#""hp":5"#), "{r}");
    assert!(g.view().contains("HP 5/"), "{}", g.view());
    // A lost fight is a lost run, before you press continue.
    g.session_mut().combat.as_mut().unwrap().combat.player.hp = 0;
    g.session_mut().combat.as_mut().unwrap().combat.phase = gloam_core::combat::Phase::Lost;
    let r = g.result();
    assert!(
        r.contains(r#""outcome":"lost""#) && r.contains(r#""hp":0"#),
        "{r}"
    );
}

#[test]
fn a_card_to_discard_and_a_card_to_play_are_told_apart() {
    use gloam_core::combat::Phase;
    let mut g = Game::new(seed(), Character::Haunter);
    g.apply("choose 1").unwrap();
    g.apply("node 1").unwrap();
    let hand = g.session().combat.as_ref().unwrap().combat.hand.len();
    assert!(hand >= 2);
    // Nothing is being asked: discard is refused, not played.
    let e = g.apply("discard 1").unwrap_err();
    assert!(e.contains("nothing to discard"), "{e}");
    assert_eq!(g.session().combat.as_ref().unwrap().combat.hand.len(), hand);
    // The game is asking: play is refused, not taken as the card to discard.
    g.session_mut().combat.as_mut().unwrap().combat.phase = Phase::Discarding { count: 1 };
    let e = g.apply("play 1").unwrap_err();
    assert!(e.contains("discard 1, not play"), "{e}");
    assert_eq!(g.session().combat.as_ref().unwrap().combat.hand.len(), hand);
    g.apply("discard 1").unwrap();
    assert_eq!(
        g.session().combat.as_ref().unwrap().combat.hand.len(),
        hand - 1
    );
}

#[test]
fn an_incense_that_offers_cards_waits_for_choose() {
    use gloam_core::incense::IncenseId;
    let mut g = Game::new(seed(), Character::Haunter);
    g.apply("choose 1").unwrap();
    g.apply("node 1").unwrap();
    g.session_mut().combat.as_mut().unwrap().combat.incense[0] = Some(IncenseId::Talon);
    let hand = g.session().combat.as_ref().unwrap().combat.hand.len();
    g.apply("burn 1").unwrap();
    let v = g.view();
    assert!(v.contains("Do: choose N (1-3)"), "{v}");
    assert!(v.contains("Offered"), "{v}");
    for cmd in [
        "end",
        "end anyway",
        "play 1",
        "discard 1",
        "burn 2",
        "drop 1",
    ] {
        let e = g.apply(cmd).unwrap_err();
        assert!(e.contains("choose a card first: choose N"), "{cmd}: {e}");
    }
    assert!(g.apply("choose 4").is_err());
    let gloam_core::combat::Phase::Choosing { choices } =
        g.session().combat.as_ref().unwrap().combat.phase
    else {
        panic!("not choosing");
    };
    g.apply("choose 2").unwrap();
    let c = &g.session().combat.as_ref().unwrap().combat;
    assert_eq!(c.hand.len(), hand + 1);
    assert_eq!(c.hand.last().unwrap().id, choices[1]);
    assert!(!g.view().contains("Offered"));
}

#[test]
fn a_card_that_changes_what_an_enemy_will_do_says_so() {
    use gloam_core::card::{Card, CardId};
    use gloam_core::status::Status;
    let setup = |strength: i32| {
        let mut g = Game::new(seed(), Character::Haunter);
        g.apply("choose 1").unwrap();
        g.apply("node 1").unwrap();
        let c = &mut g.session_mut().combat.as_mut().unwrap().combat;
        c.hand = vec![
            Card {
                uid: 900,
                id: CardId::Sting,
                upgraded: false,
            },
            Card {
                uid: 901,
                id: CardId::Shroud,
                upgraded: false,
            },
        ];
        // Something that attacks, so Weak changes the number.
        c.enemies[0].intent = gloam_core::enemy::mire_leech::BITE;
        c.enemies[0].statuses.add(Status::Strength, strength);
        c.player.energy = 3;
        g
    };
    // Weak takes a lot off a strong attack: a new plan, and a batch would stop here.
    let said = setup(10).apply("play 1 1").unwrap();
    assert!(said.contains(INTENTS_CHANGED), "{said}");
    // A small move is mentioned, but it is not a new plan.
    let said = setup(0).apply("play 1 1").unwrap();
    assert!(
        said.contains("intents moved a little") && !said.contains(INTENTS_CHANGED),
        "{said}"
    );
    // A card that changes nothing about them says nothing.
    let said = setup(0).apply("play 2").unwrap();
    assert!(!said.contains("intents"), "{said}");
}

#[test]
fn the_deck_is_listed_in_the_order_a_card_is_picked_from() {
    let mut g = Game::new(seed(), Character::Keeper);
    let text = g.apply("deck").unwrap();
    for (i, c) in g.session().run.deck.iter().enumerate() {
        assert!(text.contains(&format!("{:>2}. ", i + 1)), "{text}");
        let _ = c;
    }
    let first = text.lines().nth(1).unwrap();
    assert!(first.trim_start().starts_with("1. "), "{first}");
}

#[test]
fn a_failed_command_is_printed_on_the_screen_not_only_on_stderr() {
    let dir = std::env::temp_dir().join(format!("gloam-play-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("g.json");
    let exe = env!("CARGO_BIN_EXE_gloam-play");
    let run = |args: &[&str]| std::process::Command::new(exe).args(args).output().unwrap();
    let f = file.to_str().unwrap();
    assert!(
        run(&["new", f, "--seed", "8TCQ-2NHJ", "--character", "haunter"])
            .status
            .success()
    );
    let out = run(&["do", f, "choose 1", "play 1", "choose 1"]);
    let _ = std::fs::remove_dir_all(&dir);
    assert!(!out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("! stopped at play 1") && stdout.contains("did not run"),
        "{stdout}"
    );
}

#[test]
fn a_batch_stops_before_a_numbered_choose_when_the_lines_have_moved() {
    let dir = std::env::temp_dir().join(format!("gloam-play-lines-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("g.json");
    let exe = env!("CARGO_BIN_EXE_gloam-play");
    let run = |args: &[&str]| std::process::Command::new(exe).args(args).output().unwrap();
    let f = file.to_str().unwrap();
    assert!(
        run(&["new", f, "--seed", "8TCQ-2NHJ", "--character", "haunter"])
            .status
            .success()
    );
    // The first `choose 1` opens a list of cards: the lines are not the ones the player
    // read, so the second `choose 1` must not run on them.
    let out = run(&["do", f, "choose 1", "choose 1"]);
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(
        stdout.contains("! paused: the screen's lines changed") && stdout.contains("did not run"),
        "{stdout}"
    );
    let result = run(&["result", f]);
    let said = String::from_utf8_lossy(&result.stdout).to_string();
    assert!(said.contains("\"commands\":1"), "{said}");
    // A word names its line whatever the numbers do, so it goes on.
    let again = run(&["do", f, "choose leave", "choose gold"]);
    let _ = std::fs::remove_dir_all(&dir);
    let stdout = String::from_utf8_lossy(&again.stdout).to_string();
    assert!(!stdout.contains("paused"), "{stdout}");
}

#[test]
fn ending_with_playable_cards_asks_first_and_anyway_ends() {
    let mut g = Game::new(seed(), Character::Haunter);
    g.apply("choose 1").unwrap();
    g.apply("node 1").unwrap();
    // A card that costs Energy is in hand and Energy is left.
    let c = &g.session().combat.as_ref().unwrap().combat;
    assert!((0..c.hand.len()).any(|i| c.can_play(i) && c.cost_of(&c.hand[i]) > 0));
    let e = g.apply("end").unwrap_err();
    assert!(
        e.contains("you can still play") && e.contains("end anyway"),
        "{e}"
    );
    assert_eq!(g.session().combat.as_ref().unwrap().combat.turn, 1);
    g.apply("end anyway").unwrap();
    assert_eq!(g.session().combat.as_ref().unwrap().combat.turn, 2);
    // Saved with the way it was said, and it plays back.
    assert_eq!(
        g.file.commands.last().map(String::as_str),
        Some("end anyway")
    );
    let again = Game::load(g.file.clone()).unwrap();
    assert_eq!(again.view(), g.view());
    // An older file that says plain `end` with cards left still plays back.
    let mut old = g.file.clone();
    *old.commands.last_mut().unwrap() = "end".to_string();
    assert!(Game::load(old).is_ok());
}

#[test]
fn buy_gray_buys_the_shops_gray_card_by_its_own_number() {
    use gloam_core::run::Room;
    use gloam_core::seed::Stream;
    use gloam_core::shop::Shop;
    let mut g = Game::new(seed(), Character::Haunter);
    assert!(g.apply("buy gray 1").unwrap_err().contains("not in a shop"));
    g.session_mut().run.offers.clear();
    g.session_mut().run.gold = 1000;
    let mut rng = seed().stream_n(Stream::Shop, 1);
    let relics = g.session().run.relics.clone();
    g.session_mut().run.room = Some(Room::Shop(Shop::roll(
        Character::Haunter,
        &relics,
        0,
        2,
        0,
        &mut rng,
    )));
    assert_eq!(g.session().screen(), Screen::Shop);
    let gray = match &g.session().run.room {
        Some(Room::Shop(s)) => s.gray.clone(),
        _ => unreachable!(),
    };
    for bad in [
        "buy gray 0",
        "buy gray 3",
        "buy gray",
        "buy relic 1",
        "buy gray x",
    ] {
        assert!(g.apply(bad).is_err(), "{bad}");
    }
    assert_eq!(g.session().run.gold, 1000, "nothing was bought");
    g.apply("buy gray 2").unwrap();
    assert_eq!(g.session().run.gold, 1000 - gray[1].price);
    assert_eq!(g.session().run.deck.last(), Some(&gray[1].item));
    assert!(g.view().contains("SOLD"), "{}", g.view());
    // Asking for it again does not charge twice.
    let _ = g.apply("buy gray 2");
    assert_eq!(g.session().run.gold, 1000 - gray[1].price);
    g.apply("buy gray 1").unwrap();
    assert_eq!(
        g.session().run.gold,
        1000 - gray[0].price - gray[1].price,
        "both bought, once each"
    );
}

#[test]
fn a_reward_can_be_chosen_by_name_so_the_numbers_do_not_matter() {
    let mut g = Game::new(seed(), Character::Haunter);
    g.apply("choose 1").unwrap();
    g.apply("node 1").unwrap();
    for e in g
        .session_mut()
        .combat
        .as_mut()
        .unwrap()
        .combat
        .enemies
        .iter_mut()
    {
        e.hp = 0;
    }
    // The fight ends when the turn does.
    g.apply("end anyway").unwrap();
    assert!(
        g.session().combat.as_ref().unwrap().is_over(),
        "{}",
        g.view()
    );
    g.apply("continue").unwrap();
    let before = g.session().run.gold;
    // The gold line is first; take it by name, and the card line moves up.
    g.apply("choose gold").unwrap();
    assert!(g.session().run.gold > before);
    assert!(
        g.apply("choose gold")
            .unwrap_err()
            .contains("no \"gold\" line")
    );
    assert!(
        g.apply("choose dance")
            .unwrap_err()
            .contains("not a number")
    );
    g.apply("choose leave").unwrap();
    assert_eq!(g.session().screen(), Screen::Map);
}

#[test]
fn what_a_move_puts_on_you_and_itself_is_in_the_intent() {
    let mut g = Game::new(seed(), Character::Haunter);
    g.apply("choose 1").unwrap();
    g.apply("node 1").unwrap();
    let mut seen = Vec::new();
    for mv in gloam_core::enemy::EnemyMove::all() {
        let c = &mut g.session_mut().combat.as_mut().unwrap().combat;
        c.enemies[0].kind = mv.owner();
        c.enemies[0].intent = mv;
        let view = g.view();
        seen.push(
            view.lines()
                .find(|l| l.starts_with(" 1. "))
                .unwrap()
                .to_string(),
        );
    }
    assert!(
        seen.iter().any(|l| l.contains("buffs itself (+")),
        "{seen:#?}"
    );
    assert!(
        seen.iter().any(|l| l.contains("debuffs you (+")),
        "{seen:#?}"
    );
    assert!(seen.iter().all(|l| !l.contains("()")), "{seen:#?}");
}

#[test]
fn pick_chooses_the_card_for_etching_needle() {
    use gloam_core::card::{Card, CardId};
    let mut g = Game::new(seed(), Character::Haunter);
    g.apply("choose 1").unwrap();
    g.apply("node 1").unwrap();
    let card = |uid, id| Card {
        uid,
        id,
        upgraded: false,
    };
    let c = &mut g.session_mut().combat.as_mut().unwrap().combat;
    c.hand = vec![
        card(900, CardId::EtchingNeedle),
        card(901, CardId::Cut),
        card(902, CardId::Cut),
    ];
    c.player.energy = 3;
    // Nothing to pick yet.
    let e = g.apply("pick 1").unwrap_err();
    assert!(e.contains("nothing to pick"), "{e}");
    g.apply("play 1").unwrap();
    let v = g.view();
    assert!(v.contains("pick H"), "{v}");
    // The other commands are refused, with the reason.
    for cmd in ["play 1 1", "discard 1", "end", "end anyway", "burn 1"] {
        let e = g.apply(cmd).unwrap_err();
        assert!(e.contains("pick"), "{cmd}: {e}");
    }
    let e = g.apply("pick 9").unwrap_err();
    assert!(e.contains("hand"), "{e}");
    g.apply("pick 2").unwrap();
    let c = &g.session().combat.as_ref().unwrap().combat;
    assert_eq!(c.phase, gloam_core::combat::Phase::PlayerTurn);
    assert_eq!(c.cost_of(&c.hand[1]), 0);
    assert_eq!(c.cost_of(&c.hand[0]), 1);
}

#[test]
fn pick_chooses_the_incense_for_second_breath() {
    use gloam_core::card::{Card, CardId};
    use gloam_core::incense::IncenseId;
    let mut g = Game::new(seed(), Character::Haunter);
    g.apply("choose 1").unwrap();
    g.apply("node 1").unwrap();
    let card = |uid, id| Card {
        uid,
        id,
        upgraded: false,
    };
    let c = &mut g.session_mut().combat.as_mut().unwrap().combat;
    c.hand = vec![card(900, CardId::SecondBreath), card(901, CardId::Cut)];
    c.incense = [Some(IncenseId::Stone), None, Some(IncenseId::Fervor)];
    c.player.energy = 3;
    let block = c.player.block;
    g.apply("play 1 1").unwrap();
    let v = g.view();
    assert!(v.contains("pick S"), "{v}");
    // The other commands are refused, with the reason.
    for cmd in ["play 1 1", "discard 1", "end", "end anyway", "burn 1"] {
        let e = g.apply(cmd).unwrap_err();
        assert!(e.contains("pick"), "{cmd}: {e}");
    }
    let e = g.apply("pick 2").unwrap_err();
    assert!(e.contains("empty"), "{e}");
    let e = g.apply("pick 9").unwrap_err();
    assert!(e.contains("slot"), "{e}");
    g.apply("pick 1").unwrap();
    let c = &g.session().combat.as_ref().unwrap().combat;
    assert_eq!(c.phase, gloam_core::combat::Phase::PlayerTurn);
    assert!(c.player.block > block, "Stone gave Block");
    assert_eq!(c.incense[0], Some(IncenseId::Stone), "kept");
}

#[test]
fn the_ancients_gray_card_relics_can_be_played_through_commands() {
    use gloam_core::ancient::{Boon, Gain};
    use gloam_core::relic::RelicId;
    // Pedlar's Coin: a 3-card choice as spoils, taken by number.
    let mut g = Game::new(seed(), Character::Haunter);
    g.session_mut().run.offers = vec![Boon::gift(Gain::Relic(RelicId::PedlarsCoin))];
    g.apply("choose 1").unwrap();
    let cards = g
        .session()
        .run
        .rewards
        .as_ref()
        .unwrap()
        .cards
        .clone()
        .unwrap();
    assert_eq!(cards.len(), 3);
    let decks = g.session().run.deck.len();
    g.apply("choose card").unwrap();
    g.apply("choose 2").unwrap();
    assert_eq!(g.session().run.deck.len(), decks + 1);
    assert_eq!(g.session().run.deck.last(), Some(&cards[1]));

    // Heirloom Locket: the deck picker opens, and a card is chosen by number.
    let mut g = Game::new(seed(), Character::Haunter);
    g.session_mut().run.offers = vec![Boon::gift(Gain::Relic(RelicId::HeirloomLocket))];
    g.apply("choose 1").unwrap();
    assert!(g.view().contains("Make which card Innate?"), "{}", g.view());
    assert!(g.apply("node 1").is_err(), "no walking on until it is done");
    g.apply("choose 3").unwrap();
    assert!(g.session().run.deck[2].innate);
    assert_eq!(g.session().run.innate_pending, 0);
    g.apply("node 1").unwrap();
    assert!(
        g.session()
            .combat
            .as_ref()
            .unwrap()
            .combat
            .hand
            .iter()
            .any(|c| c.uid == 2),
        "the card is in the opening hand"
    );
}

#[test]
fn an_event_says_its_story_and_what_came_of_the_choice() {
    use gloam_core::event_room::{EventId, EventRoom};
    use gloam_core::run::Room;
    let id = EventId::KnuckleboneHag;
    let mut g = Game::new(seed(), Character::Haunter);
    g.session_mut().run.offers.clear();
    g.session_mut().run.room = Some(Room::Event(EventRoom { id, result: None }));
    let view = g.view();
    assert!(
        view.contains(id.name()) && view.contains(id.story()),
        "the event names itself and tells its story: {view}"
    );
    // `Give blood` always pays and always gives: the command says both, and so does the screen.
    let said = g.apply("choose 2").unwrap();
    assert!(said.contains("You lose") && said.contains("You gain"), "{said}");
    let view = g.view();
    assert!(view.contains("You lose") && view.contains("You gain"), "{view}");
    // Leaving says nothing more.
    let said = g.apply("choose 1").unwrap();
    assert!(!said.contains("You gain"), "{said}");
}

#[test]
fn a_cost_that_rises_after_another_card_is_played_says_so() {
    use gloam_core::status::Status;
    let mut g = Game::new(seed(), Character::Haunter);
    g.apply("choose 1").unwrap();
    g.apply("node 1").unwrap();
    let plain = g.view();
    assert!(!plain.contains('\u{2192}'), "no discount, no marker: {plain}");
    let c = &mut g.session_mut().combat.as_mut().unwrap().combat;
    c.player.statuses.add(Status::FirstLight, 1);
    let view = g.view();
    // The 1-cost cards cost 0 now and 1 once another card is played.
    assert!(view.contains("[0\u{2192}1]"), "{view}");
}
