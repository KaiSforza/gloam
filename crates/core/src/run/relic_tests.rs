//! Relics that change what you are offered and what is upgraded.

use super::*;
use crate::card::{CardId, CardRarity};
use crate::rewards::{CardOdds, roll_cards_boosted};

fn run() -> Run {
    let mut r = Run::new("K7QM-X2PA".parse().unwrap());
    r.offers.clear();
    r
}

fn upgraded_of(r: &Run, kind: CardKind) -> usize {
    r.deck
        .iter()
        .filter(|c| c.upgraded && c.def().kind == kind)
        .count()
}

#[test]
fn masons_chisel_upgrades_two_skills_and_nothing_else() {
    let mut r = run();
    r.gain_relic(RelicId::MasonsChisel);
    assert_eq!(upgraded_of(&r, CardKind::Skill), 2);
    assert_eq!(upgraded_of(&r, CardKind::Attack), 0);
}

#[test]
fn smiths_anvil_upgrades_two_attacks_and_nothing_else() {
    let mut r = run();
    r.gain_relic(RelicId::SmithsAnvil);
    assert_eq!(upgraded_of(&r, CardKind::Attack), 2);
    assert_eq!(upgraded_of(&r, CardKind::Skill), 0);
}

#[test]
fn the_coins_upgrade_what_there_is_when_there_are_fewer_than_two() {
    let mut r = run();
    r.deck = vec![CardRef::new(CardId::Cut), CardRef::new(CardId::Shroud)];
    r.gain_relic(RelicId::SmithsAnvil);
    assert_eq!(upgraded_of(&r, CardKind::Attack), 1);
    r.gain_relic(RelicId::MasonsChisel);
    assert_eq!(upgraded_of(&r, CardKind::Skill), 1);
}

#[test]
fn the_same_run_upgrades_the_same_cards() {
    let (mut a, mut b) = (run(), run());
    a.gain_relic(RelicId::SmithsAnvil);
    b.gain_relic(RelicId::SmithsAnvil);
    assert_eq!(a.deck, b.deck);
}

#[test]
fn hearth_tongs_upgrade_a_random_card_when_you_rest() {
    let mut r = run();
    r.gain_relic(RelicId::HearthTongs);
    assert_eq!(r.deck.iter().filter(|c| c.upgraded).count(), 0);
    r.room = Some(Room::Rest);
    r.hp = 10;
    r.rest_heal().unwrap();
    assert_eq!(r.deck.iter().filter(|c| c.upgraded).count(), 1);
}

#[test]
fn upgrading_instead_of_resting_does_not_trigger_the_tongs() {
    let mut r = run();
    r.gain_relic(RelicId::HearthTongs);
    r.room = Some(Room::Rest);
    r.rest_upgrade(0).unwrap();
    assert_eq!(r.deck.iter().filter(|c| c.upgraded).count(), 1);
}

#[test]
fn a_rest_upgrade_is_noted_with_no_relic() {
    let mut r = run();
    r.room = Some(Room::Rest);
    let before = r.deck[3];
    r.rest_upgrade(3).unwrap();
    assert_eq!(
        r.take_upgraded(),
        vec![Upgraded {
            card: before,
            deck_index: 3,
            by: None
        }]
    );
    assert!(r.take_upgraded().is_empty(), "taking drains the notes");
}

#[test]
fn a_refused_rest_upgrade_notes_nothing() {
    let mut r = run();
    r.room = Some(Room::Rest);
    r.deck[0].upgraded = true;
    assert!(r.rest_upgrade(0).is_err());
    assert!(r.take_upgraded().is_empty());
}

#[test]
fn the_anvil_notes_its_two_attacks_with_its_id() {
    let mut r = run();
    let before = r.deck.clone();
    r.gain_relic(RelicId::SmithsAnvil);
    let notes = r.take_upgraded();
    assert_eq!(notes.len(), 2);
    for n in &notes {
        assert_eq!(n.by, Some(RelicId::SmithsAnvil));
        assert_eq!(n.card, before[n.deck_index]);
        assert!(!n.card.upgraded && r.deck[n.deck_index].upgraded);
        assert_eq!(n.card.def().kind, CardKind::Attack);
    }
    let mut at: Vec<usize> = notes.iter().map(|n| n.deck_index).collect();
    at.sort();
    let mut now: Vec<usize> = (0..r.deck.len()).filter(|&i| r.deck[i].upgraded).collect();
    now.sort();
    assert_eq!(at, now);
    assert!(r.take_upgraded().is_empty());
}

