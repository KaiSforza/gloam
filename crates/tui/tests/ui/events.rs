#[allow(unused_imports)]
use crate::{
    animation::*, common::*, events_more::*, fuzz::*, history::*, incense::*, keyboard::*,
    library_anim::*, menu_library::*, mouse::*, piles::*, pin::*, previews::*, quick_play::*,
    render::*, run_end::*, shop::*, tooltips::*, upgrade_popup::*,
};

// ---- event rooms -----------------------------------------------------------

pub(crate) fn at_event(id: gloam_core::event_room::EventId) -> App {
    use gloam_core::event_room::EventRoom;
    use gloam_core::run::Room;
    let mut app = App::new(seed());
    app.session.run.offers.clear();
    app.session.run.room = Some(Room::Event(EventRoom { id, result: None }));
    app
}

#[test]
pub(crate) fn an_event_room_shows_its_story_and_what_each_option_costs() {
    use gloam_core::event_room::EventId;
    let mut app = at_event(EventId::KnuckleboneHag);
    assert_eq!(app.session.screen(), Screen::Event);
    let text = render(&mut app);
    for want in [
        "The Knucklebone Hag",
        "rattling bones",
        "Wager gold",
        "Lose 40 gold.",
        "50% chance: Gain 120 gold.",
        "Walk on",
    ] {
        assert!(text.contains(want), "{want} missing\n{text}");
    }
}

#[test]
pub(crate) fn choosing_an_option_shows_what_happened_and_then_continues_to_the_map() {
    use gloam_core::event_room::EventId;
    let mut app = at_event(EventId::PaleTithe);
    key(&mut app, KeyCode::Down); // take the coin
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.run.gold, 99 + 150);
    let text = render(&mut app);
    assert!(text.contains("You gain 150 gold."), "{text}");
    assert!(text.contains("Ache joins your deck."), "{text}");
    assert!(
        text.contains("Continue") && !text.contains("Take the relic"),
        "{text}"
    );
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Map);
}

#[test]
pub(crate) fn an_option_you_cannot_afford_is_refused() {
    use gloam_core::event_room::EventId;
    let mut app = at_event(EventId::KnuckleboneHag);
    app.session.run.gold = 10;
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.run.gold, 10);
    assert_eq!(app.session.screen(), Screen::Event, "still choosing");
    assert!(app.session.notice.is_some());
}

#[test]
pub(crate) fn walking_on_leaves_at_once() {
    use gloam_core::event_room::EventId;
    let mut app = at_event(EventId::MirrorPool);
    key(&mut app, KeyCode::Down);
    key(&mut app, KeyCode::Down);
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Map);
}

#[test]
pub(crate) fn the_shrine_upgrades_a_card_you_choose_after_showing_what_it_becomes() {
    use gloam_core::event_room::EventId;
    let mut app = at_event(EventId::WickShrine);
    key(&mut app, KeyCode::Enter); // Light a wick
    assert!(app.session.picking.is_some());
    let text = render(&mut app);
    assert!(text.contains("Choose a card"), "{text}");
    key(&mut app, KeyCode::Enter); // the first card: shows the preview
    assert!(app.session.ui.pick_preview.is_some());
    assert!(!app.session.run.deck[0].upgraded);
    key(&mut app, KeyCode::Enter); // confirm
    assert!(app.session.run.deck[0].upgraded);
    assert_eq!(app.session.run.hp, 70 - 5, "paid only now");
    assert!(app.session.picking.is_none());
    assert!(render(&mut app).contains("is upgraded."));
}

#[test]
pub(crate) fn backing_out_of_the_card_choice_costs_nothing() {
    use gloam_core::event_room::EventId;
    let mut app = at_event(EventId::WickShrine);
    key(&mut app, KeyCode::Down); // Snuff a wick: 50 gold
    key(&mut app, KeyCode::Enter);
    assert!(app.session.picking.is_some());
    key(&mut app, KeyCode::Esc);
    assert!(app.session.picking.is_none());
    assert_eq!((app.session.run.gold, app.session.run.deck.len()), (99, 12));
    assert_eq!(app.session.screen(), Screen::Event);
    // And doing it takes the card out for the price.
    key(&mut app, KeyCode::Down);
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Enter); // marks the card
    assert_eq!((app.session.run.gold, app.session.run.deck.len()), (99, 12));
    key(&mut app, KeyCode::Enter); // confirms
    assert_eq!((app.session.run.gold, app.session.run.deck.len()), (49, 11));
}

