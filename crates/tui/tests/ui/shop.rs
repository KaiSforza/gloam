#[allow(unused_imports)]
use crate::{
    animation::*, common::*, events::*, events_more::*, fuzz::*, history::*, incense::*,
    keyboard::*, library_anim::*, menu_library::*, mouse::*, piles::*, pin::*, previews::*,
    quick_play::*, render::*, run_end::*, tooltips::*, upgrade_popup::*,
};

pub(crate) fn at_a_shop() -> App {
    use gloam_core::run::Room;
    use gloam_core::seed::Stream;
    use gloam_core::shop::Shop;
    let mut app = App::new(seed());
    app.session.run.offers.clear();
    app.session.run.gold = 400;
    let mut rng = seed().stream_n(Stream::Shop, 1);
    app.session.run.room = Some(Room::Shop(Shop::roll(
        gloam_core::character::Character::Haunter,
        &app.session.run.relics,
        0,
        2,
        0,
        &mut rng,
    )));
    assert_eq!(app.session.screen(), Screen::Shop);
    app
}

/// Look at entry `index` long enough for its explanation to show.
pub(crate) fn look_at(app: &mut App, index: usize) {
    app.cursor = index.saturating_sub(1);
    key(app, KeyCode::Right);
    assert_eq!(app.cursor, index);
    app.tick(1000);
}

pub(crate) fn entry_index(app: &App, choice: gloam_middle::command::Command) -> usize {
    app.session
        .entries()
        .iter()
        .position(|e| e.choice == choice)
        .unwrap()
}

#[test]
pub(crate) fn the_shop_is_a_stage_with_the_player_the_stock_and_a_register() {
    let mut app = at_a_shop();
    let text = render(&mut app);
    for want in [
        "The Peddler",
        "Remove a card",
        "spent at shops",
        "Leave",
        "400 gold",
    ] {
        assert!(text.contains(want), "{want} missing\n{text}");
    }
    // Everything on offer can be pointed at.
    let regions = app
        .hits
        .iter()
        .filter(|h| matches!(h.hit, Hit::Choice(_)))
        .count();
    assert_eq!(regions, app.session.entries().len());
}

#[test]
pub(crate) fn the_marked_down_card_says_sale_and_shows_what_it_was() {
    let mut app = at_a_shop();
    let (now, was) = match &app.session.run.room {
        Some(gloam_core::run::Room::Shop(s)) => {
            let sale: Vec<_> = s.cards.iter().filter(|c| c.was.is_some()).collect();
            assert_eq!(sale.len(), 1, "one card is marked down");
            (sale[0].price, sale[0].was.unwrap())
        }
        _ => unreachable!(),
    };
    let text = render(&mut app);
    assert_eq!(text.matches("SALE").count(), 1, "{text}");
    assert!(text.contains(&format!(" {was}")), "{text}");
    assert!(text.contains(&now.to_string()), "{text}");
}

#[test]
pub(crate) fn what_is_bought_counts_on_the_register() {
    use gloam_middle::command::Command;
    let mut app = at_a_shop();
    assert_eq!(app.session.run.stats.spent, 0);
    let price = match &app.session.run.room {
        Some(gloam_core::run::Room::Shop(s)) => s.cards[0].price,
        _ => unreachable!(),
    };
    let at = entry_index(&app, Command::BuyCard(0));
    app.cursor = at;
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.run.stats.spent as i32, price);
    let text = render(&mut app);
    assert!(text.contains(&price.to_string()), "{text}");
    assert!(text.contains("SOLD"), "{text}");
}

#[test]
pub(crate) fn the_shop_sells_incense_beside_the_rest_and_it_goes_in_a_slot() {
    use gloam_middle::command::Command;
    let mut app = at_a_shop();
    let (name, price) = match &app.session.run.room {
        Some(gloam_core::run::Room::Shop(s)) => (s.incense[0].item.name(), s.incense[0].price),
        _ => unreachable!(),
    };
    let text = render(&mut app);
    assert!(text.contains(name), "{name} missing\n{text}");
    let at = entry_index(&app, Command::BuyIncense(0));
    app.cursor = at;
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.run.gold, 400 - price);
    assert!(app.session.run.incense[0].is_some());
    assert!(render(&mut app).contains("SOLD"));
    // A bought incense is in the top bar: one slot is no longer dashed.
    let bar = render(&mut app).lines().next().unwrap().to_string();
    assert_eq!(bar.matches('◌').count(), 2, "{bar}");
}