#[test]
fn the_chisel_and_the_tongs_note_themselves() {
    let mut r = run();
    r.gain_relic(RelicId::MasonsChisel);
    let notes = r.take_upgraded();
    assert_eq!(notes.len(), 2);
    assert!(notes.iter().all(|n| n.by == Some(RelicId::MasonsChisel)));

    r.gain_relic(RelicId::HearthTongs);
    assert!(r.take_upgraded().is_empty(), "the tongs wait for a rest");
    r.room = Some(Room::Rest);
    r.hp = 10;
    r.rest_heal().unwrap();
    let notes = r.take_upgraded();
    assert_eq!(notes.len(), 1);
    assert_eq!(notes[0].by, Some(RelicId::HearthTongs));
    assert!(r.deck[notes[0].deck_index].upgraded);
}

#[test]
fn the_notes_are_not_saved() {
    let mut r = run();
    r.gain_relic(RelicId::SmithsAnvil);
    assert_eq!(r.upgraded.len(), 2);
    let json = serde_json::to_string(&r).unwrap();
    let back: Run = serde_json::from_str(&json).unwrap();
    assert!(back.upgraded.is_empty());
    assert_eq!(back.deck, r.deck);
}

#[test]
fn a_rest_without_the_tongs_upgrades_nothing() {
    let mut r = run();
    r.room = Some(Room::Rest);
    r.hp = 10;
    r.rest_heal().unwrap();
    assert!(r.deck.iter().all(|c| !c.upgraded));
}

#[test]
fn anvil_tooth_doubles_the_chance_of_an_upgraded_offer() {
    assert_eq!(CardOdds::for_relics(&[]).upgraded_percent, 25);
    assert_eq!(
        CardOdds::for_relics(&[RelicId::AnvilTooth]).upgraded_percent,
        50
    );
    let count = |relics: &[RelicId]| {
        let mut upgraded = 0;
        for n in 0..300u64 {
            let mut rng = Seed::from_bits(n).stream(Stream::Rewards);
            let rw = Rewards::roll(RoomKind::Normal, Character::Haunter, relics, &mut rng);
            upgraded += rw.cards.unwrap().iter().filter(|c| c.upgraded).count();
        }
        upgraded
    };
    let (plain, toothed) = (count(&[]), count(&[RelicId::AnvilTooth]));
    assert!(toothed > plain * 3 / 2, "{plain} vs {toothed}");
}

#[test]
fn prospectors_lens_makes_rare_cards_twice_as_likely() {
    assert_eq!(
        CardOdds::for_relics(&[RelicId::ProspectorsLens]).rare_boost,
        2
    );
    let rares = |boost: u32| {
        let mut rares = 0;
        for n in 0..1500u64 {
            let mut rng = Seed::from_bits(n).stream(Stream::Rewards);
            let cards =
                roll_cards_boosted(RoomKind::Normal, Character::Haunter, 3, boost, &mut rng);
            rares += cards
                .iter()
                .filter(|c| c.rarity() == CardRarity::Rare)
                .count();
        }
        rares
    };
    let (plain, boosted) = (rares(1), rares(2));
    assert!(boosted > plain * 3 / 2, "{plain} vs {boosted}");
}

#[test]
fn a_boss_still_offers_only_rares_with_the_lens() {
    let mut rng = Seed::from_bits(5).stream(Stream::Rewards);
    let cards = roll_cards_boosted(RoomKind::Boss, Character::Haunter, 3, 2, &mut rng);
    assert!(cards.iter().all(|c| c.rarity() == CardRarity::Rare));
}

// ---- the Crucible -----------------------------------------------------

#[test]
fn the_crucible_awakens_each_characters_starter_and_is_spent() {
    for (character, before, after) in [
        (Character::Haunter, RelicId::PaleWick, RelicId::WaxenWick),
        (
            Character::Keeper,
            RelicId::KeepersLantern,
            RelicId::BeaconLantern,
        ),
        (Character::Witch, RelicId::TinTerrarium, RelicId::DarkCave),
    ] {
        let mut r = Run::with_character(Seed::from_bits(1), character);
        r.offers.clear();
        assert_eq!(r.relics, vec![before]);
        r.gain_relic(RelicId::Crucible);
        assert_eq!(r.relics, vec![after], "{character:?}");
    }
}

