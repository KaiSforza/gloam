#[allow(unused_imports)]
use crate::{
    animation::*, common::*, events::*, events_more::*, fuzz::*, history::*, incense::*,
    keyboard::*, library_anim::*, menu_library::*, mouse::*, piles::*, pin::*, quick_play::*,
    render::*, run_end::*, shop::*, tooltips::*, upgrade_popup::*,
};

// ---- round 2: previews, colors, deck vs piles, rewards, map ---------------

pub(crate) fn render_buf(app: &mut App) -> Buffer {
    let mut terminal = Terminal::new(TestBackend::new(W, H)).unwrap();
    terminal.draw(|f| view::draw(app, f)).unwrap();
    terminal.backend().buffer().clone()
}

#[test]
pub(crate) fn the_biome_backdrops_are_dim_and_fade_above_the_hand() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    let mut palettes = Vec::new();
    for act in 1..=3 {
        app.session.run.act = act;
        let buffer = render_buf(&mut app);
        let edge = buffer[(8, 13)].bg;
        let Color::Rgb(r, g, b) = edge else {
            panic!("act {act} is missing its backdrop");
        };
        assert!((1..=72).contains(&r.max(g).max(b)), "act {act}: {edge:?}");
        palettes.push(edge);
        for y in 25..H {
            assert_eq!(buffer[(0, y)].bg, Color::Rgb(0, 0, 0), "row {y}");
        }
    }
    assert_ne!(palettes[0], palettes[1]);
    assert_ne!(palettes[1], palettes[2]);
    assert_ne!(palettes[0], palettes[2]);
}

#[test]
pub(crate) fn biome_backdrops_move_without_animating_the_bottom_controls() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    let side = |buffer: &Buffer| {
        (8..21)
            .flat_map(|y| (2..27).map(move |x| buffer[(x, y)].bg))
            .collect::<Vec<_>>()
    };
    for act in 1..=3 {
        app.session.run.act = act;
        app.set_anim_speed(AnimSpeed::Off);
        let still = render_buf(&mut app);
        app.tick(4_000);
        assert_eq!(side(&still), side(&render_buf(&mut app)));

        app.set_anim_speed(AnimSpeed::Normal);
        let before = render_buf(&mut app);
        app.tick(4_000);
        let after = render_buf(&mut app);
        assert_ne!(side(&before), side(&after), "act {act}");
        let bottom = usize::from(25 * W);
        assert_eq!(&before.content()[bottom..], &after.content()[bottom..]);
    }
}

/// How many cells show `symbol` in `color`.
pub(crate) fn count_fg(buf: &Buffer, symbol: &str, color: Color) -> usize {
    (0..H)
        .flat_map(|y| (0..W).map(move |x| (x, y)))
        .filter(|&(x, y)| buf[(x, y)].symbol() == symbol && buf[(x, y)].fg == color)
        .count()
}

pub(crate) fn set_hand(app: &mut App, cards: &[gloam_core::card::CardId]) {
    let ui = app.session.combat.as_mut().unwrap();
    ui.combat_mut().hand = cards
        .iter()
        .enumerate()
        .map(|(i, &id)| gloam_core::card::Card {
            uid: 900 + i as u32,
            id,
            upgraded: false,
        })
        .collect();
    ui.select(0);
}

/// Leave only enemy 0 alive.
pub(crate) fn only_first_enemy(app: &mut App) {
    let ui = app.session.combat.as_mut().unwrap();
    for e in ui.combat.enemies.iter_mut().skip(1) {
        e.hp = 0;
    }
}

#[test]
pub(crate) fn a_single_enemy_still_has_to_be_chosen() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    only_first_enemy(&mut app);
    set_hand(&mut app, &[gloam_core::card::CardId::Cut]);
    let hp = app.session.combat.as_ref().unwrap().combat.enemies[0].hp;
    key(&mut app, KeyCode::Enter);
    let ui = app.session.combat.as_ref().unwrap();
    assert!(ui.targeting.is_some(), "attacks always ask for a target");
    assert_eq!(ui.combat.enemies[0].hp, hp);
    key(&mut app, KeyCode::Enter);
    assert!(app.session.combat.as_ref().unwrap().combat.enemies[0].hp < hp);
}