#[test]
pub(crate) fn resting_the_mouse_on_the_shops_incense_explains_it_and_shows_the_price() {
    use gloam_middle::command::Command;
    let mut app = at_a_shop();
    let (item, price) = match &app.session.run.room {
        Some(gloam_core::run::Room::Shop(s)) => (s.incense[0].item, s.incense[0].price),
        _ => unreachable!(),
    };
    let at = entry_index(&app, Command::BuyIncense(0));
    hover(&mut app, Hit::Choice(at));
    let before = render(&mut app);
    // A gray card named "Blood Price" may be on the shelf: count the tooltip's label.
    let labels = before.matches("Price").count();
    app.tick(1000);
    let text = render(&mut app);
    assert!(
        text.matches("Price").count() > labels,
        "not before a pause\n{before}"
    );
    let first_words = item.description().split_whitespace().next().unwrap();
    assert!(text.contains(first_words), "{first_words}\n{text}");
    assert!(text.contains("Price"), "{text}");
    assert!(text.contains(&price.to_string()), "{text}");
}

pub(crate) fn shop_of(app: &App) -> gloam_core::shop::Shop {
    match &app.session.run.room {
        Some(gloam_core::run::Room::Shop(s)) => s.clone(),
        _ => unreachable!(),
    }
}

pub(crate) fn region_of(
    app: &App,
    choice: gloam_middle::command::Command,
) -> ratatui::layout::Rect {
    let at = entry_index(app, choice);
    app.hits
        .iter()
        .find(|h| h.hit == Hit::Choice(at))
        .unwrap_or_else(|| panic!("no region for {choice:?}"))
        .rect
}

#[test]
pub(crate) fn the_shop_draws_two_gray_cards_below_the_cards_next_to_the_incense() {
    use gloam_middle::command::Command;
    let mut app = at_a_shop();
    let shop = shop_of(&app);
    assert_eq!(shop.gray.len(), 2);
    let text = render(&mut app);
    let card = region_of(&app, Command::BuyCard(0));
    let incense = region_of(&app, Command::BuyIncense(1));
    let reg = region_of(&app, Command::Register);
    let mut last_right = incense.x + incense.width;
    for (i, g) in shop.gray.iter().enumerate() {
        let r = region_of(&app, Command::BuyGray(i));
        assert!(r.y >= card.y + card.height, "{r:?} is below the cards");
        assert_eq!(r.y, incense.y, "{r:?} is on the incense row");
        assert!(r.x >= last_right, "{r:?} is beside the incense");
        assert!(r.x + r.width <= reg.x, "{r:?} stays clear of the register");
        last_right = r.x + r.width;
        let name = g.item.def().display_name();
        let first = name.split_whitespace().next().unwrap();
        assert!(text.contains(first), "{name} missing\n{text}");
        assert!(text.contains(&g.price.to_string()), "{}\n{text}", g.price);
        assert!(!text.contains(&format!("SALE {}", g.price)));
    }
    // Buying one leaves a sold slot, and the other still for sale.
    let price = shop.gray[0].price;
    app.cursor = entry_index(&app, Command::BuyGray(0));
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.run.gold, 400 - price);
    assert_eq!(app.session.run.deck.last(), Some(&shop.gray[0].item));
    let after = render(&mut app);
    assert!(after.contains("SOLD"), "{after}");
    assert!(after.contains(&shop.gray[1].price.to_string()), "{after}");
}

#[test]
pub(crate) fn four_gray_cards_still_fit_before_the_register() {
    use gloam_core::seed::Stream;
    use gloam_middle::command::Command;
    let mut app = at_a_shop();
    let mut rng = seed().stream_n(Stream::Shop, 1);
    app.session.run.room = Some(gloam_core::run::Room::Shop(gloam_core::shop::Shop::roll(
        gloam_core::character::Character::Haunter,
        &app.session.run.relics,
        0,
        4,
        40,
        &mut rng,
    )));
    render(&mut app);
    let reg = region_of(&app, Command::Register);
    let mut last = 0;
    for i in 0..4 {
        let r = region_of(&app, Command::BuyGray(i));
        assert!(r.x >= last && r.x + r.width <= reg.x, "{r:?} vs {reg:?}");
        last = r.x + r.width;
    }
}