#[test]
fn the_crucible_keeps_the_order_of_the_other_relics() {
    let mut r = run();
    r.gain_relic(RelicId::Heartwood);
    r.gain_relic(RelicId::Crucible);
    r.gain_relic(RelicId::TinCandle);
    assert_eq!(
        r.relics,
        vec![RelicId::WaxenWick, RelicId::Heartwood, RelicId::TinCandle]
    );
}

#[test]
fn an_awakened_starter_is_never_offered_and_the_crucible_is_sethes() {
    assert!(!RelicId::OFFERABLE.contains(&RelicId::WaxenWick));
    assert!(!RelicId::OFFERABLE.contains(&RelicId::BeaconLantern));
    assert!(!RelicId::OFFERABLE.contains(&RelicId::DarkCave));
    assert_eq!(
        crate::ancient::Ancient::of_relic(RelicId::Crucible),
        Some(crate::ancient::Ancient::Gravewarden)
    );
}

// ---- Thrifty Scribe and Wide Loom -------------------------------------

fn won_fight(r: &mut Run) {
    let mut c = r.start_combat(&[EnemyKind::MireLeech]).unwrap();
    c.phase = Phase::Won;
    r.finish_combat(&c, RoomKind::Normal);
}

fn card_choice(r: &mut Run) {
    r.rewards = Some(Rewards {
        gold: None,
        cards: Some(vec![CardRef::new(CardId::Cut)]),
        extra_cards: None,
        then_cards: None,
        relic: None,
        incense: None,
    });
}

#[test]
fn thrifty_scribe_trades_a_card_choice_for_gold() {
    let mut r = run();
    r.gain_relic(RelicId::ThriftyScribe);
    card_choice(&mut r);
    let (gold, deck) = (r.gold, r.deck.len());
    r.claim_gold_instead_of_card().unwrap();
    assert_eq!((r.gold, r.deck.len()), (gold + 25, deck));
    assert!(r.rewards.is_none());
}

#[test]
fn without_the_scribe_there_is_no_gold_instead_of_a_card() {
    let mut r = run();
    card_choice(&mut r);
    assert_eq!(r.gold_for_skipping_cards(), 0);
    assert_eq!(r.claim_gold_instead_of_card(), Err(RunError::BadChoice));
    assert!(r.rewards.as_ref().unwrap().cards.is_some());
}

#[test]
fn the_scribe_needs_a_card_choice_to_trade() {
    let mut r = run();
    r.gain_relic(RelicId::ThriftyScribe);
    assert_eq!(
        r.claim_gold_instead_of_card(),
        Err(RunError::NothingToClaim)
    );
}

#[test]
fn wide_loom_follows_every_other_fight_with_a_second_card_choice() {
    let mut r = run();
    r.gain_relic(RelicId::WideLoom);
    won_fight(&mut r);
    assert!(r.rewards.as_ref().unwrap().extra_cards.is_none());
    r.leave_rewards();
    won_fight(&mut r);
    let second = r.rewards.as_ref().unwrap().extra_cards.clone();
    assert_eq!(second.as_ref().map(Vec::len), Some(CARD_CHOICES));
    // Taking a card brings the second choice forward; skipping it ends the cards.
    r.claim_card(0).unwrap();
    assert_eq!(r.rewards.as_ref().unwrap().cards, second);
    assert!(r.rewards.as_ref().unwrap().extra_cards.is_none());
    r.skip_cards().unwrap();
    assert!(r.rewards.as_ref().unwrap().cards.is_none());
}

#[test]
fn without_the_loom_there_is_never_a_second_card_choice() {
    let mut r = run();
    for _ in 0..4 {
        won_fight(&mut r);
        assert!(r.rewards.as_ref().unwrap().extra_cards.is_none());
        r.leave_rewards();
    }
}

#[test]
fn the_scribe_also_moves_a_second_choice_forward() {
    let mut r = run();
    r.gain_relic(RelicId::ThriftyScribe);
    r.rewards = Some(Rewards {
        gold: None,
        cards: Some(vec![CardRef::new(CardId::Cut)]),
        extra_cards: Some(vec![CardRef::new(CardId::Sting)]),
        then_cards: None,
        relic: None,
        incense: None,
    });
    r.claim_gold_instead_of_card().unwrap();
    assert_eq!(
        r.rewards.as_ref().unwrap().cards,
        Some(vec![CardRef::new(CardId::Sting)])
    );
}

// ---- the pick-1-of-3 gray reward ----------------------------------------