#[test]
pub(crate) fn the_pool_transforms_the_card_you_choose() {
    use gloam_core::event_room::EventId;
    let mut app = at_event(EventId::MirrorPool);
    let old = app.session.run.deck[0].id;
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Enter);
    assert_ne!(app.session.run.deck[0].id, old);
    assert_eq!(app.session.run.deck.len(), 12);
}

#[test]
pub(crate) fn following_the_light_starts_an_elite_fight() {
    use gloam_core::event_room::EventId;
    let mut app = at_event(EventId::LampInTheReeds);
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Combat);
    assert_eq!(
        app.session.combat.as_ref().unwrap().kind,
        gloam_core::rewards::RoomKind::Elite
    );
}

#[test]
pub(crate) fn event_rooms_are_on_the_map_and_in_the_legend() {
    let mut app = App::new(seed());
    app.session.run.offers.clear();
    let start = app.session.run.map.start_nodes()[0];
    app.session.run.map.nodes[start].kind = gloam_core::map::NodeKind::Event;
    let text = render(&mut app);
    assert!(text.contains("Event"), "{text}");
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Event);
}

#[test]
pub(crate) fn curses_are_dark_cards_that_cannot_be_played() {
    use gloam_core::card::{CardId, CardRef};
    let mut app = App::new(seed());
    app.session.run.offers.clear();
    app.session.run.deck.push(CardRef::new(CardId::Doubt));
    ch(&mut app, 'd');
    let text = render(&mut app);
    assert!(text.contains("Doubt") && text.contains("Curse"), "{text}");
    assert_eq!(
        gloam_tui::theme::card_border(CardId::Doubt),
        gloam_tui::theme::CURSE_GRAY
    );
}

#[test]
pub(crate) fn an_eternal_card_is_grayed_out_in_a_removal_picker() {
    use gloam_core::card::{CardId, CardRef};
    let mut app = App::new(seed());
    app.session.run.offers.clear();
    app.session.run.deck = vec![CardRef::new(CardId::Brand), CardRef::new(CardId::Cut)];
    app.session.run.room = Some(gloam_core::run::Room::Rest);
    app.session.picking = Some(gloam_middle::session::Pick::ShopRemoval);
    let text = render(&mut app);
    assert!(text.contains("Brand") && text.contains("Eternal"), "{text}");
    key(&mut app, KeyCode::Enter); // the Brand
    assert!(
        app.session.ui.pick_preview.is_none() && app.session.run.deck.len() == 2,
        "refused"
    );
    assert!(app.session.picking.is_some());
}

#[test]
pub(crate) fn the_smith_event_shows_its_two_relics_and_its_brand() {
    use gloam_core::event_room::EventId;
    let mut app = at_event(EventId::FacelessSmith);
    let text = render(&mut app);
    for want in [
        "The Faceless Smith",
        "Take the brand",
        "Add Brand to your deck.",
    ] {
        assert!(text.contains(want), "{want} missing\n{text}");
    }
}

#[test]
pub(crate) fn the_exhaust_pile_only_shows_once_a_card_is_exhausted() {
    use gloam_core::card::{Card, CardId};
    let mut app = App::new(seed());
    into_fight(&mut app);
    let text = render(&mut app);
    assert!(!text.contains(gloam_tui::icons::EXHAUST), "{text}");
    let piles = |app: &App| {
        app.hits
            .iter()
            .filter(|h| matches!(h.hit, Hit::Pile(_)))
            .count()
    };
    assert_eq!(piles(&app), 2, "draw and discard");
    let uid = 900;
    app.session
        .combat
        .as_mut()
        .unwrap()
        .combat
        .exhaust
        .push(Card {
            uid,
            id: CardId::Siphon,
            upgraded: false,
        });
    let text = render(&mut app);
    assert!(
        text.contains(&format!("{} 1", gloam_tui::icons::EXHAUST)),
        "{text}"
    );
    assert_eq!(piles(&app), 3);
    let a = &app.anchors;
    assert!(a.exhaust_pile.right() < a.discard_pile.x);
    assert_eq!(a.exhaust_pile.y, a.discard_pile.y);
}