#[test]
pub(crate) fn clicking_a_card_then_the_only_enemy_attacks_it() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    only_first_enemy(&mut app);
    set_hand(&mut app, &[gloam_core::card::CardId::Cut]);
    render(&mut app);
    click_hit(&mut app, Hit::Card(0));
    assert!(app.session.combat.as_ref().unwrap().targeting.is_some());
    render(&mut app);
    let hp = app.session.combat.as_ref().unwrap().combat.enemies[0].hp;
    click_hit(&mut app, Hit::Enemy(0));
    assert!(app.session.combat.as_ref().unwrap().combat.enemies[0].hp < hp);
}

#[test]
pub(crate) fn hovering_a_vulnerable_enemy_shows_the_real_damage_in_green() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    only_first_enemy(&mut app);
    app.session.combat.as_mut().unwrap().combat.enemies[0].hp = 40;
    app.session.combat.as_mut().unwrap().combat.enemies[0]
        .statuses
        .add(gloam_core::status::Status::Vulnerable, 1);
    set_hand(&mut app, &[gloam_core::card::CardId::Cut]);

    // Not aiming yet: the card shows its printed damage, no preview.
    let text = render(&mut app);
    assert!(!text.contains("Takes "), "{text}");
    assert!(text.contains("Deal 6"), "{text}");

    key(&mut app, KeyCode::Enter); // aim
    let text = render(&mut app);
    assert!(text.contains("Takes 9"), "{text}");
    assert!(text.contains("Deal 9"), "the card agrees\n{text}");
    let buf = render_buf(&mut app);
    assert!(
        count_fg(&buf, "9", theme::GOOD) >= 2,
        "the preview and the card's number are green"
    );

    // It really does 9.
    let hp = app.session.combat.as_ref().unwrap().combat.enemies[0].hp;
    key(&mut app, KeyCode::Enter);
    assert_eq!(
        app.session.combat.as_ref().unwrap().combat.enemies[0].hp,
        hp - 9
    );
}

#[test]
pub(crate) fn hovering_an_enemy_with_the_mouse_updates_the_preview() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    {
        let ui = app.session.combat.as_mut().unwrap();
        if ui.combat.enemies.len() < 2 {
            return;
        }
        ui.combat.enemies[1]
            .statuses
            .add(gloam_core::status::Status::Vulnerable, 1);
    }
    set_hand(&mut app, &[gloam_core::card::CardId::Cut]);
    render(&mut app);
    click_hit(&mut app, Hit::Card(0));
    let text = render(&mut app);
    assert!(text.contains("Takes 6"), "{text}");
    let (x, y) = center_of(&app, Hit::Enemy(1));
    mouse(&mut app, MouseEventKind::Moved, x, y);
    let text = render(&mut app);
    assert!(text.contains("Takes 9"), "{text}");
    assert!(
        !text.contains("Takes 6"),
        "only the hovered enemy previews\n{text}"
    );
}

#[test]
pub(crate) fn a_weakened_attacker_shows_red_and_a_strong_one_green() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, &[gloam_core::card::CardId::Cut]);

    app.session
        .combat
        .as_mut()
        .unwrap()
        .combat
        .player
        .statuses
        .add(gloam_core::status::Status::Strength, 2);
    let text = render(&mut app);
    assert!(text.contains("Deal 8"), "{text}");
    let buf = render_buf(&mut app);
    assert_eq!(count_fg(&buf, "8", theme::GOOD), 1);

    let ui = app.session.combat.as_mut().unwrap();
    ui.combat
        .player
        .statuses
        .add(gloam_core::status::Status::Strength, -2);
    ui.combat
        .player
        .statuses
        .add(gloam_core::status::Status::Weak, 1);
    let text = render(&mut app);
    assert!(text.contains("Deal 4"), "{text}");
    let buf = render_buf(&mut app);
    assert_eq!(count_fg(&buf, "4", theme::BAD), 1);
}