#[test]
pub(crate) fn resting_the_mouse_on_a_shops_gray_card_shows_the_card_and_its_price() {
    use gloam_middle::command::Command;
    let mut app = at_a_shop();
    let g = shop_of(&app).gray[1];
    let at = entry_index(&app, Command::BuyGray(1));
    hover(&mut app, Hit::Choice(at));
    let before = render(&mut app);
    app.tick(1000);
    let text = render(&mut app);
    assert_ne!(text, before, "a pause shows the card's tooltip");
    let desc = g.item.def().description();
    let word = desc.split_whitespace().next().unwrap();
    assert!(text.contains(word), "{word}\n{text}");
    assert!(text.contains(&g.price.to_string()), "{text}");
}

#[test]
pub(crate) fn held_incense_keep_their_own_color_in_the_top_bar() {
    use gloam_core::incense::IncenseId;
    let mut app = into_a_fight_app();
    app.session.combat.as_mut().unwrap().combat_mut().incense =
        [Some(IncenseId::Stone), Some(IncenseId::Hex), None];
    let buf = render_buf(&mut app);
    for id in [IncenseId::Stone, IncenseId::Hex] {
        let icon = gloam_tui::icons::incense(id).to_string();
        assert!(
            count_fg(&buf, &icon, theme::incense_color(id)) >= 1,
            "{id:?} lost its color"
        );
    }
    assert_ne!(
        theme::incense_color(IncenseId::Stone),
        theme::incense_color(IncenseId::Hex)
    );
}

#[test]
pub(crate) fn outside_a_fight_only_the_incense_that_can_be_burned_keep_their_color() {
    use gloam_core::incense::IncenseId;
    let mut app = at_a_shop();
    app.session.run.gain_incense(IncenseId::Life).unwrap();
    app.session.run.gain_incense(IncenseId::Hex).unwrap();
    let buf = render_buf(&mut app);
    let icon = |id| gloam_tui::icons::incense(id).to_string();
    assert!(
        count_fg(
            &buf,
            &icon(IncenseId::Life),
            theme::incense_color(IncenseId::Life)
        ) >= 1
    );
    assert!(count_fg(&buf, &icon(IncenseId::Hex), theme::DIM) >= 1);
}

pub(crate) fn into_a_fight_app() -> App {
    let mut app = App::new(seed());
    into_fight(&mut app);
    app
}

#[test]
pub(crate) fn the_incense_menu_hangs_under_its_incense_in_the_top_bar() {
    use gloam_core::incense::IncenseId;
    let mut app = at_a_shop();
    app.session.run.gain_incense(IncenseId::Stone).unwrap();
    app.session.run.gain_incense(IncenseId::Hex).unwrap();
    render(&mut app);
    let (ix, _) = center_of(&app, Hit::Incense(1));
    key(&mut app, KeyCode::F(2));
    assert!(app.incense_menu.is_some());
    let text = render(&mut app);
    assert!(text.contains("Hex Incense"), "{text}");
    // Every row of the menu is up by the top bar and the incense it belongs to, not in the
    // middle of the screen.
    let rows: Vec<_> = app
        .hits
        .iter()
        .filter(|h| matches!(h.hit, Hit::IncenseRow(_)))
        .map(|h| h.rect)
        .collect();
    assert!(rows.len() >= 2, "{rows:?}");
    for r in &rows {
        assert!(r.y <= 12, "{r:?} is not by the top bar");
        assert!(r.x <= ix, "{r:?} should start at the incense");
        assert!(r.width <= 40, "{r:?} should be small");
    }
    // It still works: the mouse picks a row, and Esc goes back.
    key(&mut app, KeyCode::Esc);
    assert!(app.incense_menu.is_none());
}

