#[allow(unused_imports)]
use crate::{
    animation::*, common::*, events::*, events_more::*, fuzz::*, history::*, incense::*,
    keyboard::*, library_anim::*, menu_library::*, mouse::*, piles::*, pin::*, previews::*,
    render::*, run_end::*, shop::*, tooltips::*, upgrade_popup::*,
};

// ---- quick play -----------------------------------------------------------

/// Choose the entry with `choice` from the current list.
pub(crate) fn choose(app: &mut App, choice: Command) {
    let at = app
        .session
        .entries()
        .iter()
        .position(|e| e.choice == choice)
        .unwrap_or_else(|| panic!("no entry for {choice:?}"));
    app.cursor = at;
    key(app, KeyCode::Enter);
}

/// A Quick Play run started from the title, past the ancient, on the card pool.
pub(crate) fn quick_app() -> App {
    let mut app = App::main_menu(seed());
    choose(&mut app, Command::QuickPlay);
    assert_eq!(app.session.mode, Mode::NewRun);
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Ancient);
    key(&mut app, KeyCode::Enter); // first boon
    app.tick(view::PLANT_MS);
    app
}

pub(crate) fn offer(kind: OfferKind, card: CardRef) -> Offer {
    Offer {
        kind,
        taken: false,
        relic: None,
        incense: None,
        cards: if kind == OfferKind::TwoCards {
            vec![card, card]
        } else {
            Vec::new()
        },
    }
}

#[test]
pub(crate) fn quick_play_starts_from_the_title() {
    let mut app = App::main_menu(seed());
    let text = render(&mut app);
    assert!(text.contains("Quick Play"), "{text}");
    choose(&mut app, Command::QuickPlay);
    assert_eq!(app.session.mode, Mode::NewRun);
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.run.mode, RunMode::Quick);
    assert_eq!(app.session.run.seed, seed());
    assert_eq!(app.session.screen(), Screen::Ancient);
    // The plain start still plays a normal run.
    let mut normal = App::main_menu(seed());
    choose(&mut normal, Command::StartRun);
    key(&mut normal, KeyCode::Enter);
    assert_eq!(normal.session.run.mode, RunMode::Normal);
}

#[test]
pub(crate) fn the_pool_toggles_up_to_three_and_confirms() {
    let mut app = quick_app();
    assert_eq!(app.session.screen(), Screen::QuickPool);
    let entries = app.session.entries();
    assert_eq!(entries.len(), 21, "20 cards and Confirm");
    assert_eq!(entries[20].choice, Command::PoolConfirm);
    let pool = app.session.run.quick_pool.clone();
    let text = render(&mut app);
    assert!(text.contains("Take up to 3 (0 selected)"), "{text}");
    for i in 0..3 {
        choose(&mut app, Command::PoolToggle(i));
    }
    assert_eq!(app.session.quick_selected, vec![0, 1, 2]);
    assert!(render(&mut app).contains("Take up to 3 (3 selected)"));
    // A fourth does nothing, and a second press deselects.
    choose(&mut app, Command::PoolToggle(3));
    assert_eq!(app.session.quick_selected, vec![0, 1, 2]);
    choose(&mut app, Command::PoolToggle(0));
    assert_eq!(app.session.quick_selected, vec![1, 2]);
    let deck = app.session.run.deck.len();
    choose(&mut app, Command::PoolConfirm);
    assert_eq!(app.session.run.deck.len(), deck + 2);
    assert_eq!(app.session.run.deck[deck].id, pool[1]);
    assert_eq!(app.session.run.deck[deck + 1].id, pool[2]);
    assert!(app.session.quick_selected.is_empty());
    assert_eq!(app.session.screen(), Screen::Map);
}