#[test]
pub(crate) fn block_numbers_follow_dexterity_and_frail() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, &[gloam_core::card::CardId::Shroud]);
    app.session
        .combat
        .as_mut()
        .unwrap()
        .combat
        .player
        .statuses
        .add(gloam_core::status::Status::Dexterity, 2);
    let text = render(&mut app);
    assert!(text.contains("Gain 7"), "{text}");
    let buf = render_buf(&mut app);
    assert!(count_fg(&buf, "7", theme::GOOD) >= 1);
}

#[test]
pub(crate) fn area_attacks_say_they_hit_all_enemies() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, &[gloam_core::card::CardId::Gale]);
    let text = render(&mut app);
    // The words may wrap onto two rows of the card.
    assert!(text.contains("ALL") && text.contains("enemies"), "{text}");
}

#[test]
pub(crate) fn deck_and_piles_have_separate_keys() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    let deck_len = app.session.run.deck.len();

    ch(&mut app, 'd');
    assert_eq!(app.session.ui.viewer.open, Some(Overlay::Deck));
    let text = render(&mut app);
    assert!(text.contains(&format!("Your deck ({deck_len})")), "{text}");
    assert!(!text.contains("Draw pile"), "{text}");
    key(&mut app, KeyCode::Esc);

    ch(&mut app, 'p');
    assert_eq!(app.session.ui.viewer.open, Some(Overlay::Piles));
    let text = render(&mut app);
    assert!(text.contains("Draw pile"), "{text}");
    assert!(!text.contains("Your deck"), "{text}");
    // p toggles it closed again.
    ch(&mut app, 'p');
    assert_eq!(app.session.ui.viewer.open, None);
}

#[test]
pub(crate) fn piles_only_exist_in_combat() {
    let mut app = App::new(seed());
    key(&mut app, KeyCode::Enter);
    ch(&mut app, 'p');
    assert_eq!(app.session.ui.viewer.open, None);
}

#[test]
pub(crate) fn the_pile_and_deck_counts_are_clickable() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    render(&mut app);
    click_hit(&mut app, Hit::Pile(PileKind::Draw));
    assert_eq!(app.session.ui.viewer.open, Some(Overlay::Piles));
    click(&mut app, 2, 0); // away from the cards closes it
    assert_eq!(app.session.ui.viewer.open, None);
    render(&mut app);
    click_hit(&mut app, Hit::Deck);
    assert_eq!(app.session.ui.viewer.open, Some(Overlay::Deck));
}

#[test]
pub(crate) fn a_pile_opens_on_the_tab_that_was_clicked() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    for (kind, tab) in [
        (PileKind::Draw, 0),
        (PileKind::Discard, 1),
        (PileKind::Exhaust, 2),
    ] {
        render(&mut app);
        if !app.hits.iter().any(|h| h.hit == Hit::Pile(kind)) {
            continue; // the exhaust pile only shows once it has cards
        }
        click_hit(&mut app, Hit::Pile(kind));
        assert_eq!(app.session.ui.viewer.open, Some(Overlay::Piles));
        assert_eq!(app.session.ui.viewer.tab, tab, "{kind:?}");
        click(&mut app, 2, 0);
    }
}

#[test]
pub(crate) fn the_end_turn_button_is_big() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    let text = render(&mut app);
    assert!(text.contains("End Turn"), "{text}");
    let r = app
        .hits
        .iter()
        .find(|h| h.hit == Hit::EndTurn)
        .expect("end turn region")
        .rect;
    assert_eq!(r.height, 3, "{r:?}");
    assert!(
        r.width >= 10 && r.width <= 14,
        "narrower than it was: {r:?}"
    );
    assert!(r.right() <= W && r.bottom() <= H);
    // It is drawn with the round edging, and says only what it does.
    let rows: Vec<&str> = text.lines().collect();
    assert!(rows[r.y as usize].contains('🯮'), "{}", rows[r.y as usize]);
    let middle = rows[r.y as usize + 1];
    assert!(
        middle.contains("End Turn") && !middle.contains("(e)"),
        "{middle}"
    );
}

