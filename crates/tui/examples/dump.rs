//! Print what each screen looks like as plain text; `--color` adds ANSI colors.
//!
//! Usage: cargo run -p gloam --example dump -- [SEED] [--color] [SCREEN...]
//! Screens: ancient map combat rewards rest shop groups anim (default: all).

use std::sync::atomic::{AtomicBool, Ordering};

use gloam_core::seed::Seed;
use gloam_tui::app::App;
use gloam_tui::view;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::style::{Color, Modifier};

/// Set by `--color`: print ANSI escapes for the colors and text styles.
static COLOR: AtomicBool = AtomicBool::new(false);

/// The SGR codes (`;`-separated) that select `c` as a foreground or background.
fn sgr(c: Color, bg: bool) -> Option<String> {
    let (base, bright) = if bg { (40, 100) } else { (30, 90) };
    let n = |i: u8| Some((base + i).to_string());
    let b = |i: u8| Some((bright + i).to_string());
    match c {
        Color::Reset => None,
        Color::Black => n(0),
        Color::Red => n(1),
        Color::Green => n(2),
        Color::Yellow => n(3),
        Color::Blue => n(4),
        Color::Magenta => n(5),
        Color::Cyan => n(6),
        Color::Gray => n(7),
        Color::DarkGray => b(0),
        Color::LightRed => b(1),
        Color::LightGreen => b(2),
        Color::LightYellow => b(3),
        Color::LightBlue => b(4),
        Color::LightMagenta => b(5),
        Color::LightCyan => b(6),
        Color::White => b(7),
        Color::Rgb(r, g, bl) => Some(format!("{};2;{r};{g};{bl}", if bg { 48 } else { 38 })),
        Color::Indexed(i) => Some(format!("{};5;{i}", if bg { 48 } else { 38 })),
    }
}

/// The escape that sets exactly this look, starting from a reset.
fn escape(fg: Color, bg: Color, m: Modifier) -> String {
    let mut codes = vec!["0".to_string()];
    for (flag, code) in [
        (Modifier::BOLD, "1"),
        (Modifier::DIM, "2"),
        (Modifier::ITALIC, "3"),
        (Modifier::UNDERLINED, "4"),
        (Modifier::REVERSED, "7"),
        (Modifier::CROSSED_OUT, "9"),
    ] {
        if m.contains(flag) {
            codes.push(code.to_string());
        }
    }
    codes.extend(sgr(fg, false));
    codes.extend(sgr(bg, true));
    format!("\x1b[{}m", codes.join(";"))
}

fn text(app: &mut App) -> String {
    let (w, h) = (gloam_tui::MIN_WIDTH, gloam_tui::MIN_HEIGHT);
    let mut terminal = Terminal::new(TestBackend::new(w, h)).unwrap();
    terminal.draw(|f| view::draw(app, f)).unwrap();
    let buf = terminal.backend().buffer();
    let color = COLOR.load(Ordering::Relaxed);
    let mut out = String::new();
    for y in 0..h {
        if !color {
            let line: String = (0..w).map(|x| buf[(x, y)].symbol().to_string()).collect();
            out.push_str(line.trim_end());
            out.push('\n');
            continue;
        }
        let mut last = None;
        for x in 0..w {
            let cell = &buf[(x, y)];
            let look = (cell.fg, cell.bg, cell.modifier);
            if last != Some(look) {
                out.push_str(&escape(look.0, look.1, look.2));
                last = Some(look);
            }
            out.push_str(cell.symbol());
        }
        out.push_str("\x1b[0m\n");
    }
    out
}