#[test]
pub(crate) fn the_pool_draws_20_cards_in_a_grid_at_150x40() {
    let mut app = quick_app();
    assert_eq!(app.session.screen(), Screen::QuickPool);
    let text = render_at(&mut app, 150, 40);
    for id in app.session.run.quick_pool.clone() {
        let name = CardRef::from(id).def().display_name();
        assert!(text.contains(&name), "missing {name}\n{text}");
    }
    assert!(text.contains("Confirm"), "{text}");
    for i in 0..20 {
        center_of(&app, Hit::PoolCard(i));
    }
    center_of(&app, Hit::PoolConfirm);
    // No two cards overlap, and all stay on the screen.
    let rects: Vec<_> = (0..20)
        .map(|i| {
            let (x, y) = center_of(&app, Hit::PoolCard(i));
            assert!(x < 150 && y < 40);
            (x, y)
        })
        .collect();
    let mut seen = rects.clone();
    seen.sort();
    seen.dedup();
    assert_eq!(seen.len(), 20);
}

#[test]
pub(crate) fn clicking_a_pool_card_selects_it_and_again_deselects() {
    let mut app = quick_app();
    render(&mut app);
    click_hit(&mut app, Hit::PoolCard(4));
    assert_eq!(app.session.quick_selected, vec![4]);
    assert!(render(&mut app).contains("Take up to 3 (1 selected)"));
    click_hit(&mut app, Hit::PoolCard(4));
    assert!(app.session.quick_selected.is_empty());
}

#[test]
pub(crate) fn a_fourth_click_does_nothing_and_confirm_takes_the_selected_cards() {
    let mut app = quick_app();
    let pool = app.session.run.quick_pool.clone();
    let deck = app.session.run.deck.len();
    render(&mut app);
    for i in [2, 7, 11, 15] {
        click_hit(&mut app, Hit::PoolCard(i));
    }
    assert_eq!(app.session.quick_selected, vec![2, 7, 11]);
    render(&mut app);
    click_hit(&mut app, Hit::PoolConfirm);
    assert_eq!(app.session.run.deck.len(), deck + 3);
    assert_eq!(app.session.run.deck[deck].id, pool[2]);
    assert_eq!(app.session.run.deck[deck + 2].id, pool[11]);
    assert_eq!(app.session.screen(), Screen::Map);
}

#[test]
pub(crate) fn the_pool_grid_moves_by_card_and_row_with_the_arrows() {
    let mut app = quick_app();
    app.cursor = 0;
    key(&mut app, KeyCode::Right);
    assert_eq!(app.cursor, 1);
    key(&mut app, KeyCode::Down);
    assert_eq!(app.cursor, 6);
    key(&mut app, KeyCode::Left);
    key(&mut app, KeyCode::Up);
    assert_eq!(app.cursor, 0);
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.quick_selected, vec![0]);
}

#[test]
pub(crate) fn the_pool_confirms_with_nothing_taken() {
    let mut app = quick_app();
    let deck = app.session.run.deck.len();
    choose(&mut app, Command::PoolConfirm);
    assert_eq!(app.session.run.deck.len(), deck);
    assert_eq!(app.session.screen(), Screen::Map);
}