#[test]
pub(crate) fn an_exhausted_card_leaves_an_ash_trail_then_lights_the_pile() {
    use gloam_core::{card::CardId, enemy::EnemyKind};
    let mut app = animated_fight(&[EnemyKind::MireLeech]);
    settle(&mut app);
    set_hand(&mut app, &[CardId::Siphon]);
    render(&mut app);
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.combat.as_ref().unwrap().combat.exhaust.len(), 1);

    app.tick(400);
    let mut terminal = Terminal::new(TestBackend::new(W, H)).unwrap();
    terminal.draw(|f| view::draw(&mut app, f)).unwrap();
    let buf = terminal.backend().buffer();
    let ash = theme::mix(theme::STATUS, theme::DIM, (0.5 - 0.10) / (1.0 - 0.10));
    assert!(
        buf.content
            .iter()
            .any(|cell| cell.symbol() == "░" && cell.fg == ash)
    );
    assert!(render(&mut app).contains(&format!("{} 0", gloam_tui::icons::EXHAUST)));

    app.tick(120);
    terminal.draw(|f| view::draw(&mut app, f)).unwrap();
    let pile = app.anchors.exhaust_pile;
    assert_eq!(
        terminal.backend().buffer()[(pile.x, pile.y)].fg,
        theme::STATUS
    );
    assert!(render(&mut app).contains(&format!("{} 1", gloam_tui::icons::EXHAUST)));
    settle(&mut app);
    terminal.draw(|f| view::draw(&mut app, f)).unwrap();
    assert_eq!(
        terminal.backend().buffer()[(pile.x, pile.y)].fg,
        theme::TEXT
    );
}

#[test]
pub(crate) fn an_event_option_shows_what_it_gives_when_looked_at() {
    use gloam_core::event_room::EventId;
    let mut app = at_event(EventId::FacelessSmith);
    let text = render(&mut app);
    assert!(
        !text.contains("A random relic"),
        "not before the pause\n{text}"
    );
    key(&mut app, KeyCode::Down);
    key(&mut app, KeyCode::Up);
    app.tick(5000);
    let text = render(&mut app);
    // Two relics that aren't picked yet, and the Brand itself with its keywords.
    assert!(text.contains("2 random relics"), "{text}");
    assert!(text.contains("Eternal"), "{text}");
    assert!(text.contains("Brand"), "{text}");
}

#[test]
pub(crate) fn an_event_option_that_works_on_a_card_says_so() {
    use gloam_core::event_room::EventId;
    let mut app = at_event(EventId::FogPeddler);
    key(&mut app, KeyCode::Down);
    app.tick(5000);
    let text = render(&mut app);
    assert!(text.contains("Upgrade a card"), "{text}");
    assert!(
        text.contains("Unplayable"),
        "the Haze it adds is explained\n{text}"
    );
}

#[test]
pub(crate) fn gray_event_options_say_what_you_get_when_looked_at() {
    use gloam_core::event_room::EventId;
    let mut app = at_event(EventId::TinkersCart);
    let text = render(&mut app);
    assert!(text.contains("Choose 1 of 3 gray cards."), "{text}");
    key(&mut app, KeyCode::Down);
    key(&mut app, KeyCode::Up);
    app.tick(5000);
    let text = render(&mut app);
    assert!(text.contains("Choose 1 of 3 gray cards"), "{text}");
    assert!(text.contains("Three different gray cards"), "{text}");

    let mut app = at_event(EventId::Auction);
    key(&mut app, KeyCode::Down);
    app.tick(5000);
    let text = render(&mut app);
    assert!(text.contains("1 random rare gray card"), "{text}");
    assert!(text.contains("One rare gray card"), "{text}");
    key(&mut app, KeyCode::Up);
    app.tick(5000);
    let text = render(&mut app);
    assert!(text.contains("2 random gray cards"), "{text}");
}