#[test]
pub(crate) fn the_controls_row_holds_draw_energy_and_the_piles_with_no_words() {
    use gloam_tui::icons;
    let mut app = App::new(seed());
    into_fight(&mut app);
    let text = render(&mut app);
    let a = &app.anchors;
    // One row, three tall, for all of them.
    assert_eq!(a.draw_pile.y, a.discard_pile.y);
    assert_eq!(a.draw_pile.height, 3);
    assert!(a.draw_pile.x < 3, "{:?}", a.draw_pile);
    let end = app
        .hits
        .iter()
        .find(|h| h.hit == Hit::EndTurn)
        .unwrap()
        .rect;
    assert!(a.discard_pile.right() < end.x);
    let energy = app.hits.iter().find(|h| h.hit == Hit::Energy).unwrap().rect;
    assert_eq!((energy.width, energy.height), (5, 3));
    assert!(energy.x >= a.draw_pile.right() && energy.y == a.draw_pile.y);
    let rows: Vec<&str> = text.lines().collect();
    assert!(rows[energy.y as usize + 1].contains("3/3"));
    let row = rows[a.draw_pile.y as usize..a.draw_pile.bottom() as usize].join("\n");
    for word in ["Draw", "Discard", "Energy", "Exhaust"] {
        assert!(!row.contains(word), "{word} is not written\n{row}");
    }
    let draw = app.session.combat.as_ref().unwrap().combat.draw.len();
    assert!(text.contains(&format!("{} {draw}", icons::DRAW)), "{text}");
}

#[test]
pub(crate) fn spent_energy_dims_its_box() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    render(&mut app);
    let energy = app.hits.iter().find(|h| h.hit == Hit::Energy).unwrap().rect;
    assert_ne!(fg_at(&mut app, energy.x, energy.y), theme::DIM);
    app.session.combat.as_mut().unwrap().combat.player.energy = 0;
    assert_eq!(fg_at(&mut app, energy.x, energy.y), theme::DIM);
}

#[test]
pub(crate) fn two_digit_energy_widens_its_box() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    app.session.combat.as_mut().unwrap().combat.player.energy = 10;
    let text = render(&mut app);
    let energy = app.hits.iter().find(|h| h.hit == Hit::Energy).unwrap().rect;
    assert_eq!(energy.width, 6);
    assert!(text.contains("10/3"), "{text}");
}

#[test]
pub(crate) fn a_taller_terminal_gives_its_extra_rows_to_the_stage() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    render(&mut app);
    let stage = app.anchors.center.height;
    let mut tall = Terminal::new(TestBackend::new(W, H + 10)).unwrap();
    tall.draw(|f| view::draw(&mut app, f)).unwrap();
    assert_eq!(app.anchors.center.height, stage + 10);
    // The controls row stays under the stage.
    assert_eq!(app.anchors.draw_pile.y, app.anchors.center.bottom());
}

#[test]
pub(crate) fn the_haunter_looks_spooky() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    let text = render(&mut app);
    assert!(text.contains("╲─◉╲"), "brow missing\n{text}");
    assert!(text.contains("╲────╯"), "muzzle missing\n{text}");
    let buf = render_buf(&mut app);
    let eye = gloam_tui::widgets::player_part_color(Character::Haunter, 'E');
    assert_eq!(count_fg(&buf, "◉", eye), 1, "one eye, seen from the side");
    let tatters = gloam_tui::widgets::player_part_color(Character::Haunter, 'T');
    assert!(count_fg(&buf, "·", tatters) >= 1, "wisps at the cloak hem");
}

