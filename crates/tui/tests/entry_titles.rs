//! The full title of every entry on the menu screens, as the front end draws them: the
//! lead glyph (a private-use Nerd Font character, written `\u{..}` below) and the words.
//! Recorded from the code before the glyphs left `middle`; they must not change.

use gloam_core::ancient::{Boon, Gain};
use gloam_core::card::CardRef;
use gloam_core::event_room::{EventId, EventRoom};
use gloam_core::incense::IncenseId;
use gloam_core::relic::RelicId;
use gloam_core::rewards::Rewards;
use gloam_core::run::Room;
use gloam_core::seed::{Seed, Stream};
use gloam_core::shop::Shop;
use gloam_middle::command::Command;
use gloam_middle::session::{Pick, Session};
use gloam_tui::icons::entry_icon;

fn line(label: &str, s: &Session) -> String {
    let titles: Vec<String> = s
        .entries()
        .into_iter()
        .map(|e| e.full_title(&entry_icon))
        .collect();
    format!("{label}: {}", titles.join(" | "))
}

/// Private-use characters written as escapes, so the expectation reads in any editor.
fn escaped(text: &str) -> String {
    text.chars()
        .map(|c| match c as u32 {
            0xE000..=0xF8FF | 0xF0000..=0xFFFFD => format!("\\u{{{:x}}}", c as u32),
            _ => c.to_string(),
        })
        .collect()
}

fn scenario() -> String {
    let seed: Seed = "K7QM-X2PA".parse().unwrap();
    let mut out = Vec::new();

    let mut s = Session::new(seed);
    s.start_run();
    out.push(line("ancient", &s));
    s.run.offers = vec![Boon::gift(Gain::Gold(40))];
    out.push(line("ancient gold", &s));
    s.run.offers.clear();

    // Rewards: gold, a card choice, a relic and an incense.
    let cards = vec![
        CardRef::from(s.run.deck[0].id),
        CardRef::from(s.run.deck[5].id),
    ];
    s.run.rewards = Some(Rewards {
        gold: Some(15),
        cards: Some(cards),
        extra_cards: None,
        then_cards: None,
        relic: Some(RelicId::ThriftyScribe),
        incense: Some(IncenseId::Venom),
    });
    s.rewards_open = true;
    out.push(line("rewards", &s));
    s.apply(Command::RewardCards);
    out.push(line("reward cards", &s));
    s.apply(Command::CloseCards);
    s.run.rewards = None;
    s.rewards_open = false;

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

    let mut q = Session::new(seed);
    q.menu.quick = true;
    q.start_run();
    q.run.offers.clear();
    out.push(line("quick pool", &q));
    q.apply(Command::PoolConfirm);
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
    escaped(&out.join("\n"))
}

#[test]
fn the_entries_of_every_menu_screen_read_the_same_with_their_glyphs() {
    let got = scenario();
    assert_eq!(got, EXPECTED);
}

const EXPECTED: &str = r#"ancient: [Gift] Pedlar's Coin | [Bargain] Haggler's Lamp | [Bargain] Beacon Lens
ancient gold: [Gift] 40 Gold
rewards: \u{ede8} 15 gold | \u{f24d} Add a card to your deck | \u{f188} Venom Incense | \u{f040} Relic: Thrifty Scribe | Continue to the map
reward cards: Cut  [1] | Shroud  [1] | Back
rest: \u{f004} Rest | \u{f062} Upgrade a card | Leave
pick upgrade: \u{f24d} Cut  [1] | \u{f24d} Cut  [1] | \u{f24d} Cut  [1] | \u{f24d} Cut  [1] | \u{f24d} Cut  [1] | \u{f24d} Shroud  [1] | \u{f24d} Shroud  [1] | \u{f24d} Shroud  [1] | \u{f24d} Shroud  [1] | \u{f24d} Shroud  [1] | \u{f24d} Fade  [1] | \u{f24d} Sting  [0] | Back
shop: Wild Dash+  [0] | Septic Cut  [1] | Ambush  [1] | Flurry  [1] | Skitter  [0] | \u{f005} Heartwood | \u{f005} Adder Fang | \u{f188} Venom Incense | \u{f08a} Life Incense | Borrowed Hand  [1] | Blood Price  [1] | \u{f1f8} Remove a card | Register | Leave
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
quick pool: [ ] Gale  [1] | [ ] Slipstream  [1] | [ ] Ambush  [1] | [ ] Sliver Storm  [1] | [ ] Creeping Rot  [1] | [ ] Needle Storm  [2] | [ ] Skitter  [0] | [ ] Septic Cut  [1] | [ ] Dusk Cloak  [1] | [ ] Slink  [1] | [ ] Flurry  [1] | [ ] Dread Gaze  [1] | [ ] Lost Lullaby  [1] | [ ] Grudge  [1] | [ ] Fleeting Cut  [0] | [ ] Venom Kiss  [1] | [ ] Deep Sleep  [2] | [ ] Shuffle Step  [0] | [ ] Siphon  [1] | [ ] Curdle  [2] | Confirm (0/3)
quick shop: Random relic | Rare card choice | Two cards | Random upgrade | Pick an upgrade | Remove a card | Incense | Heal | Vitality | Leave"#;