#[test]
pub(crate) fn a_gray_choice_from_an_event_opens_the_card_screen_and_can_be_set_aside() {
    use gloam_core::event_room::EventId;
    let mut app = at_event(EventId::TinkersCart);
    let deck = app.session.run.deck.len();
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.run.gold, 99 - 60);
    assert_eq!(app.session.screen(), Screen::Rewards);
    key(&mut app, KeyCode::Enter); // opens the picker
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
        assert!(CardId::GRAY.contains(&c.id));
        assert!(
            text.contains(c.def().name),
            "{} missing\n{text}",
            c.def().name
        );
    }
    key(&mut app, KeyCode::Esc); // back to the screen, then away
    key(&mut app, KeyCode::Esc);
    assert_eq!(
        app.session.screen(),
        Screen::Event,
        "the event's result, not a dead end"
    );
    assert_eq!(app.session.run.deck.len(), deck);
    let text = render(&mut app);
    assert!(
        text.contains("Choose a card") && text.contains("Continue"),
        "{text}"
    );

    // Reopen it and take the first card; the event is still there to leave.
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Rewards);
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.run.deck.len(), deck + 1);
    assert!(CardId::GRAY.contains(&app.session.run.deck.last().unwrap().id));
    assert_eq!(app.session.screen(), Screen::Event);
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Map);
}

#[test]
pub(crate) fn leaving_a_gray_choice_unclaimed_forfeits_it_on_the_way_out() {
    use gloam_core::event_room::EventId;
    let mut app = at_event(EventId::LostAndFound);
    key(&mut app, KeyCode::Down); // dig deep
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Rewards);
    key(&mut app, KeyCode::Esc);
    assert_eq!(app.session.screen(), Screen::Event);
    let deck = app.session.run.deck.len();
    key(&mut app, KeyCode::Down); // Continue
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Map);
    assert_eq!(app.session.run.deck.len(), deck);
}

#[test]
pub(crate) fn energy_on_its_way_shows_as_a_status() {
    use gloam_core::status::Status;
    let mut app = fight_against(&[gloam_core::enemy::EnemyKind::MireLeech]);
    let glyph = gloam_tui::icons::status_glyphs(Status::Energized);
    assert!(!render(&mut app).contains(&glyph));
    let p = &mut app.session.combat.as_mut().unwrap().combat_mut().player;
    p.statuses.add(Status::Energized, 2);
    let text = render(&mut app);
    assert!(text.contains(&format!("{glyph} 2")), "{text}");
    assert!(!text.contains("next turn"), "{text}");
}

#[test]
pub(crate) fn the_hand_shows_cut_costs() {
    use gloam_core::combat::CostUntil;
    let mut app = fight_against(&[gloam_core::enemy::EnemyKind::MireLeech]);
    render(&mut app);
    // Not the selected card: that one is drawn a row higher.
    let uid = {
        let ui = app.session.combat.as_mut().unwrap();
        let selected = ui.selected;
        let c = &mut ui.combat;
        let at = (0..c.hand.len())
            .find(|&i| i != selected && c.hand[i].def().cost == 1)
            .expect("a 1-cost card");
        let uid = c.hand[at].uid;
        c.cut_cost(uid, 1, CostUntil::EndOfTurn);
        uid
    };
    let text = render(&mut app);
    let rect = app.anchors.hand.iter().find(|(u, _)| *u == uid).unwrap().1;
    let top: String = text
        .lines()
        .nth(rect.y as usize)
        .unwrap()
        .chars()
        .skip(rect.x as usize)
        .take(rect.width as usize)
        .collect();
    assert!(top.contains("▐ 0 ▌"), "{top}");
}

#[test]
pub(crate) fn the_piles_show_cut_costs() {
    use gloam_core::combat::CostUntil;
    let mut app = fight_against(&[gloam_core::enemy::EnemyKind::MireLeech]);
    render(&mut app);
    {
        let c = app.session.combat.as_mut().unwrap().combat_mut();
        let at = c
            .hand
            .iter()
            .position(|x| x.def().cost == 1)
            .expect("a 1-cost card");
        let card = c.hand.remove(at);
        c.hand.clear();
        c.discard.clear();
        c.discard.push(card);
        c.cut_cost(card.uid, 1, CostUntil::EndOfCombat);
    }
    ch(&mut app, 'p');
    ch(&mut app, '2');
    let text = render(&mut app);
    assert!(text.contains("▐ 0 ▌"), "{text}");
    assert!(!text.contains("▐ 1 ▌"), "{text}");
}