#[test]
pub(crate) fn the_quick_shop_shows_its_offers_and_takes_three() {
    let mut app = quick_app();
    choose(&mut app, Command::PoolConfirm);
    let card = app.session.run.deck[0];
    let kinds = [
        OfferKind::Heal,
        OfferKind::Vitality,
        OfferKind::RandomUpgrade,
        OfferKind::PickUpgrade,
        OfferKind::Removal,
        OfferKind::TwoCards,
    ];
    app.session.run.room = Some(Room::QuickShop(QuickShop {
        offers: kinds.iter().map(|k| offer(*k, card)).collect(),
        taken: 0,
    }));
    assert_eq!(app.session.screen(), Screen::QuickShop);
    let entries = app.session.entries();
    assert_eq!(entries.len(), 7, "six offers and Leave");
    assert_eq!(entries[6].choice, Command::Leave);
    let text = render(&mut app);
    for k in kinds {
        assert!(text.contains(k.name()), "{} missing\n{text}", k.name());
    }

    let max = app.session.run.max_hp;
    choose(&mut app, Command::TakeOffer(1)); // Vitality
    assert_eq!(app.session.run.max_hp, max + 8);
    assert!(render(&mut app).contains("TAKEN"));
    // Taking it again is refused.
    choose(&mut app, Command::TakeOffer(1));
    assert_eq!(app.session.run.max_hp, max + 8);

    // Removal asks for a card of the deck, and Back spends nothing.
    let deck = app.session.run.deck.len();
    choose(&mut app, Command::TakeOffer(4));
    assert_eq!(app.session.picking, Some(Pick::QuickOffer(4)));
    assert_eq!(
        app.session.pick_kind(),
        Some(gloam_core::event_room::PickKind::Remove)
    );
    choose(&mut app, Command::BackFromPick);
    assert!(app.session.picking.is_none());
    assert_eq!(app.session.run.deck.len(), deck);
    choose(&mut app, Command::TakeOffer(4));
    choose(&mut app, Command::Pick(0));
    assert_eq!(app.session.run.deck.len(), deck, "only marked so far");
    choose(&mut app, Command::Pick(0));
    assert_eq!(app.session.run.deck.len(), deck - 1);
    assert_eq!(app.session.screen(), Screen::QuickShop);

    choose(&mut app, Command::TakeOffer(0)); // Heal: the third
    assert_eq!(app.session.run.hp, app.session.run.max_hp);
    // A fourth is refused, with a word about it.
    app.session.notice = None;
    let deck = app.session.run.deck.len();
    choose(&mut app, Command::TakeOffer(5));
    assert!(app.session.notice.is_some());
    assert_eq!(app.session.run.deck.len(), deck);

    // Leaving still works after the third pick.
    choose(&mut app, Command::Leave);
    assert_eq!(app.session.screen(), Screen::Map);
}

#[test]
pub(crate) fn the_rare_card_offer_opens_the_rewards_and_comes_back_to_the_shop() {
    let mut app = quick_app();
    choose(&mut app, Command::PoolConfirm);
    let card = app.session.run.deck[0];
    app.session.run.room = Some(Room::QuickShop(QuickShop {
        offers: vec![offer(OfferKind::RareCards, card)],
        taken: 0,
    }));
    if let Some(Room::QuickShop(shop)) = &mut app.session.run.room {
        shop.offers[0].cards = vec![card];
    }
    choose(&mut app, Command::TakeOffer(0));
    assert_eq!(app.session.screen(), Screen::Rewards);
    choose(&mut app, Command::RewardCards);
    choose(&mut app, Command::RewardCard(0));
    assert_eq!(app.session.screen(), Screen::QuickShop);
}

#[test]
pub(crate) fn the_quick_map_has_eight_nodes_and_fits_150x40() {
    let mut app = quick_app();
    choose(&mut app, Command::PoolConfirm);
    assert_eq!(app.session.screen(), Screen::Map);
    let text = render_at(&mut app, 150, 40);
    assert!(text.contains("Floor 0/7"), "{text}");
    let map = &app.session.run.map;
    assert_eq!(map.nodes.len(), 8);
    for node in &map.nodes {
        if node.kind == gloam_core::map::NodeKind::Boss {
            continue;
        }
        let token = view::map::token(node.kind, false);
        assert!(text.contains(&token), "{token} missing\n{text}");
    }
    let nodes = app
        .hits
        .iter()
        .filter(|h| matches!(h.hit, Hit::MapNode(_)))
        .count();
    assert_eq!(nodes, 8, "every node is on screen\n{text}");
}