#[test]
pub(crate) fn both_characters_are_drawn_in_many_colours_in_a_fight() {
    use gloam_tui::widgets::{Tone, player_lines};
    for who in Character::ALL {
        let mut app = App::new(seed());
        app.session.run = gloam_core::run::Run::with_character(seed(), who);
        // The ancient, then perhaps a card to take, then the map and the first room.
        for _ in 0..4 {
            if app.session.screen() == Screen::Map {
                break;
            }
            key(&mut app, KeyCode::Enter);
        }
        key(&mut app, KeyCode::Enter);
        assert_eq!(app.session.screen(), Screen::Combat);
        let buf = render_buf(&mut app);
        let screen: std::collections::HashSet<String> = (0..H)
            .flat_map(|y| (0..W).map(move |x| (x, y)))
            .filter(|&(x, y)| buf[(x, y)].symbol() != " ")
            .map(|(x, y)| format!("{:?}", buf[(x, y)].fg))
            .collect();
        let figure: std::collections::HashSet<String> = player_lines(who, Tone::Normal)
            .iter()
            .flat_map(|l| l.spans.iter().map(|s| format!("{:?}", s.style.fg.unwrap())))
            .collect();
        assert!(figure.len() >= 5, "{who:?}: only {figure:?}");
        for c in &figure {
            assert!(screen.contains(c), "{who:?}: {c} is not on the screen");
        }
    }
}

#[test]
pub(crate) fn a_hit_flashes_the_whole_figure_one_colour_and_the_unchosen_are_dim() {
    use gloam_tui::widgets::{Tone, player_lines};
    let colours = |who, tone| -> std::collections::HashSet<String> {
        player_lines(who, tone)
            .iter()
            .flat_map(|l| l.spans.iter().map(|s| format!("{:?}", s.style.fg)))
            .collect()
    };
    for who in Character::ALL {
        let flash = Color::Rgb(255, 0, 0);
        assert_eq!(colours(who, Tone::Flash(flash)).len(), 1, "{who:?}");
        let (dim, lit) = (colours(who, Tone::Dim), colours(who, Tone::Normal));
        assert!(dim.is_disjoint(&lit), "{who:?}: dimmed is not different");
    }
}