#[test]
pub(crate) fn a_shop_will_not_sell_incense_to_a_full_belt() {
    use gloam_core::incense::IncenseId;
    use gloam_middle::command::Command;
    let mut app = at_a_shop();
    for id in [IncenseId::Stone, IncenseId::Life, IncenseId::Hex] {
        app.session.run.gain_incense(id).unwrap();
    }
    let at = entry_index(&app, Command::BuyIncense(0));
    app.cursor = at;
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.run.gold, 400);
    assert!(
        app.session
            .notice
            .as_deref()
            .unwrap()
            .contains("incense is full")
    );
    // Discard from the shop screen, then it sells.
    key(&mut app, KeyCode::F(3));
    assert!(app.incense_menu.is_some());
    key(&mut app, KeyCode::Char('d'));
    assert_eq!(app.session.run.incense[2], None);
    app.cursor = entry_index(&app, Command::BuyIncense(0));
    key(&mut app, KeyCode::Enter);
    assert!(app.session.run.incense[2].is_some());
}

#[test]
pub(crate) fn looking_at_the_register_prints_a_receipt() {
    use gloam_middle::command::Command;
    let mut app = at_a_shop();
    app.session.run.stats.spent = 120;
    let register = entry_index(&app, Command::Register);
    app.cursor = register - 1;
    key(&mut app, KeyCode::Right);
    let text = render(&mut app);
    assert!(!text.contains("THE  PEDDLER"), "not before a pause\n{text}");
    app.tick(1000);
    let text = render(&mut app);
    for want in [
        "THE  PEDDLER",
        "Bought here",
        "This shop",
        "All shops",
        "120",
        "Gold left",
        "400",
    ] {
        assert!(text.contains(want), "{want} missing\n{text}");
    }
    // Using the register does nothing.
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.run.gold, 400);
}

#[test]
pub(crate) fn the_receipt_lists_what_was_bought_here() {
    use gloam_middle::command::Command;
    let mut app = at_a_shop();
    let at = entry_index(&app, Command::BuyCard(0));
    app.cursor = at;
    key(&mut app, KeyCode::Enter);
    let name = app.session.run.deck.last().unwrap().def().display_name();
    let at = entry_index(&app, Command::Register);
    look_at(&mut app, at);
    let text = render(&mut app);
    assert!(text.contains(&name), "{name} missing\n{text}");
}

#[test]
pub(crate) fn looking_at_card_removal_shows_its_price_and_what_comes_next() {
    use gloam_middle::command::Command;
    let mut app = at_a_shop();
    let at = entry_index(&app, Command::ShopRemoval);
    look_at(&mut app, at);
    let text = render(&mut app);
    for want in [
        "Pay to remove a card",
        "Price",
        "75",
        "costs 25 more",
        "100",
        "Removed so far this run: 0",
    ] {
        assert!(text.contains(want), "{want} missing\n{text}");
    }
    assert!(!text.contains("You have"), "{text}");
}

/// The shop's removal picker, open and drawn.
pub(crate) fn at_the_removal_picker() -> App {
    use gloam_middle::command::Command;
    let mut app = at_a_shop();
    app.cursor = entry_index(&app, Command::ShopRemoval);
    key(&mut app, KeyCode::Enter);
    assert_eq!(
        app.session.picking,
        Some(gloam_middle::session::Pick::ShopRemoval)
    );
    render(&mut app);
    app
}

#[test]
pub(crate) fn clicking_a_card_to_remove_only_selects_it_and_confirm_removes_it() {
    let mut app = at_the_removal_picker();
    let (deck, gold) = (app.session.run.deck.len(), app.session.run.gold);
    let before = app.hits.len();
    assert!(app.session.removal_selected().is_none());
    assert!(
        !app.session.entries().iter().any(|e| e.title == "Confirm"),
        "no Confirm before a card is marked"
    );
    assert!(before > 0);
    click_hit(&mut app, Hit::Choice(1));
    assert_eq!(app.session.removal_selected(), Some(1));
    assert_eq!(
        (app.session.run.deck.len(), app.session.run.gold),
        (deck, gold)
    );
    let text = render(&mut app);
    assert!(
        text.contains("Confirm") && text.contains("Remove "),
        "{text}"
    );
    // Clicking the marked card again does not remove it.
    click_hit(&mut app, Hit::Choice(1));
    assert_eq!(app.session.removal_selected(), Some(1));
    assert_eq!(app.session.run.deck.len(), deck);
    // The Confirm button is a click target, and removes it for the price.
    render(&mut app);
    click_hit(&mut app, Hit::Choice(deck));
    assert_eq!(app.session.run.deck.len(), deck - 1);
    assert_eq!(app.session.run.gold, gold - 75);
    assert!(app.session.picking.is_none());
}

