//! The session without a screen: what each screen offers, and the state around it.

use gloam_core::seed::Seed;
use gloam_middle::combat_session::CombatSession;
use gloam_middle::session::{Mode, Pick, Screen, Session};

type S = Session<CombatSession>;

fn menu(seed: Seed) -> S {
    Session::new(seed)
}

fn seed() -> Seed {
    "K7QM-X2PA".parse().unwrap()
}

fn titles(s: &S) -> Vec<String> {
    s.entries().into_iter().map(|e| e.title).collect()
}

fn line(label: &str, s: &S) -> String {
    format!("{label}: {}", titles(s).join(" | "))
}

/// Every screen's entries for the run of `seed`, one line per screen.
fn scenario(seed: &str) -> Vec<String> {
    use gloam_core::event_room::{EventId, EventRoom};
    use gloam_core::run::Room;
    use gloam_core::seed::{Seed, Stream};
    use gloam_core::shop::Shop;
    let seed: Seed = seed.parse().unwrap();
    let mut out = Vec::new();

    let mut s = menu(seed);
    out.push(line("title", &s));
    s.start_run();
    let saved = s.snapshot();
    out.push(line("ancient", &s));

    s.run.offers.clear();
    s.run.room = Some(Room::Rest);
    out.push(line("rest", &s));
    s.picking = Some(Pick::RestUpgrade);
    out.push(line("pick upgrade", &s));
    s.picking = None;

    s.run.gold = 400;
    let mut rng = seed.stream_n(Stream::Shop, 1);
    s.run.room = Some(Room::Shop(Shop::roll(
        gloam_core::character::Character::Haunter,
        &s.run.relics,
        0,
        2,
        0,
        &mut rng,
    )));
    out.push(line("shop", &s));
    for id in EventId::ALL {
        s.run.room = Some(Room::Event(EventRoom { id, result: None }));
        out.push(line(&format!("event {id:?}"), &s));
    }
    s.run.room = None;
    s.run.act_complete = true;
    out.push(line("act complete", &s));
    s.run.act_complete = false;
    s.run.dead = true;
    out.push(line("game over", &s));

    let mut t = menu(seed);
    t.resume = Some(saved);
    out.push(line("title with a saved run", &t));

    let mut q = menu(seed);
    q.menu.quick = true;
    q.start_run();
    q.run.offers.clear();
    out.push(line("quick pool", &q));
    q.apply(gloam_middle::command::Command::PoolConfirm);
    let card = q.run.deck[0];
    let offer = |kind| gloam_core::quick_shop::Offer {
        kind,
        taken: false,
        relic: None,
        incense: None,
        cards: vec![card, card],
    };
    q.run.room = Some(Room::QuickShop(gloam_core::quick_shop::QuickShop {
        offers: gloam_core::quick_shop::OfferKind::ALL
            .into_iter()
            .map(offer)
            .collect(),
        taken: 0,
    }));
    out.push(line("quick shop", &q));
    out
}
/// The titles of every screen's entries, taken from the app before they moved here.
const GOLDEN: &str = r##"## K7QM-X2PA
title: Start run | Quick Play | Library | Run history | Settings | Quit
ancient: [Gift] Pedlar's Coin | [Bargain] Haggler's Lamp | [Bargain] Beacon Lens
rest:  Rest |  Upgrade a card | Leave
pick upgrade:  Cut  [1] |  Cut  [1] |  Cut  [1] |  Cut  [1] |  Cut  [1] |  Shroud  [1] |  Shroud  [1] |  Shroud  [1] |  Shroud  [1] |  Shroud  [1] |  Fade  [1] |  Sting  [0] | Back
shop: Wild Dash+  [0] | Septic Cut  [1] | Ambush  [1] | Flurry  [1] | Skitter  [0] |  Heartwood |  Adder Fang |  Venom Incense |  Life Incense | Borrowed Hand  [1] | Blood Price  [1] |  Remove a card | Register | Leave
event KnuckleboneHag: Wager gold | Give blood | Walk on
event WickShrine: Light a wick | Snuff a wick | Walk on
event MirrorPool: Step through | Drink | Walk on
event PaleTithe: Take the relic | Take the coin | Walk on
event LampInTheReeds: Follow the light | Walk on
event FogPeddler: Carry his jars | Breathe a jar | Walk on
event HungryReeds: Let it taste you | Let it feed | Walk on
event SleepersBed: Sleep deep | Close your eyes a moment | Walk on
event FacelessSmith: Take the brand | Pay in blood instead | Walk on
event TinkersCart: Buy a find | Swap a card | Walk on
event LostAndFound: Rummage | Dig deep | Walk on
event StrangersLedger: Take your pick | Take the lot | Walk on
event Auction: Bid gold | Bid blood | Walk on
act complete: Onward
game over: Main menu | Quit
title with a saved run: Continue run | Start new run | Quick Play | Library | Run history | Settings | Quit
quick pool: [ ] Gale  [1] | [ ] Slipstream  [1] | [ ] Ambush  [1] | [ ] Sliver Storm  [1] | [ ] Creeping Rot  [1] | [ ] Needle Storm  [2] | [ ] Skitter  [0] | [ ] Septic Cut  [1] | [ ] Dusk Cloak  [1] | [ ] Slink  [1] | [ ] Flurry  [1] | [ ] Dread Gaze  [1] | [ ] Lost Lullaby  [1] | [ ] Grudge  [1] | [ ] Fleeting Cut  [0] | [ ] Venom Kiss  [1] | [ ] Deep Sleep  [2] | [ ] Shuffle Step  [0] | [ ] Siphon  [1] | [ ] Curdle  [2] | Confirm (0/3)
quick shop: Random relic | Rare card choice | Two cards | Random upgrade | Pick an upgrade | Remove a card | Incense | Heal | Vitality | Leave
## 4NP5-QR6S
title: Start run | Quick Play | Library | Run history | Settings | Quit
ancient: [Gift] Oil Purse | [Bargain] Overfull Satchel | [Bargain] Merchant's Lamp
rest:  Rest |  Upgrade a card | Leave
pick upgrade:  Cut  [1] |  Cut  [1] |  Cut  [1] |  Cut  [1] |  Cut  [1] |  Shroud  [1] |  Shroud  [1] |  Shroud  [1] |  Shroud  [1] |  Shroud  [1] |  Fade  [1] |  Sting  [0] | Back
shop: Venom Kiss  [1] | Sliver Storm+  [1] | Slipstream  [1] | Ambush  [1] | Siphon  [1] |  Tin Candle |  Hearth Tongs |  Grace Incense |  Hex Incense | Still Water  [2] | Censer  [1] |  Remove a card | Register | Leave
event KnuckleboneHag: Wager gold | Give blood | Walk on
event WickShrine: Light a wick | Snuff a wick | Walk on
event MirrorPool: Step through | Drink | Walk on
event PaleTithe: Take the relic | Take the coin | Walk on
event LampInTheReeds: Follow the light | Walk on
event FogPeddler: Carry his jars | Breathe a jar | Walk on
event HungryReeds: Let it taste you | Let it feed | Walk on
event SleepersBed: Sleep deep | Close your eyes a moment | Walk on
event FacelessSmith: Take the brand | Pay in blood instead | Walk on
event TinkersCart: Buy a find | Swap a card | Walk on
event LostAndFound: Rummage | Dig deep | Walk on
event StrangersLedger: Take your pick | Take the lot | Walk on
event Auction: Bid gold | Bid blood | Walk on
act complete: Onward
game over: Main menu | Quit
title with a saved run: Continue run | Start new run | Quick Play | Library | Run history | Settings | Quit
quick pool: [ ] Fleeting Cut  [0] | [ ] Gale  [1] | [ ] Skitter  [0] | [ ] Sliver Storm  [1] | [ ] Slipstream  [1] | [ ] Plague Cloud  [1] | [ ] Deep Sleep  [2] | [ ] Bramble Veil  [1] | [ ] Needle Storm  [2] | [ ] Venom Kiss  [1] | [ ] Curdle  [2] | [ ] Flurry  [1] | [ ] Wild Dash  [1] | [ ] Siphon  [1] | [ ] Lost Lullaby  [1] | [ ] Miasma  [1] | [ ] Dread Gaze  [1] | [ ] Ambush  [1] | [ ] Shuffle Step  [0] | [ ] Dusk Cloak  [1] | Confirm (0/3)
quick shop: Random relic | Rare card choice | Two cards | Random upgrade | Pick an upgrade | Remove a card | Incense | Heal | Vitality | Leave
## 2H9J-6B4D
title: Start run | Quick Play | Library | Run history | Settings | Quit
ancient: [Gift] Oil Purse | [Bargain] Overfull Satchel | [Bargain] Merchant's Lamp
rest:  Rest |  Upgrade a card | Leave
pick upgrade:  Cut  [1] |  Cut  [1] |  Cut  [1] |  Cut  [1] |  Cut  [1] |  Shroud  [1] |  Shroud  [1] |  Shroud  [1] |  Shroud  [1] |  Shroud  [1] |  Fade  [1] |  Sting  [0] | Back
shop: Creeping Rot  [1] | Slink  [1] | Lost Lullaby  [1] | Shuffle Step+  [0] | Flurry  [1] |  Wayfarer's Whistle |  Whetstone Chip |  Fervor Incense |  Venom Incense | Last Stand  [2] | Hired Knife  [2] |  Remove a card | Register | Leave
event KnuckleboneHag: Wager gold | Give blood | Walk on
event WickShrine: Light a wick | Snuff a wick | Walk on
event MirrorPool: Step through | Drink | Walk on
event PaleTithe: Take the relic | Take the coin | Walk on
event LampInTheReeds: Follow the light | Walk on
event FogPeddler: Carry his jars | Breathe a jar | Walk on
event HungryReeds: Let it taste you | Let it feed | Walk on
event SleepersBed: Sleep deep | Close your eyes a moment | Walk on
event FacelessSmith: Take the brand | Pay in blood instead | Walk on
event TinkersCart: Buy a find | Swap a card | Walk on
event LostAndFound: Rummage | Dig deep | Walk on
event StrangersLedger: Take your pick | Take the lot | Walk on
event Auction: Bid gold | Bid blood | Walk on
act complete: Onward
game over: Main menu | Quit
title with a saved run: Continue run | Start new run | Quick Play | Library | Run history | Settings | Quit
quick pool: [ ] Ambush  [1] | [ ] Bramble Veil  [1] | [ ] Plague Cloud  [1] | [ ] Siphon  [1] | [ ] Wild Dash  [1] | [ ] Creeping Rot  [1] | [ ] Skitter  [0] | [ ] Fleeting Cut  [0] | [ ] Slipstream  [1] | [ ] Gale  [1] | [ ] Venom Kiss  [1] | [ ] Flurry  [1] | [ ] Slink  [1] | [ ] Lost Lullaby  [1] | [ ] Curdle  [2] | [ ] Sliver Storm  [1] | [ ] Shuffle Step  [0] | [ ] Septic Cut  [1] | [ ] Dread Gaze  [1] | [ ] Fangs  [1] | Confirm (0/3)
quick shop: Random relic | Rare card choice | Two cards | Random upgrade | Pick an upgrade | Remove a card | Incense | Heal | Vitality | Leave"##;

