//! UI tests: render screens into an in-memory terminal, drive them with
//! keyboard and mouse events, and fuzz with random input.

use gloam_core::combat::Phase;
use gloam_core::seed::Seed;
use gloam_tui::app::{App, Hit, Screen};
use gloam_tui::view;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{
    Event, KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use ratatui::Terminal;

const W: u16 = 150;
const H: u16 = 40;

fn seed() -> Seed {
    "K7QM-X2PA".parse().unwrap()
}

/// Draw the app and return the screen as text.
fn render_at(app: &mut App, w: u16, h: u16) -> String {
    let mut terminal = Terminal::new(TestBackend::new(w, h)).unwrap();
    terminal.draw(|f| view::draw(app, f)).unwrap();
    let buf = terminal.backend().buffer();
    let mut out = String::new();
    for y in 0..h {
        for x in 0..w {
            out.push_str(buf[(x, y)].symbol());
        }
        out.push('\n');
    }
    out
}

fn render(app: &mut App) -> String {
    render_at(app, W, H)
}

fn key(app: &mut App, code: KeyCode) {
    app.handle_event(&Event::Key(KeyEvent::new(code, KeyModifiers::NONE)));
}

fn ch(app: &mut App, c: char) {
    key(app, KeyCode::Char(c));
}

fn mouse(app: &mut App, kind: MouseEventKind, x: u16, y: u16) {
    app.handle_event(&Event::Mouse(MouseEvent {
        kind,
        column: x,
        row: y,
        modifiers: KeyModifiers::NONE,
    }));
}

fn click(app: &mut App, x: u16, y: u16) {
    mouse(app, MouseEventKind::Down(MouseButton::Left), x, y);
}

/// Center of the region registered for `hit` in the last render.
fn center_of(app: &App, hit: Hit) -> (u16, u16) {
    let r = app
        .hits
        .iter()
        .rev()
        .find(|h| h.hit == hit)
        .unwrap_or_else(|| panic!("no region for {hit:?}"))
        .rect;
    (r.x + r.width / 2, r.y + r.height / 2)
}

fn click_hit(app: &mut App, hit: Hit) {
    let (x, y) = center_of(app, hit);
    click(app, x, y);
}

/// Get through the ancient and into the first fight.
fn into_fight(app: &mut App) {
    key(app, KeyCode::Enter); // ancient: first boon
    assert_eq!(app.screen(), Screen::Map);
    key(app, KeyCode::Enter); // first available node
    assert_eq!(app.screen(), Screen::Combat);
}

// ---- rendering ----------------------------------------------------------

#[test]
fn too_small_terminals_get_a_message() {
    let mut app = App::new(seed());
    let text = render_at(&mut app, 100, 30);
    assert!(text.contains("Terminal too small"), "{text}");
    assert!(text.contains("150x40"));
    assert!(app.hits.is_empty());
}

#[test]
fn the_top_bar_shows_the_seed() {
    let mut app = App::new(seed());
    let text = render(&mut app);
    assert!(text.contains("K7QM-X2PA"), "{text}");
    assert!(text.contains("GLOAM"));
    assert!(text.contains("Pale Wick"));
}

#[test]
fn the_ancient_screen_lists_the_boons() {
    let mut app = App::new(seed());
    assert_eq!(app.screen(), Screen::Ancient);
    let text = render(&mut app);
    assert!(text.contains(app.run.ancient.name()), "{text}");
    assert!(text.contains(app.run.ancient.greeting()), "{text}");
    for b in &app.run.offers {
        assert!(text.contains(&b.name()), "{} missing\n{text}", b.name());
    }
    let choices = app
        .hits
        .iter()
        .filter(|h| matches!(h.hit, Hit::Choice(_)))
        .count();
    assert_eq!(choices, app.run.offers.len());
}

#[test]
fn the_map_shows_nodes_and_registers_the_available_ones() {
    let mut app = App::new(seed());
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.screen(), Screen::Map);
    let text = render(&mut app);
    assert!(text.contains("Choose your path"), "{text}");
    assert!(text.contains("Act 1"));
    assert!(text.contains("[B]"), "boss node missing\n{text}");
    let nodes = app
        .hits
        .iter()
        .filter(|h| matches!(h.hit, Hit::Node(_)))
        .count();
    assert_eq!(nodes, app.available_nodes().len());
    assert!(nodes >= 2);
}