#[test]
pub(crate) fn clicking_another_card_moves_the_removal_selection() {
    let mut app = at_the_removal_picker();
    let deck = app.session.run.deck.len();
    click_hit(&mut app, Hit::Choice(1));
    render(&mut app);
    click_hit(&mut app, Hit::Choice(3));
    assert_eq!(app.session.removal_selected(), Some(3));
    assert_eq!(app.session.run.deck.len(), deck);
}

#[test]
pub(crate) fn enter_confirms_a_marked_card_and_cancel_leaves_the_deck_alone() {
    let mut app = at_the_removal_picker();
    let (deck, gold) = (app.session.run.deck.len(), app.session.run.gold);
    key(&mut app, KeyCode::Enter); // marks the first card
    assert_eq!(app.session.removal_selected(), Some(0));
    key(&mut app, KeyCode::Esc); // unmarks
    assert_eq!(app.session.removal_selected(), None);
    assert!(app.session.picking.is_some());
    key(&mut app, KeyCode::Esc); // leaves
    assert!(app.session.picking.is_none());
    assert_eq!(
        (app.session.run.deck.len(), app.session.run.gold),
        (deck, gold)
    );
    // Again: Enter, Enter removes.
    app.cursor = entry_index(&app, gloam_middle::command::Command::ShopRemoval);
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.run.deck.len(), deck - 1);
    assert_eq!(app.session.run.gold, gold - 75);
}

#[test]
pub(crate) fn looking_at_a_relic_shows_what_it_does_and_what_you_lack() {
    use gloam_middle::command::Command;
    let mut app = at_a_shop();
    app.session.run.gold = 10;
    let relic = match &app.session.run.room {
        Some(gloam_core::run::Room::Shop(s)) => s.relics[0],
        _ => unreachable!(),
    };
    let at = entry_index(&app, Command::BuyRelic(0));
    look_at(&mut app, at);
    let text = render(&mut app);
    assert!(text.contains(relic.item.name()), "{text}");
    assert!(text.contains("Price"), "{text}");
    assert!(
        text.contains(&format!("Short by {} gold", relic.price - 10)),
        "{text}"
    );
    assert!(!text.contains("You have"), "{text}");
}

#[test]
pub(crate) fn the_shop_can_be_pointed_at_and_clicked() {
    use gloam_middle::command::Command;
    let mut app = at_a_shop();
    render(&mut app);
    let leave = entry_index(&app, Command::Leave);
    click_hit(&mut app, Hit::Choice(leave));
    assert_eq!(app.session.screen(), Screen::Map);
}

/// The color of the cell at (x, y) after drawing.
pub(crate) fn fg_at(app: &mut App, x: u16, y: u16) -> Color {
    let mut terminal = Terminal::new(TestBackend::new(W, H)).unwrap();
    terminal.draw(|f| view::draw(app, f)).unwrap();
    terminal.backend().buffer()[(x, y)].fg
}

/// The top left corner of hand card `i`: the first cell of its frame.
pub(crate) fn hand_corner(app: &mut App, i: usize) -> (u16, u16) {
    render(app);
    let r = app
        .hits
        .iter()
        .find(|h| h.hit == Hit::Card(i))
        .expect("a hand card")
        .rect;
    (r.x, r.y)
}

#[test]
pub(crate) fn discarding_is_loudly_not_playing() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    let (x, y) = hand_corner(&mut app, 1);
    assert_ne!(fg_at(&mut app, x, y), theme::BAD);
    app.session.combat.as_mut().unwrap().combat_mut().phase = Phase::Discarding { count: 1 };
    let text = render(&mut app);
    assert!(
        text.contains("DISCARD") && text.contains("not a play"),
        "{text}"
    );
    assert_eq!(
        fg_at(&mut app, x, y),
        theme::BAD,
        "the hand has red frames while discarding"
    );
}