#[test]
pub(crate) fn a_quick_run_resumes_from_a_save_mid_pool() {
    use gloam_middle::session::SaveOp;
    let mut a = quick_app();
    choose(&mut a, Command::PoolToggle(4));
    let pool = a.session.run.quick_pool.clone();
    let saved = match a.session.take_pending_save() {
        Some(SaveOp::Write(s)) => *s,
        other => panic!("{other:?}"),
    };
    let saved: gloam_middle::save::SavedRun =
        serde_json::from_str(&serde_json::to_string(&saved).unwrap()).unwrap();
    let mut b = App::main_menu(Seed::from_bits(99));
    b.session.resume = Some(saved);
    choose(&mut b, Command::Continue);
    assert_eq!(b.session.run.mode, RunMode::Quick);
    assert_eq!(b.session.screen(), Screen::QuickPool);
    assert_eq!(b.session.run.quick_pool, pool);
    assert!(b.session.quick_selected.is_empty());
    choose(&mut b, Command::PoolConfirm);
    assert_eq!(b.session.screen(), Screen::Map);
}

// ---- quick play: the final fixes -------------------------------------------

/// The line of the top bar (it names the floor).
pub(crate) fn top_bar(text: &str) -> String {
    text.lines()
        .find(|l| l.contains("Floor"))
        .unwrap_or_else(|| {
            panic!(
                "no top bar
{text}"
            )
        })
        .to_string()
}

#[test]
pub(crate) fn quick_play_hides_gold_from_the_status_bar_and_normal_keeps_it() {
    let mut quick = quick_app();
    choose(&mut quick, Command::PoolConfirm);
    assert_eq!(quick.session.screen(), Screen::Map);
    let bar = top_bar(&render(&mut quick));
    assert!(!bar.to_lowercase().contains("gold"), "{bar}");
    assert!(bar.contains("HP"), "{bar}");
    let mut normal = App::new(seed());
    normal.session.run.offers.clear();
    let bar = top_bar(&render(&mut normal));
    assert!(bar.contains("Gold"), "{bar}");
}

#[test]
pub(crate) fn quick_play_spoils_show_no_gold() {
    let mut quick = quick_app();
    choose(&mut quick, Command::PoolConfirm);
    let card = quick.session.run.deck[0].id;
    quick.session.run.rewards = Some(gloam_core::rewards::Rewards {
        gold: None,
        cards: Some(vec![CardRef::from(card)]),
        extra_cards: None,
        then_cards: None,
        relic: None,
        incense: None,
    });
    quick.session.rewards_open = true;
    assert_eq!(quick.session.screen(), Screen::Rewards);
    let text = render(&mut quick);
    assert!(!text.to_lowercase().contains("gold"), "{text}");
}

#[test]
pub(crate) fn a_quick_win_says_three_bosses_like_a_normal_one() {
    let mut normal = won_run();
    let text = render(&mut normal);
    assert!(text.contains("3 bosses have fallen"), "{text}");
    assert!(text.contains("3 bosses beaten"), "{text}");
    let mut quick = won_run();
    quick.session.run.mode = RunMode::Quick;
    let text = render(&mut quick);
    assert!(text.contains("3 bosses have fallen"), "{text}");
    assert!(text.contains("3 bosses beaten"), "{text}");
}

/// A Quick run on the map with a free shop of these offers.
pub(crate) fn quick_shop_app(kinds: &[OfferKind]) -> App {
    let mut app = quick_app();
    choose(&mut app, Command::PoolConfirm);
    let card = app.session.run.deck[0];
    app.session.run.room = Some(Room::QuickShop(QuickShop {
        offers: kinds
            .iter()
            .map(|k| {
                let mut o = offer(*k, card);
                if *k == OfferKind::RareCards {
                    o.cards = vec![card];
                }
                o
            })
            .collect(),
        taken: 0,
    }));
    app
}