#[test]
fn the_combat_screen_shows_everything_you_need() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    let text = render(&mut app);
    assert!(text.contains("The Haunter"), "{text}");
    assert!(text.contains("End Turn"));
    assert!(text.contains("Energy"));
    assert!(text.contains("Draw "));
    let ui = app.combat.as_ref().unwrap();
    for e in &ui.combat.enemies {
        assert!(
            text.contains(e.kind.name()),
            "{} missing\n{text}",
            e.kind.name()
        );
    }
    for card in &ui.combat.hand {
        assert!(
            text.contains(card.id.def().name),
            "{} missing\n{text}",
            card.id.def().name
        );
    }
    assert!(text.contains("Attack") || text.contains("Defend") || text.contains("Debuff"));
    let hits = &app.hits;
    let cards = hits
        .iter()
        .filter(|h| matches!(h.hit, Hit::Card(_)))
        .count();
    assert_eq!(cards, ui.combat.hand.len());
    assert!(hits.iter().any(|h| h.hit == Hit::EndTurn));
    let enemies = hits
        .iter()
        .filter(|h| matches!(h.hit, Hit::Enemy(_)))
        .count();
    assert_eq!(enemies, ui.combat.enemies.len());
}

#[test]
fn a_full_hand_of_ten_fits_without_overlap() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    {
        let ui = app.combat.as_mut().unwrap();
        let card = ui.combat.hand[0];
        ui.combat.hand = vec![card; 10];
    }
    render(&mut app);
    let mut rects: Vec<_> = app
        .hits
        .iter()
        .filter(|h| matches!(h.hit, Hit::Card(_)))
        .map(|h| h.rect)
        .collect();
    assert_eq!(rects.len(), 10);
    rects.sort_by_key(|r| r.x);
    for pair in rects.windows(2) {
        assert!(pair[0].right() <= pair[1].x, "cards overlap");
    }
    assert!(rects.last().unwrap().right() <= W);
}

#[test]
fn the_selected_card_is_raised() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    render(&mut app);
    let hand_len = app.combat.as_ref().unwrap().combat.hand.len();
    let before: Vec<u16> = (0..hand_len)
        .map(|i| {
            let (_, y) = center_of(&app, Hit::Card(i));
            y
        })
        .collect();
    assert!(before.windows(2).all(|w| w[0] == w[1]));
    // Selection is drawn raised: find the top border row of the selected card.
    let text = render(&mut app);
    let rows: Vec<&str> = text.lines().collect();
    let hand_top = app
        .hits
        .iter()
        .find(|h| h.hit == Hit::Card(0))
        .unwrap()
        .rect
        .y as usize;
    // Row hand_top holds the raised card's border; others start one row lower.
    assert!(rows[hand_top].contains('╭'), "{}", rows[hand_top]);
    assert_eq!(
        rows[hand_top].matches('╭').count(),
        1,
        "only the selected card is raised"
    );
    let others = app.combat.as_ref().unwrap().combat.hand.len() - 1;
    assert_eq!(rows[hand_top + 1].matches('╭').count(), others);
}

// ---- keyboard -----------------------------------------------------------

#[test]
fn keyboard_plays_a_whole_fight_turn() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    let start_hand = app.combat.as_ref().unwrap().combat.hand.len();
    // Move right, then back left: stays in range.
    key(&mut app, KeyCode::Right);
    key(&mut app, KeyCode::Left);
    key(&mut app, KeyCode::Left);
    assert_eq!(app.combat.as_ref().unwrap().selected, 0);
    ch(&mut app, '3');
    assert_eq!(app.combat.as_ref().unwrap().selected, 2);
    ch(&mut app, '9'); // past the end of a 7-card hand clamps
    assert_eq!(app.combat.as_ref().unwrap().selected, start_hand - 1);

    ch(&mut app, '1');
    let first = app.combat.as_ref().unwrap().combat.hand[0].id;
    key(&mut app, KeyCode::Enter);
    // Attacks may need a target when several enemies are alive.
    if app.combat.as_ref().unwrap().targeting.is_some() {
        key(&mut app, KeyCode::Right);
        key(&mut app, KeyCode::Enter);
    }
    let ui = app.combat.as_ref().unwrap();
    assert!(
        ui.combat.hand.len() < start_hand || ui.combat.player.energy < 3,
        "playing {first:?} should have an effect"
    );
    // Cards like Fade ask for a discard; answer it before ending the turn.
    while matches!(
        app.combat.as_ref().unwrap().combat.phase,
        Phase::Discarding { .. }
    ) {
        key(&mut app, KeyCode::Enter);
    }
    ch(&mut app, 'e');
    assert_eq!(app.combat.as_ref().unwrap().combat.turn, 2);
}