#[test]
fn offer_gray_choice_deals_three_distinct_gray_cards_as_a_cards_only_reward() {
    let mut r = run();
    assert!(r.offer_gray_choice());
    let rw = r.rewards.clone().expect("a reward");
    assert_eq!(rw.gold, None);
    assert_eq!(rw.extra_cards, None);
    assert_eq!(rw.relic, None);
    assert_eq!(rw.incense, None);
    let cards = rw.cards.expect("three cards");
    assert_eq!(cards.len(), 3);
    assert!(cards.iter().all(|c| c.id.is_gray() && !c.upgraded));
    assert!(cards[0].id != cards[1].id && cards[0].id != cards[2].id && cards[1].id != cards[2].id);
    // Taking one adds it to the deck.
    let decks = r.deck.len();
    r.claim_card(2).unwrap();
    assert_eq!(r.deck.len(), decks + 1);
    assert_eq!(*r.deck.last().unwrap(), cards[2]);
    assert_eq!(r.rewards, None);
}

#[test]
fn offer_gray_choice_does_nothing_while_rewards_are_waiting() {
    let mut r = run();
    card_choice(&mut r);
    let before = r.rewards.clone();
    assert!(!r.offer_gray_choice());
    assert_eq!(r.rewards, before);
}

#[test]
fn offer_gray_choice_is_the_same_for_the_same_run() {
    let (mut a, mut b) = (run(), run());
    a.offer_gray_choice();
    b.offer_gray_choice();
    assert_eq!(a.rewards, b.rewards);
}

#[test]
fn a_history_line_or_a_deck_change_does_not_change_the_next_gray_offer_or_upgrade_roll() {
    let (mut plain, mut busy) = (run(), run());
    busy.log(HistoryEntry::new(HistoryKind::Rest, "Rest"));
    busy.log(HistoryEntry::new(HistoryKind::Rest, "Rest"));
    busy.deck.push(CardRef::new(CardId::Sting));
    busy.deck.push(CardRef::new(CardId::Sting));
    // The gray card offer is the same.
    plain.offer_gray_choice();
    busy.offer_gray_choice();
    assert_eq!(plain.rewards, busy.rewards);
    // So is the random upgrade's key (the cards it picks from differ, the roll does not).
    let (mut plain, mut busy) = (run(), run());
    busy.log(HistoryEntry::new(HistoryKind::Rest, "Rest"));
    busy.deck.push(CardRef::new(CardId::Sting));
    assert_eq!(plain.next_roll_key(), busy.next_roll_key());
    assert_eq!(plain.next_roll_key(), busy.next_roll_key());
}

#[test]
fn each_roll_outside_a_fight_counts_so_two_offers_differ_in_key() {
    let mut r = run();
    let (a, b) = (r.next_roll_key(), r.next_roll_key());
    assert_ne!(a, b);
    assert_eq!(r.rolls, 2);
    r.fights = 3;
    assert_ne!(r.next_roll_key(), a);
}

// ---- the Ancient relics for gray cards -----------------------------------

fn gray_ids(cards: &[CardRef]) -> bool {
    cards.iter().all(|c| c.id.is_gray())
}

fn distinct(cards: &[CardRef]) -> bool {
    cards
        .iter()
        .enumerate()
        .all(|(i, c)| cards[i + 1..].iter().all(|d| d.id != c.id))
}

fn won_fight_of(r: &mut Run, kind: RoomKind) {
    let mut c = r.start_combat(&[EnemyKind::MireLeech]).unwrap();
    c.phase = Phase::Won;
    r.finish_combat(&c, kind);
}

#[test]
fn pedlars_coin_offers_three_distinct_gray_cards_on_pickup() {
    let mut r = run();
    assert_eq!(r.rewards, None);
    r.gain_relic(RelicId::PedlarsCoin);
    let cards = r.rewards.as_ref().unwrap().cards.clone().unwrap();
    assert_eq!(cards.len(), 3);
    assert!(gray_ids(&cards) && distinct(&cards), "{cards:?}");
}

#[test]
fn pedlars_coin_adds_the_chosen_gray_card_to_the_deck() {
    let mut r = run();
    r.gain_relic(RelicId::PedlarsCoin);
    let cards = r.rewards.as_ref().unwrap().cards.clone().unwrap();
    let decks = r.deck.len();
    r.claim_card(1).unwrap();
    assert_eq!(r.deck.len(), decks + 1);
    assert_eq!(*r.deck.last().unwrap(), cards[1]);
    assert_eq!(r.rewards, None);
}