#[test]
pub(crate) fn a_rare_choice_left_unclaimed_is_spent_and_does_not_come_back() {
    let mut app = quick_shop_app(&[OfferKind::RareCards, OfferKind::Heal, OfferKind::Vitality]);
    choose(&mut app, Command::TakeOffer(0));
    assert_eq!(app.session.screen(), Screen::Rewards);
    choose(&mut app, Command::Proceed);
    assert_eq!(app.session.screen(), Screen::QuickShop);
    assert!(app.session.run.rewards.is_none(), "the offer is spent");
    // Another offer does not bring it back.
    choose(&mut app, Command::TakeOffer(1));
    assert_eq!(app.session.screen(), Screen::QuickShop);
    assert!(!app.session.rewards_open && app.session.run.rewards.is_none());
    // Nor does Esc on the spoils leave it behind.
    let mut app = quick_shop_app(&[OfferKind::RareCards, OfferKind::Heal]);
    choose(&mut app, Command::TakeOffer(0));
    key(&mut app, KeyCode::Esc);
    assert_eq!(app.session.screen(), Screen::QuickShop);
    assert!(app.session.run.rewards.is_none());
    choose(&mut app, Command::TakeOffer(1));
    assert_eq!(app.session.screen(), Screen::QuickShop);
}

#[test]
pub(crate) fn the_rare_choice_as_the_third_offer_opens_and_closes_cleanly() {
    let mut app = quick_shop_app(&[OfferKind::Heal, OfferKind::Vitality, OfferKind::RareCards]);
    choose(&mut app, Command::TakeOffer(0));
    choose(&mut app, Command::TakeOffer(1));
    assert_eq!(app.session.screen(), Screen::QuickShop);
    choose(&mut app, Command::TakeOffer(2));
    assert_eq!(
        app.session.screen(),
        Screen::Rewards,
        "the third pick opens it"
    );
    let deck = app.session.run.deck.len();
    choose(&mut app, Command::RewardCards);
    choose(&mut app, Command::RewardCard(0));
    assert_eq!(app.session.run.deck.len(), deck + 1);
    assert_eq!(app.session.screen(), Screen::QuickShop);
    assert!(app.session.run.rewards.is_none() && !app.session.rewards_open);
}

#[test]
pub(crate) fn taking_another_offer_never_opens_stray_rewards() {
    let mut app = quick_shop_app(&[OfferKind::Heal, OfferKind::Vitality]);
    let card = app.session.run.deck[0].id;
    // Something left over in the rewards that is not the rare choice just taken.
    app.session.run.rewards = Some(gloam_core::rewards::Rewards {
        gold: None,
        cards: Some(vec![CardRef::from(card)]),
        extra_cards: None,
        then_cards: None,
        relic: None,
        incense: None,
    });
    app.session.rewards_open = false;
    choose(&mut app, Command::TakeOffer(0));
    assert_eq!(app.session.screen(), Screen::QuickShop);
}

#[test]
pub(crate) fn a_full_shop_shows_the_rest_as_unavailable_with_a_reason() {
    let mut app = quick_shop_app(&[
        OfferKind::Heal,
        OfferKind::Vitality,
        OfferKind::RandomUpgrade,
        OfferKind::TwoCards,
    ]);
    for i in 0..2 {
        choose(&mut app, Command::TakeOffer(i));
    }
    assert!(app.session.entries()[3].enabled, "two taken: still open");
    choose(&mut app, Command::TakeOffer(2));
    let entries = app.session.entries();
    assert!(!entries[3].enabled);
    assert!(entries[3].why_not.is_some());
    assert!(entries.last().unwrap().enabled, "Leave stays");
    let text = render(&mut app);
    assert!(text.contains("3 offers"), "{text}");
}