#[test]
fn escape_cancels_targeting() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    // Find an attack and make sure there are multiple enemies.
    let ui = app.combat.as_mut().unwrap();
    if ui.combat.enemies.len() < 2 {
        return;
    }
    let idx = ui
        .combat
        .hand
        .iter()
        .position(|c| c.id == gloam_core::card::CardId::Cut);
    let Some(idx) = idx else { return };
    ui.select(idx);
    key(&mut app, KeyCode::Enter);
    assert!(app.combat.as_ref().unwrap().targeting.is_some());
    let text = render(&mut app);
    assert!(text.contains("Choose a target"), "{text}");
    key(&mut app, KeyCode::Esc);
    assert!(app.combat.as_ref().unwrap().targeting.is_none());
}

#[test]
fn q_and_ctrl_c_quit() {
    let mut app = App::new(seed());
    ch(&mut app, 'q');
    assert!(app.quit);
    let mut app = App::new(seed());
    app.handle_event(&Event::Key(KeyEvent::new(
        KeyCode::Char('c'),
        KeyModifiers::CONTROL,
    )));
    assert!(app.quit);
}

#[test]
fn the_deck_overlay_opens_and_closes() {
    let mut app = App::new(seed());
    key(&mut app, KeyCode::Enter);
    ch(&mut app, 'd');
    assert!(app.overlay);
    let text = render(&mut app);
    let title = format!("Your deck ({})", app.run.deck.len());
    assert!(text.contains(&title), "{title} missing\n{text}");
    assert!(
        text.contains(" x Cut") && text.contains(" x Shroud"),
        "{text}"
    );
    // Other keys are ignored while it is open.
    key(&mut app, KeyCode::Enter);
    assert!(!app.overlay);
    assert_eq!(app.screen(), Screen::Map);
}

#[test]
fn combat_overlay_shows_the_piles() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    ch(&mut app, 'd');
    let text = render(&mut app);
    assert!(text.contains("Draw pile"), "{text}");
    assert!(text.contains("Discard pile"));
    assert!(text.contains("Exhausted"));
    key(&mut app, KeyCode::Esc);
    assert!(!app.overlay);
}

#[test]
fn map_keys_choose_and_enter_a_node() {
    let mut app = App::new(seed());
    key(&mut app, KeyCode::Enter);
    let n = app.available_nodes().len();
    key(&mut app, KeyCode::Right);
    assert_eq!(app.cursor, 1.min(n - 1));
    key(&mut app, KeyCode::Left);
    assert_eq!(app.cursor, 0);
    key(&mut app, KeyCode::Left);
    assert_eq!(app.cursor, 0, "cursor stops at the edge");
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.screen(), Screen::Combat);
}

// ---- mouse --------------------------------------------------------------

#[test]
fn clicking_a_boon_chooses_it() {
    let mut app = App::new(seed());
    render(&mut app);
    click_hit(&mut app, Hit::Choice(1));
    assert_eq!(app.screen(), Screen::Map);
    assert!(app.run.offers.is_empty());
}

#[test]
fn hovering_a_menu_entry_moves_the_cursor() {
    let mut app = App::new(seed());
    render(&mut app);
    let (x, y) = center_of(&app, Hit::Choice(2));
    mouse(&mut app, MouseEventKind::Moved, x, y);
    assert_eq!(app.cursor, 2);
}

#[test]
fn clicking_a_map_node_enters_it() {
    let mut app = App::new(seed());
    key(&mut app, KeyCode::Enter);
    render(&mut app);
    click_hit(&mut app, Hit::Node(1));
    assert_eq!(app.screen(), Screen::Combat);
    let second = app.run.map.start_nodes()[1];
    assert_eq!(app.run.position, Some(second));
}

#[test]
fn hovering_a_card_selects_it() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    render(&mut app);
    let (x, y) = center_of(&app, Hit::Card(3));
    mouse(&mut app, MouseEventKind::Moved, x, y);
    assert_eq!(app.combat.as_ref().unwrap().selected, 3);
}