#[test]
pub(crate) fn aiming_a_card_dims_the_rest_of_the_hand() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    {
        let ui = app.session.combat.as_mut().unwrap();
        ui.combat_mut().hand[0].id = gloam_core::card::CardId::Cut;
        ui.select(0);
    }
    key(&mut app, KeyCode::Enter);
    assert!(app.session.combat.as_ref().unwrap().targeting.is_some());
    let (x, y) = hand_corner(&mut app, 1);
    let text = render(&mut app);
    assert!(text.contains("AIMING"), "{text}");
    assert_eq!(fg_at(&mut app, x, y), theme::DIM);
}

#[test]
pub(crate) fn the_map_can_be_looked_at_from_anywhere_in_a_run() {
    // A shop, a rest site and a fight.
    for mut app in [at_a_shop(), at_a_rest_site(), {
        let mut a = App::new(seed());
        into_fight(&mut a);
        a
    }] {
        let text = render(&mut app);
        assert!(text.contains("Map"), "{text}");
        click_hit(&mut app, Hit::MapButton);
        assert_eq!(
            app.session.ui.viewer.open,
            Some(gloam_tui::app::Overlay::Map)
        );
        let text = render(&mut app);
        assert!(text.contains("The map, act 1"), "{text}");
        assert!(text.contains("Legend"), "{text}");
        // Looking doesn't walk: there is nothing to click on it.
        assert!(!app.hits.iter().any(|h| matches!(h.hit, Hit::Node(_))));
        key(&mut app, KeyCode::Esc);
        assert_eq!(app.session.ui.viewer.open, None);
        // `m` does the same as the button, and again closes it.
        ch(&mut app, 'm');
        assert_eq!(
            app.session.ui.viewer.open,
            Some(gloam_tui::app::Overlay::Map)
        );
        ch(&mut app, 'm');
        assert_eq!(app.session.ui.viewer.open, None);
    }
}

#[test]
pub(crate) fn a_shop_that_was_left_can_be_gone_back_into() {
    use gloam_middle::command::Command;
    let mut app = at_a_shop();
    let at = entry_index(&app, Command::BuyCard(0));
    app.cursor = at;
    key(&mut app, KeyCode::Enter);
    let spent = app.session.run.stats.spent;
    let leave = entry_index(&app, Command::Leave);
    app.cursor = leave;
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Map);
    let text = render(&mut app);
    assert!(text.contains("You left the shop"), "{text}");
    assert!(text.contains("go back in"), "{text}");

    key(&mut app, KeyCode::Char('r'));
    assert_eq!(app.session.screen(), Screen::Shop);
    assert_eq!(app.session.run.stats.spent, spent);
    let text = render(&mut app);
    assert!(
        text.contains("SOLD"),
        "what was bought stays bought\n{text}"
    );
}

#[test]
pub(crate) fn going_back_in_works_with_the_mouse_too() {
    use gloam_middle::command::Command;
    let mut app = at_a_rest_site();
    let leave = app
        .session
        .entries()
        .iter()
        .position(|e| e.choice == Command::Leave)
        .unwrap();
    app.cursor = leave;
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Map);
    render(&mut app);
    click_hit(&mut app, Hit::Return);
    assert_eq!(app.session.screen(), Screen::Rest);
}

#[test]
pub(crate) fn the_way_back_closes_when_the_next_room_is_entered() {
    use gloam_middle::command::Command;
    let mut app = at_a_shop();
    let leave = entry_index(&app, Command::Leave);
    app.cursor = leave;
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Enter); // the first node on offer
    assert!(app.session.run.left_room.is_none());
    assert_ne!(app.session.screen(), Screen::Map);
    key(&mut app, KeyCode::Char('r'));
    assert_ne!(app.session.screen(), Screen::Shop);
}