#[test]
fn grave_robbers_hook_offers_three_gray_cards_after_an_elite_but_not_a_normal_fight() {
    let mut r = run();
    r.gain_relic(RelicId::GraveRobbersHook);
    won_fight_of(&mut r, RoomKind::Normal);
    let rw = r.rewards.clone().unwrap();
    let all: Vec<CardRef> = [rw.cards, rw.extra_cards, rw.then_cards]
        .into_iter()
        .flatten()
        .flatten()
        .collect();
    assert!(
        all.iter().all(|c| !c.id.is_gray()),
        "a normal fight: {all:?}"
    );
    r.leave_rewards();

    won_fight_of(&mut r, RoomKind::Elite);
    let rw = r.rewards.clone().unwrap();
    assert!(
        !gray_ids(rw.cards.as_ref().unwrap()),
        "the usual choice first"
    );
    let gray = rw
        .extra_cards
        .clone()
        .expect("the gray choice waits behind it");
    assert_eq!(gray.len(), 3);
    assert!(gray_ids(&gray) && distinct(&gray), "{gray:?}");
    // Skipping the usual choice brings the gray one forward.
    r.skip_cards().unwrap();
    assert_eq!(r.rewards.as_ref().unwrap().cards, Some(gray.clone()));
    let decks = r.deck.len();
    r.claim_card(0).unwrap();
    assert_eq!(r.deck.len(), decks + 1);
    assert_eq!(*r.deck.last().unwrap(), gray[0]);
}

#[test]
fn grave_robbers_hook_gives_nothing_extra_after_a_boss() {
    let mut r = run();
    r.gain_relic(RelicId::GraveRobbersHook);
    won_fight_of(&mut r, RoomKind::Boss);
    let rw = r.rewards.clone().expect("rewards");
    assert!(rw.extra_cards.is_none() && rw.then_cards.is_none());
}

#[test]
fn grave_robbers_hook_waits_behind_wide_looms_second_choice_instead_of_replacing_it() {
    let mut r = run();
    r.gain_relic(RelicId::GraveRobbersHook);
    r.gain_relic(RelicId::WideLoom);
    won_fight_of(&mut r, RoomKind::Normal);
    r.leave_rewards();
    // The second fight: the Loom adds a choice, and the elite's gray one follows both.
    won_fight_of(&mut r, RoomKind::Elite);
    let rw = r.rewards.clone().unwrap();
    let (first, second, third) = (
        rw.cards.clone().unwrap(),
        rw.extra_cards.clone().expect("the Loom's choice"),
        rw.then_cards.clone().expect("the gray choice"),
    );
    assert!(!gray_ids(&first) && !gray_ids(&second));
    assert!(gray_ids(&third) && third.len() == 3);
    r.skip_cards().unwrap();
    assert_eq!(r.rewards.as_ref().unwrap().cards, Some(second));
    r.skip_cards().unwrap();
    assert_eq!(r.rewards.as_ref().unwrap().cards, Some(third));
}

#[test]
fn a_bone_chime_card_is_never_added_to_the_deck() {
    let mut r = run();
    r.gain_relic(RelicId::BoneChime);
    let before = r.deck.clone();
    let c = r.start_combat(&[EnemyKind::MireLeech]).unwrap();
    assert_eq!(
        c.hand.iter().filter(|x| x.id.is_gray()).count(),
        1,
        "it is in the fight"
    );
    let mut c = c;
    c.phase = Phase::Won;
    r.finish_combat(&c, RoomKind::Normal);
    assert_eq!(r.deck, before, "and gone from the run afterwards");
}

#[test]
fn heirloom_locket_marks_a_deck_card_innate_and_it_is_in_the_opening_hand_every_fight() {
    let mut r = run();
    // Without the locket the card is not always in the opening hand.
    let missed = (0..12).any(|_| {
        let c = r.start_combat(&[EnemyKind::MireLeech]).unwrap();
        !c.hand.iter().any(|x| x.uid == 3)
    });
    assert!(
        missed,
        "card 3 is not in the opening hand every time already"
    );

    let mut r = run();
    r.gain_relic(RelicId::HeirloomLocket);
    assert_eq!(r.innate_pending, 1);
    assert!(r.deck.iter().all(|c| !c.innate));
    // The fight waits for the pick.
    assert_eq!(
        r.start_combat(&[EnemyKind::MireLeech]).err(),
        Some(RunError::InnatePending)
    );
    assert_eq!(r.choose_innate(99), Err(RunError::BadChoice));
    assert_eq!(r.innate_pending, 1, "a bad pick keeps the locket's pick");
    r.choose_innate(3).unwrap();
    assert_eq!(r.innate_pending, 0);
    assert_eq!(r.deck.iter().filter(|c| c.innate).count(), 1);
    assert!(r.deck[3].innate);
    for fight in 0..12 {
        let c = r.start_combat(&[EnemyKind::MireLeech]).unwrap();
        assert!(c.hand.iter().any(|x| x.uid == 3), "fight {fight}");
    }
    assert_eq!(r.choose_innate(3), Err(RunError::NothingToClaim));
}