#[test]
pub(crate) fn etching_needle_makes_the_hand_selectable_and_esc_does_nothing() {
    use gloam_core::card::CardId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, &[CardId::EtchingNeedle, CardId::Cut, CardId::Cut]);
    app.session.combat.as_mut().unwrap().combat.player.energy = 3;
    app.session.combat.as_mut().unwrap().select(0);
    key(&mut app, KeyCode::Enter);
    assert!(matches!(
        app.session.combat.as_ref().unwrap().combat.phase,
        Phase::PickingCard { .. }
    ));
    let text = render(&mut app);
    assert!(
        text.contains("Choose a card: it costs 1 less this fight"),
        "{text}"
    );
    // Nothing else acts, and Esc does nothing.
    key(&mut app, KeyCode::Esc);
    ch(&mut app, 'e');
    assert!(matches!(
        app.session.combat.as_ref().unwrap().combat.phase,
        Phase::PickingCard { .. }
    ));
    // The hand is selectable: pick the second card.
    app.session.combat.as_mut().unwrap().select(1);
    key(&mut app, KeyCode::Enter);
    let ui = app.session.combat.as_ref().unwrap();
    assert_eq!(ui.combat.phase, Phase::PlayerTurn);
    assert_eq!(ui.combat.cost_of(&ui.combat.hand[1]), 0);
    assert_eq!(ui.combat.cost_of(&ui.combat.hand[0]), 1);
}

#[test]
pub(crate) fn etching_needle_picks_a_card_by_click() {
    use gloam_core::card::CardId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, &[CardId::EtchingNeedle, CardId::Cut, CardId::Cut]);
    app.session.combat.as_mut().unwrap().combat.player.energy = 3;
    app.session.combat.as_mut().unwrap().select(0);
    key(&mut app, KeyCode::Enter);
    render(&mut app);
    click_hit(&mut app, Hit::EndTurn);
    assert!(matches!(
        app.session.combat.as_ref().unwrap().combat.phase,
        Phase::PickingCard { .. }
    ));
    click_hit(&mut app, Hit::Card(0));
    let ui = app.session.combat.as_ref().unwrap();
    assert_eq!(ui.combat.phase, Phase::PlayerTurn);
    assert_eq!(ui.combat.cost_of(&ui.combat.hand[0]), 0);
}

#[test]
pub(crate) fn second_breath_picks_an_incense_from_its_menu_and_keeps_it() {
    use gloam_core::card::CardId;
    use gloam_core::incense::IncenseId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, &[CardId::SecondBreath, CardId::Cut]);
    let c = &mut app.session.combat.as_mut().unwrap().combat;
    c.incense = [Some(IncenseId::Seedling), Some(IncenseId::Stone), None];
    c.player.energy = 3;
    app.session.combat.as_mut().unwrap().select(0);
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Enter);
    assert_eq!(
        app.session.combat.as_ref().unwrap().combat.phase,
        Phase::PickingIncense
    );
    let text = render(&mut app);
    assert!(text.contains("Choose an incense"), "{text}");
    // Esc and end turn do nothing.
    key(&mut app, KeyCode::Esc);
    ch(&mut app, 'e');
    assert_eq!(
        app.session.combat.as_ref().unwrap().combat.phase,
        Phase::PickingIncense
    );
    // Seedling can't be picked: its menu's pick row is refused.
    key(&mut app, KeyCode::F(1));
    key(&mut app, KeyCode::Enter);
    assert_eq!(
        app.session.combat.as_ref().unwrap().combat.phase,
        Phase::PickingIncense
    );
    key(&mut app, KeyCode::Esc);
    key(&mut app, KeyCode::F(2));
    key(&mut app, KeyCode::Enter);
    let ui = app.session.combat.as_ref().unwrap();
    assert_eq!(ui.combat.phase, Phase::PlayerTurn);
    assert_eq!(ui.combat.player.block, 14);
    assert_eq!(ui.combat.incense[1], Some(IncenseId::Stone));
}