#[test]
pub(crate) fn using_a_rest_site_leaves_nothing_to_go_back_to() {
    let mut app = at_a_rest_site();
    app.session.run.hp = 10;
    key(&mut app, KeyCode::Enter); // Rest
    assert_eq!(app.session.screen(), Screen::Map);
    let text = render(&mut app);
    assert!(!text.contains("You left"), "{text}");
    key(&mut app, KeyCode::Char('r'));
    assert_eq!(app.session.screen(), Screen::Map);
}

#[test]
pub(crate) fn relics_you_cannot_afford_are_grayed_out_like_the_cards() {
    use gloam_middle::command::Command;
    let mut app = at_a_shop();
    let at = entry_index(&app, Command::BuyRelic(0));
    // Somewhere else, so the relic isn't highlighted.
    app.cursor = 0;
    render(&mut app);
    let rect = app
        .hits
        .iter()
        .find(|h| h.hit == Hit::Choice(at))
        .unwrap()
        .rect;
    // The top left corner of its tile.
    let corner = (rect.x, rect.y);
    let can = fg_at(&mut app, corner.0, corner.1);
    assert_ne!(can, theme::DIM);
    app.session.run.gold = 1;
    let cannot = fg_at(&mut app, corner.0, corner.1);
    assert_eq!(cannot, theme::DIM);
}

#[test]
pub(crate) fn the_deck_can_be_sorted_and_filtered() {
    let mut app = App::new(seed());
    app.session.run.offers.clear();
    ch(&mut app, 'd');
    let all = app.overlay_len();
    assert_eq!(all, app.session.run.deck.len());
    let text = render(&mut app);
    for want in ["Sort: Default", "Type: All", "Rarity: All"] {
        assert!(text.contains(want), "{want} missing\n{text}");
    }
    // Type: attacks only.
    ch(&mut app, 'f');
    let attacks = app.overlay_cards();
    assert!(!attacks.is_empty() && attacks.len() < all);
    assert!(
        attacks
            .iter()
            .all(|c| c.def().kind == gloam_core::card::CardKind::Attack)
    );
    assert!(render(&mut app).contains("Type: Attack"));
    // Sorted by name.
    ch(&mut app, 's');
    let names: Vec<_> = app
        .overlay_cards()
        .iter()
        .map(|c| c.id.def().name)
        .collect();
    let mut sorted = names.clone();
    sorted.sort();
    assert_eq!(names, sorted);
    // The filters are the deck's own: closing and reopening keeps them.
    key(&mut app, KeyCode::Esc);
    ch(&mut app, 'd');
    assert_eq!(app.overlay_len(), attacks.len());
}

#[test]
pub(crate) fn the_deck_filters_work_with_the_mouse() {
    let mut app = App::new(seed());
    app.session.run.offers.clear();
    ch(&mut app, 'd');
    render(&mut app);
    click_hit(&mut app, Hit::View(1));
    assert!(app.session.ui.viewer.view.kind.is_some());
    render(&mut app);
    click_hit(&mut app, Hit::View(2));
    assert!(app.session.ui.viewer.view.rarity.is_some());
}

#[test]
pub(crate) fn the_piles_are_not_filtered_and_do_not_show_their_order() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    ch(&mut app, 'p');
    let text = render(&mut app);
    assert!(!text.contains("Sort:"), "{text}");
    ch(&mut app, 'f');
    assert_eq!(app.session.ui.viewer.view.kind, None);
    let names: Vec<_> = app
        .overlay_cards()
        .iter()
        .map(|c| c.id.def().name)
        .collect();
    let mut sorted = names.clone();
    sorted.sort();
    assert_eq!(names, sorted, "listed by name, not in draw order");
}

pub(crate) fn press_filter(app: &mut App, group: usize, item: usize) {
    if app.session.ui.library.focus != gloam_tui::app::LibFocus::Filters {
        ch(app, 'f');
    }
    let at = app
        .lib_filter_items()
        .iter()
        .position(|&x| x == (group, item))
        .expect("a filter item");
    key(app, KeyCode::Home);
    for _ in 0..at {
        key(app, KeyCode::Down);
    }
    key(app, KeyCode::Enter);
}