#[test]
fn heirloom_locket_shows_the_card_as_innate() {
    let mut r = run();
    r.gain_relic(RelicId::HeirloomLocket);
    assert!(!r.deck[3].def().innate);
    r.choose_innate(3).unwrap();
    assert!(r.deck[3].def().innate);
    assert!(r.deck[3].def().description().contains("Innate"));
}

#[test]
fn heirloom_locket_innate_survives_save_and_load() {
    let mut r = run();
    r.gain_relic(RelicId::HeirloomLocket);
    r.choose_innate(4).unwrap();
    let saved = serde_json::to_string(&r).unwrap();
    let mut loaded: Run = serde_json::from_str(&saved).unwrap();
    assert!(loaded.deck[4].innate);
    assert_eq!(loaded.deck.iter().filter(|c| c.innate).count(), 1);
    assert_eq!(loaded.innate_pending, 0);
    let c = loaded.start_combat(&[EnemyKind::MireLeech]).unwrap();
    assert!(c.hand.iter().any(|x| x.uid == 4));
    // A save written before the locket picks still waiting for one.
    let mut waiting = run();
    waiting.gain_relic(RelicId::HeirloomLocket);
    let back: Run = serde_json::from_str(&serde_json::to_string(&waiting).unwrap()).unwrap();
    assert_eq!(back.innate_pending, 1);
}

#[test]
fn a_save_from_before_the_locket_still_loads() {
    let r = run();
    let mut value = serde_json::to_value(&r).unwrap();
    let obj = value.as_object_mut().unwrap();
    obj.remove("innate_pending");
    for card in obj.get_mut("deck").unwrap().as_array_mut().unwrap() {
        card.as_object_mut().unwrap().remove("innate");
    }
    let loaded: Run = serde_json::from_value(value).unwrap();
    assert_eq!(loaded.innate_pending, 0);
    assert!(loaded.deck.iter().all(|c| !c.innate));
}

#[test]
fn an_upgraded_innate_card_stays_innate() {
    let mut r = run();
    r.gain_relic(RelicId::HeirloomLocket);
    r.choose_innate(0).unwrap();
    r.room = Some(Room::Rest);
    r.rest_upgrade(0).unwrap();
    assert!(r.deck[0].upgraded && r.deck[0].innate);
}

#[test]
fn heirloom_locket_refuses_junk_innate_cards_and_marked_cards_and_keeps_the_pick() {
    let mut r = run();
    r.deck = vec![
        CardRef::new(CardId::Doubt),
        CardRef::new(CardId::Ambush),
        CardRef::new(CardId::Cut),
        CardRef::new(CardId::Shroud),
    ];
    r.gain_relic(RelicId::HeirloomLocket);
    assert_eq!(r.innate_pending, 1);
    assert_eq!(r.choose_innate(0), Err(RunError::BadChoice), "a curse");
    assert_eq!(
        r.choose_innate(1),
        Err(RunError::BadChoice),
        "innate already"
    );
    assert_eq!(r.innate_pending, 1);
    r.choose_innate(2).unwrap();
    assert_eq!(r.innate_pending, 0);
    // A card already marked can't take a second Locket.
    r.innate_pending = 1;
    assert_eq!(
        r.choose_innate(2),
        Err(RunError::BadChoice),
        "marked already"
    );
    assert_eq!(r.innate_pending, 1);
    assert!(r.deck.iter().filter(|c| c.innate).count() == 1);
}

#[test]
fn heirloom_locket_with_nothing_to_mark_does_not_block_the_run() {
    let mut r = run();
    r.deck = vec![CardRef::new(CardId::Doubt), CardRef::new(CardId::Ambush)];
    r.gain_relic(RelicId::HeirloomLocket);
    assert!(r.relics.contains(&RelicId::HeirloomLocket));
    assert_eq!(r.innate_pending, 0);
    assert!(r.start_combat(&[EnemyKind::MireLeech]).is_ok());
}