#[test]
pub(crate) fn the_map_uses_box_drawing_for_its_lines() {
    let mut app = App::new(seed());
    take_first_boon(&mut app);
    // Tall enough for the whole map, which scrolls on a 40-row screen.
    let text = render_at(&mut app, W, 80);
    // Only the map block (left of the side panel, below the top bar).
    let map: String = text
        .lines()
        .skip(1)
        .map(|l| l.chars().take(MAP_COLS).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n");
    for bad in ['/', '\\', '|', '[', ']'] {
        assert!(!map.contains(bad), "ASCII {bad:?} on the map\n{map}");
    }
    assert!(map.contains('│'), "{map}");
    assert!(
        map.contains('┌') || map.contains('┐') || map.contains('└') || map.contains('┘'),
        "{map}"
    );
    // The act's own boss, drawn from its icon.
    let (cells, _) = gloam_tui::art::boss_icon(app.session.run.act_boss()).unwrap();
    assert!(map.contains(cells), "boss icon {cells:?}\n{map}");
}

/// The map's frame, with its borders: 71 columns of map inside.
const MAP_COLS: usize = 73;

#[test]
pub(crate) fn the_boss_is_a_wide_icon_and_the_ancient_stands_at_the_foot_of_the_map() {
    let mut app = App::new(seed());
    take_first_boon(&mut app);
    let text = render_at(&mut app, W, 80);
    let boss = app.session.run.map.boss();
    let region = app
        .hits
        .iter()
        .find(|h| h.hit == Hit::MapNode(boss))
        .expect("the boss can be pointed at")
        .rect;
    // Its icon and a cell either side, a row above and below: a box to tap.
    assert_eq!((region.width, region.height), (9, 3));

    // The emblem is whole, inside the frame, and linked to the first rooms.
    let rows: Vec<&str> = text.lines().collect();
    let emblem = gloam_tui::art::emblem(app.session.run.ancient);
    let top = emblem[0].0.trim();
    let at = rows
        .iter()
        .position(|r| r.chars().take(MAP_COLS).collect::<String>().contains(top))
        .unwrap_or_else(|| panic!("no emblem\n{text}"));
    // Below the fifteenth floor: the top bar, the frame, then 63 rows of map.
    assert_eq!(at, 2 + 63, "the emblem is at the foot of the map");
    for (i, (cells, _)) in emblem.iter().enumerate() {
        let row: String = rows[at + i].chars().take(MAP_COLS).collect();
        assert!(row.contains(cells.trim()), "emblem row {i}: {row}");
    }
    // A line runs up from it to the first rooms.
    let link: String = rows[at - 1].chars().take(MAP_COLS).collect();
    assert!(
        link.contains('┴') || link.contains('│') || link.contains('┬'),
        "{link}"
    );
    // The map's frame closes on the last row of the screen.
    assert!(rows[79].starts_with('╰'), "{}", rows[79]);
}

#[test]
pub(crate) fn the_top_bar_shows_the_icon_of_the_room_you_are_in() {
    let mut app = App::new(seed());
    key(&mut app, KeyCode::Enter);
    let before = render(&mut app).lines().next().unwrap().to_string();
    assert!(before.contains("Floor 0/15"), "{before}");
    assert!(before.contains("Floor 0/15  │"), "no room yet: {before}");
    let start = app.session.run.map.start_nodes()[0];
    app.session.run.position = Some(start);
    let kind = app.session.run.map.node(start).kind;
    let after = render(&mut app).lines().next().unwrap().to_string();
    let icon = gloam_tui::icons::room(kind);
    assert!(after.contains(&format!("Floor 1/15  {icon}")), "{after}");
}

pub(crate) fn win_the_fight(app: &mut App) {
    app.session.combat.as_mut().unwrap().combat.phase = Phase::Won;
    key(app, KeyCode::Enter);
}

#[test]
pub(crate) fn skipped_rewards_can_be_reopened_from_the_map() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    win_the_fight(&mut app);
    assert_eq!(app.session.screen(), Screen::Rewards);
    let gold_before = app.session.run.gold;

    // "Skip": continue to the map without taking anything.
    key(&mut app, KeyCode::Esc);
    assert_eq!(app.session.screen(), Screen::Map);
    assert!(app.session.run.rewards.is_some(), "nothing is lost yet");
    let text = render(&mut app);
    assert!(text.contains("Unclaimed rewards"), "{text}");
    assert!(text.contains("[r]"), "{text}");

    // Go back and take the gold.
    ch(&mut app, 'r');
    assert_eq!(app.session.screen(), Screen::Rewards);
    key(&mut app, KeyCode::Enter); // first entry is the gold
    assert!(app.session.run.gold > gold_before);
    assert_eq!(
        app.session.screen(),
        Screen::Rewards,
        "cards are still on offer"
    );

    // Leave again; the hint is still there for the cards.
    key(&mut app, KeyCode::Esc);
    let text = render(&mut app);
    assert!(text.contains("Unclaimed rewards"), "{text}");
    assert!(text.contains("a card"), "{text}");
    assert!(!text.contains("gold,"), "gold is already taken\n{text}");
}

#[test]
pub(crate) fn the_spoils_are_a_short_list_with_icons_and_the_way_out_at_the_bottom() {
    use gloam_middle::command::Command;
    let mut app = App::new(seed());
    into_fight(&mut app);
    win_the_fight(&mut app);
    let text = render(&mut app);
    let titles: Vec<String> = app
        .session
        .entries()
        .iter()
        .map(|e| e.full_title(&gloam_tui::icons::entry_icon))
        .collect();
    assert!(titles[0].starts_with(gloam_tui::icons::GOLD), "{titles:?}");
    assert!(
        titles[1].starts_with(gloam_tui::icons::DECK) && titles[1].contains("Add a card"),
        "{titles:?}"
    );
    assert!(text.contains("Add a card to your deck"), "{text}");
    // The cards themselves are not on the screen until you ask.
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
            !text.contains(c.def().name),
            "{} showing\n{text}",
            c.def().name
        );
    }
    // Whatever is on offer, Continue is last, on the bottom row of the window.
    let n = app.session.entries().len();
    assert_eq!(app.session.entries()[n - 1].choice, Command::Proceed);
    let y = |i: usize| {
        app.hits
            .iter()
            .find(|h| h.hit == Hit::Choice(i))
            .map(|h| h.rect.y)
            .unwrap()
    };
    assert!(
        y(n - 1) > y(n - 2) + 3,
        "pinned to the bottom, not just below the rest"
    );
}