#[test]
fn clicking_a_card_plays_it() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    {
        // Make card 0 a Shroud so it needs no target.
        let ui = app.combat.as_mut().unwrap();
        ui.combat.hand[0].id = gloam_core::card::CardId::Shroud;
    }
    render(&mut app);
    click_hit(&mut app, Hit::Card(0));
    let ui = app.combat.as_ref().unwrap();
    assert_eq!(ui.combat.player.block, 5);
}

#[test]
fn clicking_a_card_then_an_enemy_attacks_it() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    {
        let ui = app.combat.as_mut().unwrap();
        ui.combat.hand[0].id = gloam_core::card::CardId::Cut;
        if ui.combat.enemies.len() < 2 {
            return;
        }
    }
    render(&mut app);
    click_hit(&mut app, Hit::Card(0));
    assert!(app.combat.as_ref().unwrap().targeting.is_some());
    render(&mut app);
    let last = app.combat.as_ref().unwrap().combat.enemies.len() - 1;
    let hp = app.combat.as_ref().unwrap().combat.enemies[last].hp;
    click_hit(&mut app, Hit::Enemy(last));
    let ui = app.combat.as_ref().unwrap();
    assert!(ui.targeting.is_none());
    assert!(ui.combat.enemies[last].hp < hp);
}

#[test]
fn right_click_cancels_targeting() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    {
        let ui = app.combat.as_mut().unwrap();
        ui.combat.hand[0].id = gloam_core::card::CardId::Cut;
        if ui.combat.enemies.len() < 2 {
            return;
        }
    }
    render(&mut app);
    click_hit(&mut app, Hit::Card(0));
    mouse(&mut app, MouseEventKind::Down(MouseButton::Right), 5, 5);
    assert!(app.combat.as_ref().unwrap().targeting.is_none());
}

#[test]
fn clicking_end_turn_ends_the_turn() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    render(&mut app);
    click_hit(&mut app, Hit::EndTurn);
    assert_eq!(app.combat.as_ref().unwrap().combat.turn, 2);
}

#[test]
fn the_scroll_wheel_moves_the_selection() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    mouse(&mut app, MouseEventKind::ScrollDown, 10, 10);
    assert_eq!(app.combat.as_ref().unwrap().selected, 1);
    mouse(&mut app, MouseEventKind::ScrollUp, 10, 10);
    assert_eq!(app.combat.as_ref().unwrap().selected, 0);
}

#[test]
fn clicks_on_nothing_do_nothing() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    render(&mut app);
    let turn = app.combat.as_ref().unwrap().combat.turn;
    click(&mut app, 0, 0);
    click(&mut app, W - 1, H - 1);
    assert_eq!(app.combat.as_ref().unwrap().combat.turn, turn);
}

// ---- whole runs ---------------------------------------------------------

/// Press whatever keys make progress. Returns false when the run is over.
fn bot_step(app: &mut App) -> bool {
    match app.screen() {
        Screen::GameOver => return false,
        Screen::Ancient | Screen::Map | Screen::Rewards | Screen::Rest | Screen::ActComplete => {
            key(app, KeyCode::Enter)
        }
        Screen::Shop => {
            // Walk to the last entry (Leave) and take it.
            for _ in 0..20 {
                key(app, KeyCode::Down);
            }
            key(app, KeyCode::Enter);
        }
        Screen::Combat => {
            let ui = app.combat.as_mut().unwrap();
            if ui.is_over() || ui.targeting.is_some() {
                key(app, KeyCode::Enter);
            } else {
                let discarding = matches!(ui.combat.phase, Phase::Discarding { .. });
                let pick = (0..ui.combat.hand.len()).find(|&i| discarding || ui.combat.can_play(i));
                match pick {
                    Some(i) => {
                        ui.select(i);
                        key(app, KeyCode::Enter);
                    }
                    None => ch(app, 'e'),
                }
            }
        }
    }
    true
}

#[test]
fn a_bot_can_play_through_fights_rewards_rests_and_shops() {
    let mut fights_won = 0;
    let mut screens = std::collections::HashSet::new();
    for n in 0..8u64 {
        let mut app = App::new(Seed::from_bits(n));
        let mut before = app.screen();
        for step in 0..6000 {
            screens.insert(app.screen());
            if step % 40 == 0 {
                render(&mut app);
            }
            if !bot_step(&mut app) {
                break;
            }
            let after = app.screen();
            if before != Screen::Rewards && after == Screen::Rewards {
                fights_won += 1;
            }
            before = after;
        }
    }
    assert!(fights_won >= 8, "the bot only won {fights_won} fights");
    for s in [
        Screen::Ancient,
        Screen::Map,
        Screen::Combat,
        Screen::Rewards,
    ] {
        assert!(screens.contains(&s), "never saw {s:?}");
    }
}