fn press(app: &mut App, code: KeyCode) {
    app.handle_event(&Event::Key(KeyEvent::new(code, KeyModifiers::NONE)));
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let seed = match args.first().map(|s| s.parse::<Seed>()) {
        Some(Ok(s)) => {
            args.remove(0);
            s
        }
        _ => "K7QM-X2PA".parse().unwrap(),
    };
    if let Some(i) = args.iter().position(|a| a == "--color") {
        args.remove(i);
        COLOR.store(true, Ordering::Relaxed);
    }
    let want = |name: &str| args.is_empty() || args.iter().any(|a| a == name);

    if want("title") || want("library") {
        let mut menu = App::main_menu(seed);
        if want("title") {
            println!("=== title ===\n{}", text(&mut menu));
        }
        if want("library") {
            press(&mut menu, KeyCode::Char('2'));
            press(&mut menu, KeyCode::Enter);
            println!("=== library cards ===\n{}", text(&mut menu));
            press(&mut menu, KeyCode::Char('2'));
            println!("=== library relics ===\n{}", text(&mut menu));
            press(&mut menu, KeyCode::Char('3'));
            println!("=== library enemies ===\n{}", text(&mut menu));
            press(&mut menu, KeyCode::Char('4'));
            println!("=== library ancients ===\n{}", text(&mut menu));
        }
    }
    if args.iter().any(|a| a == "ancient") {
        use gloam_core::ancient::Ancient;
        for who in Ancient::ALL {
            let mut app = App::new(seed);
            app.session.run.ancient = who;
            println!("=== ancient: {} ===\n{}", who.name(), text(&mut app));
        }
    }
    // Every ancient's emblem and every boss's map icon, as plain text (run it in a
    // terminal with a Nerd Font to see the glyphs).
    if args.iter().any(|a| a == "art") {
        use gloam_core::ancient::Ancient;
        use gloam_core::encounter::EncounterId;
        for who in Ancient::ALL {
            println!("=== {} ===", who.name());
            for (cells, _) in gloam_tui::art::emblem(who) {
                println!("  |{cells}|");
            }
            for boss in EncounterId::bosses(who) {
                let (cells, _) = gloam_tui::art::boss_icon(*boss).unwrap();
                println!("  {:<18} |{cells}|", boss.name());
            }
        }
    }
    if args.iter().any(|a| a == "newrun") {
        let mut menu = App::main_menu(seed);
        press(&mut menu, KeyCode::Enter);
        println!("=== start run: haunter ===\n{}", text(&mut menu));
        press(&mut menu, KeyCode::Right);
        println!("=== start run: keeper ===\n{}", text(&mut menu));
    }
    if args.iter().any(|a| a == "anim") {
        use gloam_core::card::{CardId, haunter_starter_deck};
        use gloam_core::combat::Combat;
        use gloam_core::encounter::EncounterId;
        use gloam_core::enemy::EnemyKind;
        use gloam_core::rewards::RoomKind;
        let mut app = App::new(seed);
        app.session.run.offers.clear();
        let combat = Combat::new(
            seed,
            0,
            &haunter_starter_deck(),
            70,
            70,
            &[EnemyKind::MireLeech, EnemyKind::RotHound],
        );
        app.session.combat = Some(gloam_middle::combat_session::CombatSession::new(
            combat,
            RoomKind::Normal,
            EncounterId::LeechPair,
        ));
        app.set_anim_speed(gloam_tui::anim::AnimSpeed::Normal);
        app.handle_event(&Event::Mouse(ratatui::crossterm::event::MouseEvent {
            kind: ratatui::crossterm::event::MouseEventKind::Moved,
            column: 0,
            row: 0,
            modifiers: KeyModifiers::NONE,
        }));
        let _ = text(&mut app);
        for step in 0..12 {
            app.tick(100);
            if step % 4 == 3 {
                println!(
                    "=== dealing at {} ms ===\n{}",
                    app.anim.now(),
                    text(&mut app)
                );
            } else {
                let _ = text(&mut app);
            }
        }
        for _ in 0..30 {
            app.tick(100);
            let _ = text(&mut app);
        }
        {
            let c = &mut app.session.combat.as_mut().unwrap().combat;
            c.hand[0].id = CardId::Cut;
            c.enemies[0].hp = 40;
        }
        let _ = text(&mut app);
        press(&mut app, KeyCode::Enter);
        press(&mut app, KeyCode::Enter);
        for step in 0..8 {
            app.tick(90);
            if step == 2 || step == 5 {
                println!(
                    "=== playing a card at {} ms ===\n{}",
                    app.anim.now(),
                    text(&mut app)
                );
            } else {
                let _ = text(&mut app);
            }
        }
    }
    if args.iter().any(|a| a == "shop") {
        use gloam_core::run::Room;
        use gloam_core::seed::Stream;
        use gloam_core::shop::Shop;
        let mut app = App::new(seed);
        app.session.run.offers.clear();
        app.session.run.gold = 400;
        app.session.run.stats.spent = 120;
        let mut rng = seed.stream_n(Stream::Shop, 1);
        app.session.run.room = Some(Room::Shop(Shop::roll(
            gloam_core::character::Character::Haunter,
            &app.session.run.relics,
            1,
            2,
            0,
            &mut rng,
        )));
        let _ = app.session.run.buy_card(2);
        let looks = [
            (0, "nothing"),
            (1, "a card"),
            (5, "a relic"),
            (7, "card removal"),
            (8, "the register"),
        ];
        for (at, what) in looks {
            app.cursor = at;
            press(&mut app, KeyCode::Down);
            press(&mut app, KeyCode::Up);
            app.cursor = at;
            app.tick(1000);
            println!("=== shop, looking at {what} ===\n{}", text(&mut app));
        }
    }
    if args.iter().any(|a| a == "groups") {
        use gloam_core::card::haunter_starter_deck;
        use gloam_core::combat::Combat;
        use gloam_core::encounter::EncounterId;
        use gloam_core::rewards::RoomKind;
        for enc in EncounterId::ALL {
            let mut app = App::new(seed);
            app.session.run.offers.clear();
            let combat = Combat::new(seed, 0, &haunter_starter_deck(), 70, 70, enc.enemies());
            app.session.combat = Some(gloam_middle::combat_session::CombatSession::new(
                combat,
                RoomKind::Normal,
                enc,
            ));
            println!("=== {} ===\n{}", enc.name(), text(&mut app));
        }
    }
    let mut app = App::new(seed);
    if want("ancient") {
        println!("=== ancient ===\n{}", text(&mut app));
    }
    press(&mut app, KeyCode::Enter);
    if want("map") {
        println!("=== map ===\n{}", text(&mut app));
    }
    if args.iter().any(|a| a == "history") {
        let mut h = App::main_menu(seed);
        text(&mut h);
        h.cursor = 3;
        press(&mut h, KeyCode::Enter);
        let rows = (1..=40)
            .map(|i| gloam_middle::save::RunSummary {
                id: i,
                finished_at: 1_766_052_120 + i * 86_400,
                seed: format!("K7QM-{i:04}"),
                won: i % 3 == 0,
                score: 100 * i,
                secs: 600 + i as u64 * 17,
                act: 1 + (i as u32 % 3),
                rooms: 10 + i as u32,
                enemies: 12,
                elites: 2,
                bosses: 1,
                hp: 20,
                max_hp: 70,
                gold: 120,
                mode: gloam_core::run::RunMode::Normal,
                lines: vec![("Rooms climbed".into(), "20 x 10".into(), 200)],
                deck: vec![
                    ("Cut".into(), false),
                    ("Cut".into(), false),
                    ("Sting".into(), true),
                ],
                relics: vec!["Hollow Lantern".into()],
                log: Default::default(),
                rules: String::new(),
                rules_rev: 0,
            })
            .collect();
        h.set_history(rows);
        println!("=== history ===\n{}", text(&mut h));
    }
    if args.iter().any(|a| a == "event") {
        use gloam_core::event_room::{EventId, EventRoom};
        use gloam_core::run::Room;
        let mut e = App::new(seed);
        e.session.run.offers.clear();
        e.session.run.room = Some(Room::Event(EventRoom {
            id: EventId::KnuckleboneHag,
            result: None,
        }));
        println!("=== event ===\n{}", text(&mut e));
        press(&mut e, KeyCode::Enter);
        println!("=== event, after ===\n{}", text(&mut e));
        let mut s = App::new(seed);
        s.session.run.offers.clear();
        s.session.run.room = Some(Room::Event(EventRoom {
            id: EventId::WickShrine,
            result: None,
        }));
        press(&mut s, KeyCode::Enter);
        println!("=== shrine, picking ===\n{}", text(&mut s));
    }
    if args.iter().any(|a| a == "deck") {
        press(&mut app, KeyCode::Char('d'));
        press(&mut app, KeyCode::Char('f'));
        press(&mut app, KeyCode::Char('s'));
        println!("=== deck, attacks by name ===\n{}", text(&mut app));
        press(&mut app, KeyCode::Esc);
    }
    if args.iter().any(|a| a == "mapoverlay") {
        press(&mut app, KeyCode::Char('m'));
        println!("=== map overlay ===\n{}", text(&mut app));
        press(&mut app, KeyCode::Esc);
    }
    if want("quit") {
        press(&mut app, KeyCode::Char('q'));
        println!("=== quit dialog ===\n{}", text(&mut app));
        press(&mut app, KeyCode::Char('n'));
    }
    press(&mut app, KeyCode::Enter);
    if want("combat") {
        println!("=== combat ===\n{}", text(&mut app));
    }
    if want("target") {
        if let Some(ui) = app.session.combat.as_mut() {
            ui.combat.enemies[0]
                .statuses
                .add(gloam_core::status::Status::Vulnerable, 1);
            ui.combat
                .player
                .statuses
                .add(gloam_core::status::Status::Strength, 1);
            ui.combat_mut().hand[0].id = gloam_core::card::CardId::Cut;
            ui.select(0);
        }
        press(&mut app, KeyCode::Enter);
        println!(
            "=== target (aiming a Cut at a Vulnerable enemy, with +1 Strength) ===\n{}",
            text(&mut app)
        );
        press(&mut app, KeyCode::Esc);
    }
    // Win the fight quickly to see rewards.
    if let Some(ui) = app.session.combat.as_mut() {
        for e in &mut ui.combat.enemies {
            e.hp = 1;
        }
    }
    for _ in 0..80 {
        let Some(ui) = app.session.combat.as_mut() else {
            break;
        };
        if ui.is_over() {
            break;
        }
        if ui.combat.phase == gloam_core::combat::Phase::PickingIncense {
            let slot = ui
                .combat
                .incense
                .iter()
                .position(|i| i.is_some_and(|i| i.reach() != gloam_core::incense::Reach::Ally))
                .unwrap_or(0);
            ui.pick_incense(slot);
            continue;
        }
        let discarding = matches!(
            ui.combat.phase,
            gloam_core::combat::Phase::Discarding { .. }
                | gloam_core::combat::Phase::Choosing { .. }
                | gloam_core::combat::Phase::PickingCard { .. }
        );
        if ui.targeting.is_some() || discarding {
            press(&mut app, KeyCode::Enter);
        } else if let Some(i) = (0..ui.combat.hand.len()).find(|&i| ui.combat.can_play(i)) {
            ui.select(i);
            press(&mut app, KeyCode::Enter);
        } else {
            press(&mut app, KeyCode::Char('e'));
        }
    }
    press(&mut app, KeyCode::Enter);
    if want("rewards") {
        println!("=== rewards ===\n{}", text(&mut app));
        // The card picker over the spoils.
        press(&mut app, KeyCode::Down);
        press(&mut app, KeyCode::Enter);
        println!("=== rewards: choosing a card ===\n{}", text(&mut app));
        press(&mut app, KeyCode::Esc);
    }
    // Skip, and come back to the map with the rewards still on offer.
    press(&mut app, KeyCode::Esc);
    if want("mapskip") {
        println!("=== map after skipping rewards ===\n{}", text(&mut app));
    }
}