#[test]
pub(crate) fn start_run_opens_a_dialog_to_choose_a_character() {
    use gloam_core::character::Character;
    use gloam_core::relic::RelicId;
    let mut app = menu_app();
    render(&mut app);
    click_hit(&mut app, Hit::Choice(0));
    assert_eq!(app.session.screen(), Screen::NewRun);
    let text = render(&mut app);
    for needle in [
        "The Haunter",
        "The Keeper",
        "The Witch",
        "Starting deck (12 cards)",
        "Pale Wick",
        "3 a turn",
    ] {
        assert!(text.contains(needle), "{needle}\n{text}");
    }
    // Pick the Keeper by clicking his portrait, then begin.
    click_hit(&mut app, Hit::CharPick(1));
    assert_eq!(app.session.menu.character, Character::Keeper);
    let text = render(&mut app);
    for needle in ["Keeper's Lantern", "2 a turn", "5× Singe", "Kindling"] {
        assert!(text.contains(needle), "{needle}\n{text}");
    }
    click_hit(&mut app, Hit::CharBegin);
    assert_eq!(app.session.run.character, Character::Keeper);
    assert_eq!(app.session.run.relics, vec![RelicId::KeepersLantern]);
    assert_eq!(app.session.run.deck.len(), 12);
}

#[test]
pub(crate) fn mush_has_no_explanation_under_him_but_a_hover() {
    let mut app = menu_app();
    key(&mut app, KeyCode::Enter);
    render(&mut app);
    click_hit(&mut app, Hit::CharPick(2));
    click_hit(&mut app, Hit::CharBegin);
    into_fight(&mut app);
    let text = render(&mut app);
    assert!(text.contains("Mush 5/5"), "{text}");
    assert!(!text.contains("Takes hits"), "{text}");
    hover(&mut app, Hit::Mush);
    app.tick(1000);
    let text = render(&mut app).replace("  ", " ");
    assert!(text.contains("mushroom ally"), "{text}");
    assert!(text.contains("HP 5/5"), "{text}");
}

#[test]
pub(crate) fn witch_can_grow_mush_and_charge_his_attack_with_spore_from_the_picker() {
    let mut app = menu_app();
    key(&mut app, KeyCode::Enter);
    render(&mut app);
    click_hit(&mut app, Hit::CharPick(2));
    let text = render(&mut app);
    assert!(text.contains("Tin Terrarium") && text.contains("4× Stem") && text.contains("64"));
    click_hit(&mut app, Hit::CharBegin);
    assert_eq!(app.session.run.character, Character::Witch);
    into_fight(&mut app);
    assert!(render(&mut app).contains("Mush 5/5"));
    set_hand(
        &mut app,
        &[CardId::SeedBed, CardId::SporeShot, CardId::GillVolley],
    );

    hover_card(&mut app, 0);
    app.tick(700);
    let text = render(&mut app);
    assert!(text.contains("Grow") && text.contains("max HP"), "{text}");
    key(&mut app, KeyCode::Enter);
    assert!(render(&mut app).contains("Mush 8/8"));

    ch(&mut app, '1');
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Enter);
    let ui = app.session.combat.as_mut().unwrap();
    assert_eq!(
        ui.combat.enemies[0]
            .statuses
            .get(gloam_core::status::Status::Spore),
        2
    );
    ui.play(0);
    assert_eq!(ui.target_preview(0), Some((12, 10, 1)));
    key(&mut app, KeyCode::Enter);
    let ui = app.session.combat.as_ref().unwrap();
    assert_eq!(
        ui.combat.enemies[0]
            .statuses
            .get(gloam_core::status::Status::Spore),
        1
    );
    assert!(ui.log.iter().any(|line| line.contains("Mush strikes")));
}