#[test]
pub(crate) fn a_card_that_needs_a_free_slot_or_an_incense_says_so_and_not_energy() {
    use gloam_core::card::CardId;
    use gloam_core::incense::IncenseId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, &[CardId::Censer, CardId::SecondBreath]);
    let c = &mut app.session.combat.as_mut().unwrap().combat;
    c.player.energy = 3;
    c.incense = [Some(IncenseId::Stone); 3];
    c.incense[0] = Some(IncenseId::Seedling);
    c.incense[1] = Some(IncenseId::Seedling);
    c.incense[2] = Some(IncenseId::Seedling);
    app.session.combat.as_mut().unwrap().play(0);
    app.session.combat.as_mut().unwrap().play(1);
    let log = &app.session.combat.as_ref().unwrap().log;
    assert_eq!(
        log.iter().filter(|l| l.contains("can't be played")).count(),
        2,
        "{log:?}"
    );
    assert!(log.iter().all(|l| !l.contains("energy")), "{log:?}");
}

#[test]
pub(crate) fn the_heirloom_locket_asks_for_a_card_and_will_not_be_put_off() {
    use gloam_core::ancient::{Boon, Gain};
    use gloam_core::relic::RelicId;
    let mut app = App::new(seed());
    app.session.run.offers = vec![Boon::gift(Gain::Relic(RelicId::HeirloomLocket))];
    key(&mut app, KeyCode::Enter);
    app.tick(view::PLANT_MS);
    assert!(
        app.session.picking.is_some(),
        "the card picker opens by itself"
    );
    let text = render(&mut app);
    assert!(text.contains("Make which card Innate?"), "{text}");
    // Esc and a right click do not close it, and say why.
    key(&mut app, KeyCode::Esc);
    assert!(app.session.picking.is_some());
    assert!(
        app.session
            .notice
            .as_deref()
            .is_some_and(|n| n.contains("Locket"))
    );
    mouse(&mut app, MouseEventKind::Down(MouseButton::Right), 10, 10);
    assert!(app.session.picking.is_some());
    // Choosing a card closes it and marks that card.
    key(&mut app, KeyCode::Enter);
    assert!(app.session.picking.is_none());
    assert_eq!(app.session.run.innate_pending, 0);
    assert_eq!(app.session.run.deck.iter().filter(|c| c.innate).count(), 1);
    assert!(app.session.run.deck[0].innate);
    assert_eq!(app.session.screen(), Screen::Map);
    // The deck shows it as Innate.
    ch(&mut app, 'd');
    let text = render(&mut app);
    assert!(text.contains("Innate"), "{text}");
}

#[test]
pub(crate) fn the_locket_picker_dims_junk_has_no_back_and_ignores_a_dimmed_card() {
    use gloam_core::ancient::{Boon, Gain};
    use gloam_core::card::CardRef;
    use gloam_core::relic::RelicId;
    let mut app = App::new(seed());
    app.session.run.deck.insert(0, CardRef::new(CardId::Doubt));
    app.session.run.offers = vec![Boon::gift(Gain::Relic(RelicId::HeirloomLocket))];
    key(&mut app, KeyCode::Enter);
    app.tick(view::PLANT_MS);
    assert!(app.session.picking.is_some());
    render(&mut app);
    assert!(
        !app.hits
            .iter()
            .any(|h| h.hit == Hit::Choice(app.session.run.deck.len())),
        "no Back button"
    );
    assert_eq!(
        app.session.entries().len(),
        app.session.run.deck.len(),
        "no Back entry"
    );
    assert!(!app.session.entries()[0].enabled, "the Doubt is dimmed");
    assert!(app.session.entries()[1].enabled);
    // Card 0 is the Doubt: a no-op with a notice, and the pick stays owed.
    app.cursor = 0;
    key(&mut app, KeyCode::Enter);
    assert!(app.session.picking.is_some());
    assert_eq!(app.session.run.innate_pending, 1);
    assert!(app.session.notice.is_some());
    assert!(!app.session.run.deck[0].innate);
    app.cursor = 1;
    key(&mut app, KeyCode::Enter);
    assert!(app.session.run.deck[1].innate);
    assert_eq!(app.session.run.innate_pending, 0);
}