#[test]
fn every_screen_renders_at_the_minimum_size() {
    // Run several seeds far enough to see every kind of screen and render
    // each one at exactly 150x40.
    let mut seen = std::collections::HashSet::new();
    for n in 0..16u64 {
        let mut app = App::new(Seed::from_bits(n));
        for step in 0..4000 {
            seen.insert(app.screen());
            if step % 8 == 0 {
                render(&mut app);
            }
            if !bot_step(&mut app) {
                seen.insert(app.screen());
                render(&mut app);
                break;
            }
        }
    }
    for s in [
        Screen::GameOver,
        Screen::Combat,
        Screen::Ancient,
        Screen::Rewards,
        Screen::Map,
    ] {
        assert!(seen.contains(&s), "never reached {s:?}");
    }
}

#[test]
fn losing_shows_the_game_over_screen_with_the_seed() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    app.combat.as_mut().unwrap().combat.player.hp = 1;
    // End turns until the enemies kill us.
    for _ in 0..50 {
        if app.combat.as_ref().is_none_or(|c| c.is_over()) {
            break;
        }
        ch(&mut app, 'e');
    }
    let text = render(&mut app);
    assert!(text.contains("DEFEATED"), "{text}");
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.screen(), Screen::GameOver);
    let text = render(&mut app);
    assert!(text.contains("Your run ends"), "{text}");
    assert!(text.contains("K7QM-X2PA"));
    key(&mut app, KeyCode::Enter);
    assert!(app.quit);
}

// ---- fuzz ---------------------------------------------------------------

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

fn random_event(rng: &mut Rng) -> Event {
    let codes = [
        KeyCode::Enter,
        KeyCode::Esc,
        KeyCode::Left,
        KeyCode::Right,
        KeyCode::Up,
        KeyCode::Down,
        KeyCode::Tab,
        KeyCode::Backspace,
        KeyCode::Char(' '),
        KeyCode::Char('e'),
        KeyCode::Char('d'),
        KeyCode::Char('h'),
        KeyCode::Char('j'),
        KeyCode::Char('k'),
        KeyCode::Char('l'),
        KeyCode::Char('1'),
        KeyCode::Char('5'),
        KeyCode::Char('9'),
        KeyCode::Char('0'),
        KeyCode::Char('x'),
    ];
    match rng.below(4) {
        0 | 1 => Event::Key(KeyEvent::new(
            codes[rng.below(codes.len() as u64) as usize],
            KeyModifiers::NONE,
        )),
        2 => {
            let kind = match rng.below(5) {
                0 => MouseEventKind::Down(MouseButton::Left),
                1 => MouseEventKind::Down(MouseButton::Right),
                2 => MouseEventKind::Moved,
                3 => MouseEventKind::ScrollUp,
                _ => MouseEventKind::ScrollDown,
            };
            Event::Mouse(MouseEvent {
                kind,
                column: rng.below(W as u64 + 10) as u16,
                row: rng.below(H as u64 + 10) as u16,
                modifiers: KeyModifiers::NONE,
            })
        }
        _ => Event::Resize(W, H),
    }
}

#[test]
fn random_input_never_panics() {
    for n in 0..6u64 {
        let mut app = App::new(Seed::from_bits(n * 7919));
        let mut rng = Rng(0x9E37_79B9_7F4A_7C15 ^ (n + 1));
        for step in 0..1500 {
            // Never let `q` end the run early; the fuzz keys avoid it, but a
            // quit flag would make the rest meaningless.
            assert!(!app.quit);
            render(&mut app);
            let ev = random_event(&mut rng);
            app.handle_event(&ev);
            if app.screen() == Screen::GameOver && step > 100 {
                // Restart so fuzzing keeps exercising live screens.
                app = App::new(Seed::from_bits(n * 7919 + step));
            }
        }
    }
}

#[test]
fn rendering_odd_sizes_never_panics() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    for (w, h) in [
        (0, 0),
        (1, 1),
        (10, 3),
        (149, 39),
        (150, 39),
        (151, 41),
        (300, 80),
    ] {
        render_at(&mut app, w, h);
    }
}