#[test]
pub(crate) fn the_library_cards_can_be_sorted_and_filtered() {
    let mut app = App::main_menu(seed());
    ch(&mut app, '3');
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Library);
    let all = app.library_len();
    let text = render(&mut app);
    assert!(
        text.contains("Filters") && text.contains("(•) Default"),
        "{text}"
    );
    // Starter cards only.
    press_filter(&mut app, 2, 0);
    assert!(app.library_len() < all);
    assert!(render(&mut app).contains("[✓] Starter"));
    // Nothing is selected past the end of the shorter list, and a new filter starts the
    // list from the top again.
    ch(&mut app, 'f');
    key(&mut app, KeyCode::End);
    assert!(app.session.ui.library.cursor < app.library_len());
    assert!(app.session.ui.library.scroll * 5 <= app.session.ui.library.cursor);
    press_filter(&mut app, 2, 3);
    assert_eq!(
        (app.session.ui.library.cursor, app.session.ui.library.scroll),
        (0, 0)
    );
    press_filter(&mut app, 2, 3);
    press_filter(&mut app, 2, 3);
    // Sorting by name changes the order, not the number.
    let n = app.library_len();
    press_filter(&mut app, 0, 1);
    assert_eq!(app.session.ui.library.cards.sort.name(), "Name");
    assert_eq!(app.library_len(), n);
    ch(&mut app, 'c');
    assert_eq!(app.library_len(), all);
    assert_eq!(
        app.session.ui.library.cards.sort.name(),
        "Name",
        "a sort is not a filter"
    );
    // The other tabs have their own columns.
    ch(&mut app, '2');
    let text = render(&mut app);
    assert!(
        text.contains("Belongs to") && !text.contains("(•) Name"),
        "{text}"
    );
}

#[test]
pub(crate) fn pointing_at_a_room_lights_the_way_to_it_even_when_it_is_out_of_reach() {
    let mut app = App::new(seed());
    app.session.run.offers.clear();
    render(&mut app);
    let run = &app.session.run;
    // A room two floors up: not clickable, but reachable.
    let far = run
        .available_nodes()
        .iter()
        .flat_map(|&a| run.map.node(a).next.clone())
        .flat_map(|b| run.map.node(b).next.clone())
        .next()
        .expect("a room two floors up");
    let path = gloam_tui::view::map::path_to(run, far);
    assert!(path.len() >= 3, "{path:?}");
    let (x, y) = center_of(&app, Hit::MapNode(far));
    assert!(app.hits.iter().all(|h| h.hit != Hit::Node(usize::MAX)));
    mouse(&mut app, MouseEventKind::Moved, x, y);
    assert_eq!(app.map_hover, Some(far));
    // It is a peek, in its own color; a room you can pick is the usual yellow.
    let buf = render_buf(&mut app);
    assert_eq!(buf[(x, y)].bg, gloam_tui::theme::PEEK);
    let near = app.session.run.available_nodes()[0];
    let (nx, ny) = center_of(&app, Hit::MapNode(near));
    mouse(&mut app, MouseEventKind::Moved, nx, ny);
    let buf = render_buf(&mut app);
    assert_eq!(buf[(nx, ny)].bg, gloam_tui::theme::SELECT);
    mouse(&mut app, MouseEventKind::Moved, x, y);
    render(&mut app);
    // Clicking it does nothing.
    mouse(&mut app, MouseEventKind::Down(MouseButton::Left), x, y);
    assert_eq!(app.session.screen(), Screen::Map);
    // Moving off clears it.
    mouse(&mut app, MouseEventKind::Moved, 0, 0);
    assert_eq!(app.map_hover, None);
}

#[test]
pub(crate) fn a_room_behind_you_lights_only_itself() {
    let mut app = App::new(seed());
    app.session.run.offers.clear();
    let start = app.session.run.available_nodes()[0];
    let path = gloam_tui::view::map::path_to(&app.session.run, start);
    assert!(path.contains(&start));
    app.session.run.position = Some(start);
    app.session.run.visited.push(start);
    let other = app
        .session
        .run
        .map
        .nodes
        .iter()
        .position(|n| n.floor == 0)
        .unwrap();
    assert_eq!(
        gloam_tui::view::map::path_to(&app.session.run, other),
        vec![other]
    );
}