#[test]
pub(crate) fn deep_roots_shows_as_a_status_with_its_uses_until_it_saves_mush() {
    use gloam_core::status::Status;
    let mut app = menu_app();
    key(&mut app, KeyCode::Enter);
    render(&mut app);
    click_hit(&mut app, Hit::CharPick(2));
    render(&mut app);
    click_hit(&mut app, Hit::CharBegin);
    into_fight(&mut app);
    set_hand(&mut app, &[CardId::DeepRoots]);
    app.session.combat.as_mut().unwrap().combat_mut().hand[0].upgraded = true;
    key(&mut app, KeyCode::Enter);
    settle(&mut app);
    let glyph = gloam_tui::icons::status_glyphs(Status::DeepRoots);
    let text = render(&mut app);
    assert!(text.contains(&glyph), "the status icon shows\n{text}");
    hover(&mut app, Hit::Player);
    app.tick(700);
    let text = render(&mut app);
    assert!(
        text.contains("Deep Roots 2") && text.contains("Uses left: 2"),
        "{text}"
    );
    app.session
        .combat
        .as_mut()
        .unwrap()
        .combat
        .enemies
        .truncate(1);
    for left in [1, 0] {
        let c = app.session.combat.as_mut().unwrap().combat_mut();
        c.enemies[0].intent = gloam_core::enemy::mire_leech::BITE;
        ch(&mut app, 'e');
        settle(&mut app);
        let c = &app.session.combat.as_ref().unwrap().combat;
        assert_eq!(c.player.statuses.get(Status::DeepRoots), left);
        assert!(c.mush().is_some(), "he was saved, not killed");
        if left == 1 {
            let text = render(&mut app);
            assert!(text.contains(&glyph), "one use is still shown\n{text}");
        }
    }
    hover(&mut app, Hit::Player);
    app.tick(700);
    let text = render(&mut app);
    assert!(!text.contains(&glyph), "and it is gone once spent\n{text}");
    assert!(text.contains("No buffs or debuffs"), "{text}");
}

#[test]
pub(crate) fn the_start_run_dialog_works_from_the_keyboard() {
    use gloam_core::character::Character;
    let mut app = menu_app();
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.mode, Mode::NewRun);
    key(&mut app, KeyCode::Right);
    assert_eq!(app.session.menu.character, Character::Keeper);
    key(&mut app, KeyCode::Right);
    assert_eq!(app.session.menu.character, Character::Witch);
    key(&mut app, KeyCode::Right);
    assert_eq!(app.session.menu.character, Character::Haunter);
    key(&mut app, KeyCode::Left);
    assert_eq!(app.session.menu.character, Character::Witch);
    key(&mut app, KeyCode::Left);
    assert_eq!(app.session.menu.character, Character::Keeper);
    // The seed can be edited here; Esc then backs out, and the choice stays.
    ch(&mut app, 'e');
    type_text(&mut app, "7qmx2pak");
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.menu.seed.to_string(), "7QMX-2PAK");
    assert_eq!(app.session.mode, Mode::NewRun);
    key(&mut app, KeyCode::Esc);
    assert_eq!(app.session.mode, Mode::Menu);
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.menu.character, Character::Keeper);
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.mode, Mode::Run);
    assert_eq!(app.session.run.character, Character::Keeper);
    assert_eq!(app.session.run.seed.to_string(), "7QMX-2PAK");
}

#[test]
pub(crate) fn the_keepers_cards_have_his_color() {
    use gloam_core::card::CardId;
    assert_eq!(theme::card_border(CardId::Singe), theme::KEEPER);
    assert_eq!(theme::card_border(CardId::Cut), theme::CHARACTER);
    assert_ne!(theme::KEEPER, theme::CHARACTER);
}