#[test]
fn every_screens_entries_have_the_titles_they_always_had() {
    let mut got = Vec::new();
    for seed in ["K7QM-X2PA", "4NP5-QR6S", "2H9J-6B4D"] {
        got.push(format!("## {seed}"));
        got.extend(scenario(seed));
    }
    assert_eq!(got.join("\n"), GOLDEN);
}

#[test]
fn a_new_session_is_on_the_title_with_the_seed_ready() {
    let s = menu(seed());
    assert_eq!(s.mode, Mode::Menu);
    assert_eq!(s.screen(), Screen::Title);
    assert_eq!(s.menu.seed, seed());
    assert!(!s.quit && s.combat.is_none() && s.picking.is_none());
}

#[test]
fn starting_a_run_leaves_the_menu_and_clears_the_last_runs_state() {
    let mut s = menu(seed());
    s.notice = Some("old".into());
    s.quick_selected = vec![1, 2];
    s.run_ms = 5000;
    s.start_run();
    assert_eq!(s.mode, Mode::Run);
    assert_eq!(s.screen(), Screen::Ancient);
    assert_eq!(s.run.seed, seed());
    assert!(s.notice.is_none() && s.quick_selected.is_empty());
    assert_eq!((s.run_ms, s.recorded), (0, false));
    assert!(s.resume.is_none() && s.checkpoint.is_none());
}