#[test]
pub(crate) fn choosing_a_card_opens_a_picker_that_can_be_closed() {
    use gloam_middle::command::Command;
    let mut app = App::new(seed());
    into_fight(&mut app);
    win_the_fight(&mut app);
    let deck = app.session.run.deck.len();
    let names: Vec<&str> = app
        .session
        .run
        .rewards
        .as_ref()
        .unwrap()
        .cards
        .as_ref()
        .unwrap()
        .iter()
        .map(|c| c.def().name)
        .collect();
    key(&mut app, KeyCode::Down);
    key(&mut app, KeyCode::Enter);
    assert!(app.session.cards_open());
    let text = render(&mut app);
    assert!(text.contains("Choose a card"), "{text}");
    for n in &names {
        assert!(text.contains(n), "{n} missing\n{text}");
    }
    let choices: Vec<Command> = app.session.entries().iter().map(|e| e.choice).collect();
    assert_eq!(choices.last(), Some(&Command::CloseCards));
    // Esc closes it with nothing taken, back on the way in.
    key(&mut app, KeyCode::Esc);
    assert!(!app.session.cards_open());
    assert_eq!(app.session.screen(), Screen::Rewards);
    assert_eq!(app.session.run.deck.len(), deck);
    assert_eq!(
        app.session.entries()[app.cursor].choice,
        Command::RewardCards
    );
    assert!(!render(&mut app).contains("Choose a card"));
    // So does its Back entry.
    key(&mut app, KeyCode::Enter);
    let back = app.session.entries().len() - 1;
    render(&mut app);
    click_hit(&mut app, Hit::Choice(back));
    assert!(!app.session.cards_open());
    // And taking a card closes it too, and spends the offer.
    app.cursor = app
        .session
        .entries()
        .iter()
        .position(|e| e.choice == Command::RewardCards)
        .unwrap();
    key(&mut app, KeyCode::Enter);
    assert!(app.session.cards_open());
    key(&mut app, KeyCode::Enter);
    assert!(!app.session.cards_open());
    assert_eq!(app.session.run.deck.len(), deck + 1);
    assert!(
        app.session
            .run
            .rewards
            .as_ref()
            .is_none_or(|r| r.cards.is_none()),
        "the cards are gone"
    );
}

#[test]
pub(crate) fn the_scribe_adds_a_gold_choice_beside_the_card_choice() {
    use gloam_core::relic::RelicId;
    use gloam_middle::command::Command;
    let mut app = App::new(seed());
    into_fight(&mut app);
    win_the_fight(&mut app);
    let plain: Vec<Command> = app.session.entries().iter().map(|e| e.choice).collect();
    assert!(!plain.contains(&Command::RewardGoldInstead));
    app.session.run.gain_relic(RelicId::ThriftyScribe);
    let with: Vec<Command> = app.session.entries().iter().map(|e| e.choice).collect();
    assert!(with.contains(&Command::RewardGoldInstead));
    let text = render(&mut app);
    assert!(text.contains("25 gold instead of a card"), "{text}");
    let (gold, deck) = (app.session.run.gold, app.session.run.deck.len());
    app.cursor = with
        .iter()
        .position(|c| *c == Command::RewardGoldInstead)
        .unwrap();
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.run.gold, gold + 25);
    assert_eq!(app.session.run.deck.len(), deck);
    assert!(
        app.session
            .run
            .rewards
            .as_ref()
            .is_none_or(|r| r.cards.is_none()),
        "the cards are gone"
    );
}