#[test]
pub(crate) fn every_ancient_fills_the_screen_with_a_picture_and_lays_the_offers_over_it() {
    use gloam_core::ancient::Ancient;
    for who in Ancient::ALL {
        let mut app = App::new(seed());
        app.session.run.ancient = who;
        let text = render(&mut app);
        let lines: Vec<&str> = text.lines().collect();
        // The picture is most of the height and a good part of the width.
        let art_rows = lines.iter().filter(|l| l.contains('█')).count();
        assert!(
            art_rows >= 20,
            "{who:?}: {art_rows} rows of picture\n{text}"
        );
        assert!(
            text.contains(who.name()) && text.contains(who.greeting(app.session.run.character)),
            "{text}"
        );
        // The offers sit over its bottom: every offer's name is under some picture.
        let first_tile = lines.iter().position(|l| l.contains(" Gift ")).unwrap();
        assert!(
            first_tile >= 30,
            "{who:?}: offers start at row {first_tile}"
        );
        assert!(
            lines[..first_tile]
                .iter()
                .rev()
                .take(3)
                .any(|l| l.chars().any(|c| matches!(c, '█' | '▓' | '▒' | '░'))),
            "{who:?}: the picture runs down to the offers"
        );
    }
}

#[test]
pub(crate) fn clicking_an_offer_on_the_ancients_screen_takes_it() {
    let mut app = App::new(seed());
    render(&mut app);
    let gold = app.session.run.gold;
    let first = app.session.entries()[0].detail.clone();
    click_hit(&mut app, Hit::Choice(0));
    assert!(app.session.run.offers.is_empty(), "{first}");
    assert_ne!(app.session.screen(), Screen::Ancient);
    let _ = gold;
}

#[test]
pub(crate) fn the_ancients_speak_differently_to_each_character() {
    use gloam_core::ancient::Ancient;
    use gloam_core::character::Character;
    for who in Ancient::ALL {
        let mut said = Vec::new();
        for ch in Character::ALL {
            let mut app = App::new(seed());
            app.session.run = gloam_core::run::Run::with_character(seed(), ch);
            app.session.run.ancient = who;
            let text = render(&mut app);
            assert!(text.contains(who.greeting(ch)), "{who:?} to {ch:?}\n{text}");
            assert!(text.contains(who.prompt(ch)), "{who:?} to {ch:?}\n{text}");
            said.push(who.prompt(ch));
        }
        assert_ne!(said[0], said[1], "{who:?} says the same to everyone");
    }
}

#[test]
pub(crate) fn the_ancient_plants_their_staff_before_the_offer_is_taken() {
    let mut app = App::new(seed());
    app.set_anim_speed(AnimSpeed::Normal);
    assert_eq!(app.session.screen(), Screen::Ancient);
    assert!(app.animating(), "the ancient is always moving a little");
    render(&mut app);
    key(&mut app, KeyCode::Enter);
    // Not yet: the staff comes down first.
    assert_eq!(app.session.screen(), Screen::Ancient);
    assert!(!app.session.run.offers.is_empty());
    app.tick(200);
    let during = render(&mut app);
    assert_eq!(app.session.screen(), Screen::Ancient, "{during}");
    app.tick(view::PLANT_MS);
    assert_ne!(app.session.screen(), Screen::Ancient);
    assert!(app.session.run.offers.is_empty());
}

#[test]
pub(crate) fn any_key_cuts_the_staff_short_and_only_does_that() {
    let mut app = App::new(seed());
    app.set_anim_speed(AnimSpeed::Normal);
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Ancient);
    key(&mut app, KeyCode::Char(' '));
    assert!(
        app.session.run.offers.is_empty(),
        "the offer was taken at once"
    );
    assert!(app.flourish.is_none());
}

#[test]
pub(crate) fn with_animations_off_the_offer_is_taken_at_once_and_the_picture_is_still() {
    let mut app = App::new(seed());
    let a = render(&mut app);
    app.tick(1700);
    let b = render(&mut app);
    assert_eq!(a, b, "nothing moves when animations are off");
    assert!(!app.animating());
    key(&mut app, KeyCode::Enter);
    assert_ne!(app.session.screen(), Screen::Ancient);
}

#[test]
pub(crate) fn the_ancient_screen_changes_as_time_passes_when_animations_are_on() {
    let mut app = App::new(seed());
    app.set_anim_speed(AnimSpeed::Normal);
    let a = render(&mut app);
    app.tick(500);
    let b = render(&mut app);
    assert_ne!(a, b, "the weather should drift");
}