#[test]
fn a_saved_run_is_picked_up_where_it_was_left() {
    let mut a = menu(seed());
    a.start_run();
    a.run.hp -= 7;
    a.run_ms = 90_000;
    let saved = a.snapshot();
    let mut b = menu(seed());
    b.resume = Some(saved);
    b.continue_run();
    assert_eq!(b.mode, Mode::Run);
    assert_eq!(b.run.hp, a.run.hp);
    assert_eq!(b.run_ms, 90_000);
    assert!(b.resume.is_none());
    // Nothing to continue: nothing happens.
    b.mode = Mode::Menu;
    b.continue_run();
    assert_eq!(b.mode, Mode::Menu);
}

#[test]
fn going_back_to_the_menu_keeps_the_seed_and_drops_the_rest() {
    let mut s = menu(seed());
    s.start_run();
    s.picking = Some(Pick::RestUpgrade);
    s.pick_preview = Some(2);
    s.menu.seed = "4NP5-QR6S".parse().unwrap();
    s.back_to_menu();
    assert_eq!(s.screen(), Screen::Title);
    assert_eq!(s.menu.seed, seed());
    assert!(s.picking.is_none() && s.pick_preview.is_none() && s.combat.is_none());
}

#[test]
fn play_time_counts_only_while_a_run_is_going() {
    let mut s = menu(seed());
    s.add_play_time(1000);
    assert_eq!(s.run_ms, 0, "not on the title");
    s.start_run();
    s.add_play_time(1000);
    assert_eq!(s.run_ms, 1000);
    s.run.dead = true;
    s.add_play_time(1000);
    assert_eq!(s.run_ms, 1000, "the clock stops when the run is over");
}

#[test]
fn a_card_pick_names_what_it_is_for() {
    use gloam_core::event_room::PickKind;
    let mut s = menu(seed());
    s.start_run();
    assert_eq!(s.pick_kind(), None);
    s.picking = Some(Pick::RestUpgrade);
    assert_eq!(s.pick_kind(), Some(PickKind::Upgrade));
    s.picking = Some(Pick::ShopRemoval);
    assert_eq!(s.pick_kind(), Some(PickKind::Remove));
    s.picking = Some(Pick::Innate);
    assert_eq!(s.pick_kind(), None);
}

#[test]
fn a_fully_upgraded_deck_cannot_use_the_upgrade_option() {
    let mut s = menu(seed());
    s.start_run();
    s.run.offers.clear();
    s.run.room = Some(gloam_core::run::Room::Rest);
    assert_eq!(s.screen(), Screen::Rest);
    s.run.deck.iter_mut().for_each(|c| c.upgraded = true);
    let entries = s.entries();
    assert!(!entries[1].enabled);
    assert!(entries[1].detail.contains("already upgraded"));
}

#[test]
fn the_available_nodes_are_the_runs() {
    let mut s = menu(seed());
    s.start_run();
    assert_eq!(s.available_nodes(), s.run.available_nodes());
}
