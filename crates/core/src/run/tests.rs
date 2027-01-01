use super::*;
use crate::card::CardId;
use crate::combat::Action;

fn seed(n: u64) -> Seed {
    Seed::from_bits(n)
}

fn run() -> Run {
    Run::new("K7QM-X2PA".parse().unwrap())
}

/// A run past its ancient, ready to fight.
fn ready() -> Run {
    let mut r = run();
    r.offers.clear();
    r
}

fn offer_of(run: &mut Run, boon: Boon) {
    run.offers = vec![boon];
}

fn won_fight(r: &mut Run, kind: RoomKind) {
    let mut c = r.start_combat(&[EnemyKind::MireLeech]).unwrap();
    c.phase = Phase::Won;
    r.finish_combat(&c, kind);
}

#[test]
fn a_quick_run_is_won_with_three_bosses_like_a_normal_one() {
    let q = Run::with_mode(seed(1), Character::Haunter, RunMode::Quick);
    assert_eq!(q.bosses_to_win(), 3);
    assert_eq!(run().bosses_to_win(), 3);
    let mut q = q;
    q.offers.clear();
    q.room = Some(Room::Boss);
    won_fight(&mut q, RoomKind::Boss);
    assert!(!q.won);
}

// ---- characters ------------------------------------------------------------

#[test]
fn a_keeper_run_starts_with_his_deck_relic_and_energy() {
    let mut r = Run::with_character(seed(1), Character::Keeper);
    r.offers.clear();
    let ids: Vec<CardId> = r.deck.iter().map(|c| c.id).collect();
    assert_eq!(ids, Character::Keeper.starter_deck());
    assert_eq!(r.relics, vec![RelicId::KeepersLantern]);
    let c = r.start_combat(&[EnemyKind::MireLeech]).unwrap();
    assert_eq!((c.base_energy, c.player.energy), (2, 2));
}

#[test]
fn the_haunter_run_is_unchanged() {
    let r = Run::new(seed(1));
    assert_eq!(r.character, Character::Haunter);
    assert_eq!(r.relics, vec![RelicId::PaleWick]);
}

#[test]
fn a_keeper_is_never_offered_the_haunters_cards() {
    for n in 0..40 {
        let r = Run::with_character(seed(n), Character::Keeper);
        for boon in &r.offers {
            if let Gain::GainCard(c) = boon.gain {
                assert_ne!(c.character(), Some(Character::Haunter));
            }
        }
    }
    let rewards = Rewards::roll(
        RoomKind::Normal,
        Character::Keeper,
        &[],
        &mut Seed::from_bits(3).stream(Stream::Rewards),
    );
    let cards = rewards.cards.unwrap();
    assert!(
        cards
            .iter()
            .all(|c| c.id.character() == Some(Character::Keeper))
    );
    let shop = Shop::roll(
        Character::Keeper,
        &[],
        0,
        2,
        0,
        &mut Seed::from_bits(3).stream(Stream::Rewards),
    );
    assert_eq!(shop.cards.len(), 5);
    assert!(
        shop.cards
            .iter()
            .all(|c| c.item.id.character() == Some(Character::Keeper))
    );
}

#[test]
fn new_run_starts_with_pale_wick_and_starter_deck() {
    let r = run();
    assert_eq!(r.relics, vec![RelicId::PaleWick]);
    assert_eq!(r.deck.len(), 12);
    assert_eq!((r.hp, r.max_hp), (STARTING_HP, STARTING_HP));
    assert_eq!(r.gold, STARTING_GOLD);
    assert_eq!(r.act, 1);
    assert!(r.rewards.is_none());
}

#[test]
fn ancients_follow_the_acts_in_a_fixed_order() {
    let mut r = run();
    let mut seen = vec![r.ancient];
    for _ in 0..2 {
        r.offers.clear();
        r.act_complete = true;
        r.next_act().unwrap();
        seen.push(r.ancient);
    }
    assert_eq!(seen, Ancient::ALL.to_vec());
    let first = Ancient::ALL[0];
    r.offers.clear();
    r.act_complete = true;
    r.next_act().unwrap();
    assert_eq!(r.ancient, first);
}

#[test]
fn choosing_clears_offers_and_cannot_repeat() {
    let mut r = run();
    r.choose_boon(0).unwrap();
    assert!(r.offers.is_empty());
    assert_eq!(r.choose_boon(0), Err(RunError::NoBoonPending));
}

#[test]
fn bad_choice_is_rejected_and_keeps_offers() {
    let mut r = run();
    let n = r.offers.len();
    assert_eq!(n, 3);
    assert_eq!(r.choose_boon(9), Err(RunError::BadChoice));
    assert_eq!(r.offers.len(), n);
}

#[test]
fn cannot_fight_or_advance_until_a_boon_is_chosen() {
    let mut r = run();
    assert!(matches!(
        r.start_combat(&[EnemyKind::MireLeech]),
        Err(RunError::BoonPending)
    ));
    assert_eq!(r.next_act(), Err(RunError::BoonPending));
    // A gift that doesn't open a card choice.
    offer_of(&mut r, Boon::gift(Gain::Gold(50)));
    r.choose_boon(0).unwrap();
    assert!(r.start_combat(&[EnemyKind::MireLeech]).is_ok());
}

#[test]
fn relic_boon_adds_relic() {
    let mut r = run();
    offer_of(&mut r, Boon::gift(Gain::Relic(RelicId::AdderFang)));
    r.choose_boon(0).unwrap();
    assert!(r.relics.contains(&RelicId::AdderFang));
}

#[test]
fn heartwood_raises_max_hp_on_pickup() {
    let mut r = run();
    offer_of(&mut r, Boon::gift(Gain::Relic(RelicId::Heartwood)));
    r.choose_boon(0).unwrap();
    assert_eq!((r.hp, r.max_hp), (STARTING_HP + 7, STARTING_HP + 7));
}

#[test]
fn a_relic_for_hp_costs_a_percentage_of_current_hp_only() {
    let mut r = run();
    offer_of(
        &mut r,
        Boon::bargain(Gain::Relic(RelicId::RustedSpur), Cost::HpPercent(15)),
    );
    r.choose_boon(0).unwrap();
    assert!(r.relics.contains(&RelicId::RustedSpur));
    assert_eq!(r.hp, STARTING_HP - 10);
    assert_eq!(r.max_hp, STARTING_HP, "max HP is untouched");
}

#[test]
fn the_hp_cost_scales_with_max_hp_and_never_kills() {
    let mut r = run();
    r.max_hp = 200;
    r.hp = 200;
    offer_of(&mut r, Boon::bargain(Gain::Gold(1), Cost::HpPercent(15)));
    r.choose_boon(0).unwrap();
    assert_eq!(r.hp, 170, "15% of 200");

    // Even a forced cost leaves one HP.
    r.hp = 5;
    offer_of(&mut r, Boon::bargain(Gain::Gold(1), Cost::HpPercent(15)));
    r.choose_boon(0).unwrap();
    assert_eq!(r.hp, 1);
}

#[test]
fn max_hp_costs_lower_both_max_and_current_hp() {
    let mut r = run();
    offer_of(
        &mut r,
        Boon::bargain(Gain::Gold(160), Cost::MaxHpPercent(10)),
    );
    r.choose_boon(0).unwrap();
    assert_eq!(r.gold, STARTING_GOLD + 160);
    assert_eq!((r.hp, r.max_hp), (STARTING_HP - 7, STARTING_HP - 7));
}

#[test]
fn a_gold_cost_is_paid() {
    let mut r = run();
    offer_of(
        &mut r,
        Boon::bargain(Gain::GainCard(CardId::Gale), Cost::Gold(75)),
    );
    r.choose_boon(0).unwrap();
    assert_eq!(r.gold, STARTING_GOLD - 75);
    assert!(r.deck.contains(&CardRef::new(CardId::Gale)));
}

#[test]
fn a_card_choice_opens_as_rewards() {
    let mut r = run();
    offer_of(&mut r, Boon::gift(Gain::CardChoice(None)));
    let deck = r.deck.len();
    r.choose_boon(0).unwrap();
    assert!(r.offers.is_empty());
    let rw = r.rewards.clone().expect("a card choice is on offer");
    assert_eq!((rw.gold, rw.relic), (None, None));
    let cards = rw.cards.expect("cards");
    assert_eq!(cards.len(), CARD_CHOICES);
    assert!(cards.iter().all(|c| CardId::REWARD_POOL.contains(&c.id)));
    // It is claimed like any card reward.
    r.claim_card(1).unwrap();
    assert_eq!(r.deck.len(), deck + 1);
    assert_eq!(*r.deck.last().unwrap(), cards[1]);
    assert!(r.rewards.is_none());
}

#[test]
fn a_rare_card_choice_offers_only_rares_and_still_costs_gold() {
    use crate::card::CardRarity;
    let mut r = run();
    offer_of(
        &mut r,
        Boon::bargain(Gain::CardChoice(Some(CardRarity::Rare)), Cost::Gold(75)),
    );
    r.choose_boon(0).unwrap();
    assert_eq!(r.gold, STARTING_GOLD - 75);
    let cards = r.rewards.unwrap().cards.unwrap();
    assert_eq!(cards.len(), 3);
    assert!(
        cards.iter().all(|c| c.id.rarity() == CardRarity::Rare),
        "{cards:?}"
    );
}

#[test]
fn the_card_choice_is_the_same_for_the_same_seed() {
    let pick = || {
        let mut r = run();
        offer_of(&mut r, Boon::gift(Gain::CardChoice(None)));
        r.choose_boon(0).unwrap();
        r.rewards.unwrap().cards.unwrap()
    };
    assert_eq!(pick(), pick());
}

#[test]
fn card_choice_rewards_can_be_left_and_come_back() {
    let mut r = run();
    offer_of(&mut r, Boon::gift(Gain::CardChoice(None)));
    r.choose_boon(0).unwrap();
    // Heading on forfeits it, like any reward.
    let node = r.available_nodes()[0];
    r.enter_node(node).unwrap();
    assert!(r.rewards.is_none());
}

#[test]
fn gold_and_max_hp_percent_gifts() {
    let mut r = run();
    offer_of(&mut r, Boon::gift(Gain::Gold(50)));
    r.choose_boon(0).unwrap();
    assert_eq!(r.gold, STARTING_GOLD + 50);

    offer_of(&mut r, Boon::gift(Gain::MaxHpPercent(10)));
    r.choose_boon(0).unwrap();
    assert_eq!((r.hp, r.max_hp), (STARTING_HP + 7, STARTING_HP + 7));
}

#[test]
fn finishing_an_act_heals_you_fully_before_the_ancient() {
    let mut r = run();
    r.offers.clear();
    r.act_complete = true;
    r.hp = 10;
    r.next_act().unwrap();
    assert_eq!(r.hp, r.max_hp);
    assert!(!r.offers.is_empty());
}

#[test]
fn the_chalice_of_rot_does_not_stop_the_act_heal() {
    let mut r = run();
    r.offers.clear();
    r.act_complete = true;
    r.relics.push(RelicId::ChaliceOfRot);
    r.hp = 10;
    r.next_act().unwrap();
    assert_eq!(r.hp, r.max_hp);
}

#[test]
fn the_ancient_heals_you_when_you_arrive() {
    let mut r = Run::new(seed(1));
    r.offers.clear();
    r.hp = 10;
    r.act_complete = true;
    r.next_act().unwrap();
    assert_eq!(r.hp, r.max_hp, "healed to full by default");
    assert_eq!(r.ancient_heal_percent(), 100);
}

#[test]
fn healing_up_to_a_percent_rounds_up_and_never_lowers_hp() {
    let mut r = Run::new(seed(1));
    r.max_hp = 70;
    r.hp = 10;
    r.heal_up_to_percent(60);
    assert_eq!(r.hp, 42);
    r.heal_up_to_percent(80);
    assert_eq!(r.hp, 56);
    r.heal_up_to_percent(60);
    assert_eq!(r.hp, 56, "a lower mark doesn't hurt");
    r.heal_up_to_percent(100);
    assert_eq!(r.hp, 70);
    r.hp = 3;
    r.heal_up_to_percent(1);
    assert_eq!(r.hp, 3);
}

#[test]
fn heal_and_deck_gifts() {
    let mut r = run();
    r.hp = 10;
    offer_of(&mut r, Boon::gift(Gain::HealFull));
    r.choose_boon(0).unwrap();
    assert_eq!(r.hp, r.max_hp);

    offer_of(
        &mut r,
        Boon::gift(Gain::RemoveCards {
            card: CardId::Cut,
            count: 2,
        }),
    );
    r.choose_boon(0).unwrap();
    assert_eq!(r.deck.iter().filter(|c| c.id == CardId::Cut).count(), 3);

    offer_of(&mut r, Boon::gift(Gain::GainCard(CardId::Gale)));
    r.choose_boon(0).unwrap();
    assert!(r.deck.contains(&CardRef::new(CardId::Gale)));
    assert_eq!(r.deck.len(), 11);
}

#[test]
fn every_boon_in_every_pool_can_be_taken_without_panicking() {
    use crate::ancient::Tier;
    for a in Ancient::ALL {
        for tier in [Tier::Gift, Tier::Bargain] {
            for mut boon in a.pool(tier) {
                if boon.gain == Gain::RandomRelic {
                    boon.gain = Gain::Relic(RelicId::MarrowBead);
                }
                let mut r = run();
                r.hp = r.max_hp - 5;
                offer_of(&mut r, boon);
                r.choose_boon(0).unwrap();
                assert!(r.hp >= 1 && r.max_hp >= 10 && r.gold >= 0, "{boon:?}");
            }
        }
    }
}

fn fight_with(relics: &[RelicId]) -> Combat {
    let mut r = ready();
    for &x in relics {
        r.gain_relic(x);
    }
    r.start_combat(&[EnemyKind::MireLeech]).unwrap()
}

#[test]
fn pale_wick_draws_extra_on_first_turn_only() {
    let mut c = fight_with(&[]);
    assert_eq!(c.hand.len(), 7);
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.hand.len(), 5);
}

#[test]
fn rusted_spur_gives_strength_at_combat_start() {
    let c = fight_with(&[RelicId::RustedSpur]);
    assert_eq!(c.player.statuses.get(crate::status::Status::Strength), 1);
}

#[test]
fn mourning_veil_gives_block_at_the_end_of_every_turn() {
    let mut c = fight_with(&[RelicId::MourningVeil]);
    assert_eq!(c.player.block, 0);
    assert_eq!(c.player.statuses.get(crate::status::Status::Murk), 2);
    c.enemies[0].intent = crate::enemy::mire_leech::BITE;
    let events = c.apply(Action::EndTurn).unwrap();
    assert!(events.contains(&crate::event::Event::BlockGained {
        who: crate::event::Combatant::Player,
        amount: 2
    }));
}

#[test]
fn adder_fang_adds_a_poison() {
    let mut c = fight_with(&[RelicId::AdderFang]);
    c.hand = vec![crate::card::Card {
        uid: 900,
        id: CardId::VenomKiss,
        upgraded: false,
    }];
    c.apply(Action::PlayCard {
        hand_index: 0,
        target: Some(0),
    })
    .unwrap();
    assert_eq!(c.enemies[0].statuses.get(crate::status::Status::Poison), 6);
}

#[test]
fn the_newer_relics_do_their_one_thing() {
    // Tin Candle: Block on the first turn only.
    let mut c = fight_with(&[RelicId::TinCandle]);
    assert_eq!(c.player.block, 8);
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.player.block, 0, "not on turn 2");

    // Opening Spark: one more Energy on turn 1 only.
    let c = fight_with(&[RelicId::OpeningSpark]);
    assert_eq!(c.player.energy, 4);
    let mut c = c;
    c.apply(Action::EndTurn).unwrap();
    assert_eq!(c.player.energy, 3);

    // Wayfarer's Whistle: a sixth card.
    let plain = fight_with(&[]).hand.len();
    let c = fight_with(&[RelicId::WayfarersWhistle]);
    assert_eq!(c.hand.len(), plain + 1);

    // Grave Salt: Block when an enemy dies.
    let mut c = fight_with(&[RelicId::GraveSalt]);
    c.enemies[0].hp = 1;
    c.hand = vec![crate::card::Card {
        uid: 900,
        id: CardId::Cut,
        upgraded: false,
    }];
    c.apply(Action::PlayCard {
        hand_index: 0,
        target: Some(0),
    })
    .unwrap();
    assert_eq!(c.player.block, 4);
}

#[test]
fn gilded_tooth_and_tithe_chest_pay_out_on_pickup() {
    let mut r = ready();
    let gold = r.gold;
    r.gain_relic(RelicId::GildedTooth);
    assert_eq!(r.gold, gold + 80);
    let (gold, max) = (r.gold, r.max_hp);
    r.gain_relic(RelicId::TitheChest);
    assert_eq!(r.gold, gold + 250);
    assert_eq!(r.max_hp, max - 10);
}

#[test]
fn marrow_bead_heals_after_a_win_not_past_max() {
    let mut r = ready();
    r.gain_relic(RelicId::MarrowBead);
    let mut c = r.start_combat(&[EnemyKind::MireLeech]).unwrap();
    c.player.hp = 50;
    c.phase = Phase::Won;
    r.finish_combat(&c, RoomKind::Normal);
    assert_eq!(r.hp, 54);
    c.player.hp = 69;
    r.finish_combat(&c, RoomKind::Normal);
    assert_eq!(r.hp, 70);
}

#[test]
fn losing_ends_the_run_with_no_rewards() {
    let mut r = ready();
    let mut c = r.start_combat(&[EnemyKind::MireLeech]).unwrap();
    c.phase = Phase::Lost;
    r.finish_combat(&c, RoomKind::Normal);
    assert!(r.dead);
    assert!(r.rewards.is_none());
    assert!(matches!(
        r.start_combat(&[EnemyKind::MireLeech]),
        Err(RunError::RunOver)
    ));
}

#[test]
fn each_fight_uses_a_new_rng_sequence() {
    let mut r = ready();
    let a = r.start_combat(&[EnemyKind::MireLeech]).unwrap();
    let b = r.start_combat(&[EnemyKind::MireLeech]).unwrap();
    assert_ne!(a.hand, b.hand);
    assert_eq!(r.fights, 2);
}

#[test]
fn same_seed_same_run() {
    let mut a = run();
    let mut b = run();
    a.choose_boon(0).unwrap();
    b.choose_boon(0).unwrap();
    assert_eq!(a.relics, b.relics);
    assert_eq!(a.deck, b.deck);
    assert_eq!((a.hp, a.max_hp, a.gold), (b.hp, b.max_hp, b.gold));
    // A boon may leave a choice waiting (a gray card, a card for the Locket): leave it.
    for r in [&mut a, &mut b] {
        r.rewards = None;
        r.innate_pending = 0;
    }
    let ca = a.start_combat(&[EnemyKind::RotHound]).unwrap();
    let cb = b.start_combat(&[EnemyKind::RotHound]).unwrap();
    assert_eq!(ca.hand, cb.hand);
}

// ---- rewards --------------------------------------------------------

#[test]
fn winning_a_normal_fight_offers_gold_and_cards_only() {
    let mut r = ready();
    won_fight(&mut r, RoomKind::Normal);
    let rw = r.rewards.as_ref().unwrap();
    assert!(rw.gold.is_some());
    assert_eq!(rw.cards.as_ref().unwrap().len(), 3);
    assert_eq!(rw.relic, None);
}

#[test]
fn winning_an_elite_also_offers_a_relic() {
    let mut r = ready();
    won_fight(&mut r, RoomKind::Elite);
    let rw = r.rewards.as_ref().unwrap();
    assert!(rw.relic.is_some());
    assert!(!r.relics.contains(&rw.relic.unwrap()));
}

#[test]
fn rewards_are_deterministic_per_seed_and_fight() {
    let mut a = ready();
    let mut b = ready();
    won_fight(&mut a, RoomKind::Elite);
    won_fight(&mut b, RoomKind::Elite);
    assert_eq!(a.rewards, b.rewards);
}

#[test]
fn different_fights_roll_different_rewards() {
    let mut r = ready();
    let mut seen = std::collections::HashSet::new();
    for _ in 0..12 {
        won_fight(&mut r, RoomKind::Normal);
        let rw = r.rewards.take().unwrap();
        seen.insert((rw.gold, rw.cards));
    }
    assert!(seen.len() > 1);
}

#[test]
fn claiming_gold_and_a_card() {
    let mut r = ready();
    won_fight(&mut r, RoomKind::Normal);
    let gold = r.rewards.as_ref().unwrap().gold.unwrap();
    let card = r.rewards.as_ref().unwrap().cards.as_ref().unwrap()[1];

    r.claim_gold().unwrap();
    assert_eq!(r.gold, STARTING_GOLD + gold);
    assert_eq!(r.claim_gold(), Err(RunError::NothingToClaim));

    r.claim_card(1).unwrap();
    assert_eq!(r.deck.len(), 13);
    assert_eq!(*r.deck.last().unwrap(), card);
    // Everything claimed: the reward screen is done.
    assert!(r.rewards.is_none());
}

#[test]
fn only_one_card_can_be_taken() {
    let mut r = ready();
    won_fight(&mut r, RoomKind::Normal);
    r.claim_card(0).unwrap();
    assert_eq!(r.claim_card(1), Err(RunError::NothingToClaim));
    assert_eq!(r.deck.len(), 13);
}

#[test]
fn bad_card_index_keeps_choices() {
    let mut r = ready();
    won_fight(&mut r, RoomKind::Normal);
    assert_eq!(r.claim_card(3), Err(RunError::BadChoice));
    assert!(r.rewards.as_ref().unwrap().cards.is_some());
}

#[test]
fn skipping_cards_leaves_the_deck_alone() {
    let mut r = ready();
    won_fight(&mut r, RoomKind::Normal);
    r.skip_cards().unwrap();
    assert_eq!(r.deck.len(), 12);
    assert!(r.rewards.as_ref().unwrap().gold.is_some());
    assert_eq!(r.skip_cards(), Err(RunError::NothingToClaim));
}

#[test]
fn claiming_the_elite_relic() {
    let mut r = ready();
    won_fight(&mut r, RoomKind::Elite);
    let relic = r.rewards.as_ref().unwrap().relic.unwrap();
    r.claim_relic().unwrap();
    assert!(r.relics.contains(&relic));
    assert_eq!(r.claim_relic(), Err(RunError::NothingToClaim));
}

#[test]
fn normal_fights_have_no_relic_to_claim() {
    let mut r = ready();
    won_fight(&mut r, RoomKind::Normal);
    assert_eq!(r.claim_relic(), Err(RunError::NothingToClaim));
}

#[test]
fn claim_without_rewards_fails() {
    let mut r = ready();
    assert_eq!(r.claim_gold(), Err(RunError::NothingToClaim));
    assert_eq!(r.claim_card(0), Err(RunError::NothingToClaim));
    assert_eq!(r.skip_cards(), Err(RunError::NothingToClaim));
    assert_eq!(r.claim_relic(), Err(RunError::NothingToClaim));
}

#[test]
fn cannot_fight_with_unclaimed_rewards_until_you_leave() {
    let mut r = ready();
    won_fight(&mut r, RoomKind::Normal);
    assert!(matches!(
        r.start_combat(&[EnemyKind::MireLeech]),
        Err(RunError::RewardsPending)
    ));
    r.leave_rewards();
    assert!(r.start_combat(&[EnemyKind::MireLeech]).is_ok());
}

#[test]
fn leaving_forfeits_the_rest() {
    let mut r = ready();
    won_fight(&mut r, RoomKind::Normal);
    r.leave_rewards();
    assert_eq!(r.gold, STARTING_GOLD);
    assert_eq!(r.deck.len(), 12);
}

// ---- map, rooms, rest, shop ----------------------------------------

/// A ready run standing just below a node of `kind`, and that node.
fn run_before(kind: NodeKind) -> (Run, NodeId) {
    for n in 0..500u64 {
        let mut r = Run::new(seed(n));
        r.offers.clear();
        let Some(t) = r.map.nodes.iter().position(|x| x.kind == kind) else {
            continue;
        };
        let Some(p) = r.map.nodes.iter().position(|x| x.next.contains(&t)) else {
            continue;
        };
        r.position = Some(p);
        return (r, t);
    }
    panic!("no map with a {kind:?} node");
}

#[test]
fn a_treasure_chest_holds_a_common_or_uncommon_relic_to_claim() {
    use crate::relic::Rarity;
    let (mut r, chest) = run_before(NodeKind::Treasure);
    let owned = r.relics.len();
    assert_eq!(r.enter_node(chest), Ok(NodeKind::Treasure));
    assert_eq!(r.room, None, "a chest has no room to stand in");
    let relic = r.rewards.as_ref().and_then(|w| w.relic).expect("a relic");
    assert!(
        matches!(relic.rarity(), Rarity::Common | Rarity::Uncommon),
        "{relic:?}"
    );
    assert!(!r.relics.contains(&relic));
    assert!(!r.available_nodes().is_empty(), "the way on is open");
    r.claim_relic().unwrap();
    assert_eq!(r.relics.len(), owned + 1);
    assert!(r.relics.contains(&relic));
    assert_eq!(r.rewards, None);
}

#[test]
fn the_same_chest_always_holds_the_same_relic() {
    let find = || {
        let (mut r, chest) = run_before(NodeKind::Treasure);
        r.enter_node(chest).unwrap();
        r.rewards.unwrap().relic
    };
    assert_eq!(find(), find());
}

#[test]
fn map_nodes_unavailable_until_the_boon_is_chosen() {
    let mut r = run();
    assert!(r.available_nodes().is_empty());
    assert_eq!(r.enter_node(0), Err(RunError::BoonPending));
    r.choose_boon(0).unwrap();
    assert_eq!(r.available_nodes(), r.map.start_nodes());
}

#[test]
fn entering_a_node_opens_its_room() {
    let mut r = ready();
    let start = r.map.start_nodes()[0];
    assert_eq!(r.enter_node(start), Ok(NodeKind::Fight));
    assert_eq!(r.position, Some(start));
    assert_eq!(r.room, Some(Room::Fight));
    assert!(r.available_nodes().is_empty());
    let other = r.map.start_nodes()[1];
    assert_eq!(r.enter_node(other), Err(RunError::RoomPending));
}

#[test]
fn cannot_skip_ahead_on_the_map() {
    let mut r = ready();
    let far = r.map.floor_nodes(3)[0];
    assert_eq!(r.enter_node(far), Err(RunError::NotAvailable));
    assert_eq!(r.position, None);
}

fn win_at(r: &mut Run, node: NodeId, kind: RoomKind) {
    r.enter_node(node).unwrap();
    let mut c = r.start_combat(&[EnemyKind::MireLeech]).unwrap();
    c.phase = Phase::Won;
    r.finish_combat(&c, kind);
}

#[test]
fn winning_ends_the_fight_room_and_opens_the_map_but_keeps_rewards() {
    let mut r = ready();
    let start = r.map.start_nodes()[0];
    win_at(&mut r, start, RoomKind::Normal);
    assert_eq!(r.room, None);
    assert!(r.rewards.is_some());
    assert_eq!(r.available_nodes(), r.map.node(start).next);
}

#[test]
fn rewards_can_still_be_claimed_after_skipping_ahead_on_the_map_screen() {
    // "Skipping" is only a UI view change: nothing is forfeited until the
    // next room is entered, so claiming still works afterwards.
    let mut r = ready();
    let start = r.map.start_nodes()[0];
    win_at(&mut r, start, RoomKind::Normal);
    let _ = r.available_nodes();
    r.claim_gold().unwrap();
    r.claim_card(0).unwrap();
    assert!(r.rewards.is_none());
    assert_eq!(r.deck.len(), 13);
}

#[test]
fn entering_the_next_room_forfeits_unclaimed_rewards() {
    let mut r = ready();
    let start = r.map.start_nodes()[0];
    win_at(&mut r, start, RoomKind::Normal);
    let next = r.map.node(start).next[0];
    r.enter_node(next).unwrap();
    assert!(r.rewards.is_none());
    assert_eq!(r.gold, STARTING_GOLD);
    assert_eq!(r.claim_gold(), Err(RunError::NothingToClaim));
}

#[test]
fn a_bad_move_does_not_forfeit_rewards() {
    let mut r = ready();
    let start = r.map.start_nodes()[0];
    win_at(&mut r, start, RoomKind::Normal);
    let far = r.map.floor_nodes(5)[0];
    assert_eq!(r.enter_node(far), Err(RunError::NotAvailable));
    assert!(r.rewards.is_some());
}

#[test]
fn leaving_rewards_forfeits_them_and_keeps_the_map_open() {
    let mut r = ready();
    let start = r.map.start_nodes()[0];
    win_at(&mut r, start, RoomKind::Normal);
    r.leave_rewards();
    assert_eq!(r.room, None);
    assert!(r.rewards.is_none());
    assert!(!r.available_nodes().is_empty());
}

#[test]
fn a_dead_run_has_nowhere_to_go() {
    let mut r = ready();
    r.dead = true;
    assert!(r.available_nodes().is_empty());
    assert_eq!(r.enter_node(0), Err(RunError::RunOver));
}

#[test]
fn resting_heals_a_share_of_max_hp() {
    let (mut r, rest) = run_before(NodeKind::Rest);
    assert_eq!(r.enter_node(rest), Ok(NodeKind::Rest));
    r.hp = 30;
    assert_eq!(r.rest_heal(), Ok(24)); // 35% of 70
    assert_eq!(r.hp, 54);
    assert_eq!(r.room, None);
}

#[test]
fn resting_never_overheals() {
    let (mut r, rest) = run_before(NodeKind::Rest);
    r.enter_node(rest).unwrap();
    r.hp = 65;
    assert_eq!(r.rest_heal(), Ok(5));
    assert_eq!(r.hp, r.max_hp);
}

#[test]
fn resting_can_upgrade_a_card_instead() {
    let (mut r, rest) = run_before(NodeKind::Rest);
    r.enter_node(rest).unwrap();
    r.hp = 30;
    let card = r.deck[3];
    assert!(!card.upgraded);
    assert_eq!(r.rest_upgrade(99), Err(RunError::BadChoice));
    assert!(r.room.is_some(), "a bad choice keeps the room");
    assert_eq!(r.rest_upgrade(3), Ok(CardRef::upgraded(card.id)));
    assert!(r.deck[3].upgraded);
    assert_eq!(r.deck.len(), 12, "nothing added or removed");
    assert_eq!(r.hp, 30, "upgrading is instead of resting");
    assert_eq!(r.room, None);
    assert_eq!(r.deck.iter().filter(|c| c.upgraded).count(), 1);
}

#[test]
fn a_card_can_only_be_upgraded_once() {
    let (mut r, rest) = run_before(NodeKind::Rest);
    r.enter_node(rest).unwrap();
    r.deck[0].upgraded = true;
    assert_eq!(r.rest_upgrade(0), Err(RunError::AlreadyUpgraded));
    assert!(r.room.is_some(), "the room is kept");
    assert!(r.has_upgradable_card());
    r.deck.iter_mut().for_each(|c| c.upgraded = true);
    assert!(!r.has_upgradable_card());
}

#[test]
fn upgraded_cards_fight_as_upgraded() {
    let mut r = ready();
    let sting = r.deck.iter().position(|c| c.id == CardId::Sting).unwrap();
    r.deck[sting].upgraded = true;
    let mut c = r.start_combat(&[EnemyKind::MireLeech]).unwrap();
    let upgraded_in_play: Vec<_> = c
        .hand
        .iter()
        .chain(&c.draw)
        .filter(|x| x.upgraded)
        .collect();
    assert_eq!(upgraded_in_play.len(), 1);
    assert_eq!(upgraded_in_play[0].id, CardId::Sting);

    // Play it: 4 damage and 2 Weak.
    c.hand = vec![*upgraded_in_play[0]];
    let hp = c.enemies[0].hp;
    c.apply(Action::PlayCard {
        hand_index: 0,
        target: Some(0),
    })
    .unwrap();
    assert_eq!(c.enemies[0].hp, hp - 4);
    assert_eq!(c.enemies[0].statuses.get(crate::status::Status::Weak), 2);
}

#[test]
fn removing_a_card_prefers_a_plain_copy_over_an_upgraded_one() {
    let mut r = run();
    r.deck
        .iter_mut()
        .filter(|c| c.id == CardId::Cut)
        .take(1)
        .for_each(|c| c.upgraded = true);
    // The upgraded Cut comes first in the deck.
    offer_of(
        &mut r,
        Boon::gift(Gain::RemoveCards {
            card: CardId::Cut,
            count: 1,
        }),
    );
    r.choose_boon(0).unwrap();
    assert_eq!(r.deck.iter().filter(|c| c.id == CardId::Cut).count(), 4);
    assert_eq!(
        r.deck
            .iter()
            .filter(|c| c.id == CardId::Cut && c.upgraded)
            .count(),
        1
    );
}

#[test]
fn rest_actions_need_a_rest_site() {
    let mut r = ready();
    assert_eq!(r.rest_heal(), Err(RunError::WrongRoom));
    assert_eq!(r.rest_upgrade(0), Err(RunError::WrongRoom));
    let start = r.map.start_nodes()[0];
    r.enter_node(start).unwrap();
    assert_eq!(r.rest_heal(), Err(RunError::WrongRoom));
}

#[test]
fn you_can_walk_out_of_rest_sites_and_shops_but_not_fights() {
    let (mut r, rest) = run_before(NodeKind::Rest);
    r.enter_node(rest).unwrap();
    assert_eq!(r.leave_room(), Ok(()));
    assert_eq!(r.room, None);

    let (mut r, shop) = run_before(NodeKind::Shop);
    r.enter_node(shop).unwrap();
    assert_eq!(r.leave_room(), Ok(()));

    let mut r = ready();
    let start = r.map.start_nodes()[0];
    r.enter_node(start).unwrap();
    assert_eq!(r.leave_room(), Err(RunError::WrongRoom));
    assert_eq!(ready().leave_room(), Err(RunError::WrongRoom));
}

fn in_shop() -> Run {
    let (mut r, shop) = run_before(NodeKind::Shop);
    assert_eq!(r.enter_node(shop), Ok(NodeKind::Shop));
    assert!(matches!(r.room, Some(Room::Shop(_))));
    r
}

fn shop(r: &Run) -> &Shop {
    match &r.room {
        Some(Room::Shop(s)) => s,
        other => panic!("not in a shop: {other:?}"),
    }
}

#[test]
fn buying_a_card() {
    let mut r = in_shop();
    r.gold = 1000;
    let first = shop(&r).cards[0];
    let second_price = shop(&r).cards[1].price;
    r.buy_card(0).unwrap();
    assert_eq!(r.gold, 1000 - first.price);
    assert_eq!(*r.deck.last().unwrap(), first.item);
    assert!(shop(&r).cards[0].sold);
    assert_eq!(r.buy_card(0), Err(RunError::AlreadySold));
    // Too poor for the next one.
    r.gold = second_price - 1;
    assert_eq!(r.buy_card(1), Err(RunError::NotEnoughGold));
    assert_eq!(r.gold, second_price - 1);
    assert_eq!(r.buy_card(99), Err(RunError::BadChoice));
    assert_eq!(r.deck.len(), 13);
}

#[test]
fn buy_gray_adds_the_card_and_takes_gold() {
    let mut r = in_shop();
    r.gold = 1000;
    let first = shop(&r).gray[0];
    let decks = r.deck.len();
    r.buy_gray(0).unwrap();
    assert_eq!(r.gold, 1000 - first.price);
    assert_eq!(r.stats.spent, first.price as u32);
    assert_eq!(r.deck.len(), decks + 1);
    assert_eq!(*r.deck.last().unwrap(), first.item);
    assert!(shop(&r).gray[0].sold);
    assert!(!shop(&r).gray[1].sold);
    assert_eq!(r.history.last().unwrap().kind, HistoryKind::CardBought);
    assert_eq!(r.buy_gray(0), Err(RunError::AlreadySold));
    assert_eq!(r.buy_gray(9), Err(RunError::BadChoice));
}

#[test]
fn buy_gray_without_the_gold_is_refused() {
    let mut r = in_shop();
    let price = shop(&r).gray[0].price;
    r.gold = price - 1;
    let decks = r.deck.len();
    assert_eq!(r.buy_gray(0), Err(RunError::NotEnoughGold));
    assert_eq!(r.gold, price - 1);
    assert_eq!(r.deck.len(), decks);
    assert!(!shop(&r).gray[0].sold);
    assert_eq!(run().buy_gray(0), Err(RunError::WrongRoom));
}

#[test]
fn buying_a_relic() {
    let mut r = in_shop();
    r.gold = 1000;
    let item = shop(&r).relics[0];
    r.buy_relic(0).unwrap();
    assert!(r.relics.contains(&item.item));
    assert_eq!(r.gold, 1000 - item.price);
    assert_eq!(r.buy_relic(0), Err(RunError::AlreadySold));
    assert_eq!(r.buy_relic(9), Err(RunError::BadChoice));
}

#[test]
fn relics_can_be_too_expensive() {
    let mut r = in_shop();
    r.gold = 10;
    assert_eq!(r.buy_relic(0), Err(RunError::NotEnoughGold));
    assert_eq!(r.gold, 10);
    assert!(!r.relics.contains(&shop(&r).relics[0].item));
}

#[test]
fn buying_a_removal() {
    let mut r = in_shop();
    r.gold = 1000;
    let first = r.deck[0];
    assert_eq!(r.buy_removal(99), Err(RunError::BadChoice));
    assert_eq!(r.buy_removal(0), Ok(first));
    assert_eq!(r.gold, 1000 - 75);
    assert_eq!(r.deck.len(), 11);
    assert_eq!(r.removals, 1);
    assert_eq!(r.stats.pruned, 1);
    assert_eq!(r.buy_removal(0), Err(RunError::AlreadySold));
}

#[test]
fn a_shop_left_can_be_walked_back_into_as_it_was() {
    let mut r = in_shop();
    r.gold = 1000;
    r.buy_card(0).unwrap();
    let stock = shop(&r).clone();
    r.leave_room().unwrap();
    assert_eq!(r.room, None);
    assert!(r.left_room.is_some());
    r.return_to_room().unwrap();
    assert_eq!(*shop(&r), stock, "bought cards stay bought");
    assert_eq!(r.left_room, None);
    assert_eq!(r.return_to_room(), Err(RunError::RoomPending));
}

#[test]
fn a_rest_site_left_unused_can_be_walked_back_into() {
    let (mut r, rest) = run_before(NodeKind::Rest);
    r.enter_node(rest).unwrap();
    r.leave_room().unwrap();
    r.return_to_room().unwrap();
    assert_eq!(r.room, Some(Room::Rest));
    // Using it ends it for good.
    r.hp = 10;
    r.rest_heal().unwrap();
    assert_eq!(r.return_to_room(), Err(RunError::WrongRoom));
}

#[test]
fn entering_another_room_closes_the_way_back() {
    let (mut r, shop_node) = run_before(NodeKind::Shop);
    r.enter_node(shop_node).unwrap();
    r.leave_room().unwrap();
    let next = r.available_nodes()[0];
    r.enter_node(next).unwrap();
    assert_eq!(r.left_room, None);
    assert_eq!(r.return_to_room(), Err(RunError::RoomPending));
}

#[test]
fn there_is_nothing_to_return_to_without_leaving_something() {
    assert_eq!(ready().return_to_room(), Err(RunError::WrongRoom));
}

#[test]
fn everything_bought_in_shops_is_counted_as_spent() {
    let mut r = in_shop();
    r.gold = 1000;
    assert_eq!(r.stats.spent, 0);
    let (card, relic, removal) = (
        shop(&r).cards[0].price,
        shop(&r).relics[0].price,
        shop(&r).removal_price,
    );
    r.buy_card(0).unwrap();
    r.buy_relic(0).unwrap();
    r.buy_removal(0).unwrap();
    assert_eq!(r.stats.spent as i32, card + relic + removal);
    // A purchase that fails costs nothing.
    r.gold = 0;
    let _ = r.buy_card(1);
    assert_eq!(r.stats.spent as i32, card + relic + removal);
}

#[test]
fn removal_needs_the_gold_and_gets_pricier() {
    let mut r = in_shop();
    r.gold = 74;
    assert_eq!(r.buy_removal(0), Err(RunError::NotEnoughGold));
    assert_eq!(r.deck.len(), 12);
    r.removals = 2;
    r.leave_room().unwrap();
    // A later shop charges more.
    let (mut r2, shop2) = run_before(NodeKind::Shop);
    r2.removals = 2;
    r2.enter_node(shop2).unwrap();
    assert_eq!(shop(&r2).removal_price, 125);
}

#[test]
fn shop_actions_need_a_shop() {
    let mut r = ready();
    assert_eq!(r.buy_card(0), Err(RunError::WrongRoom));
    assert_eq!(r.buy_relic(0), Err(RunError::WrongRoom));
    assert_eq!(r.buy_removal(0), Err(RunError::WrongRoom));
}

#[test]
fn shops_are_the_same_for_the_same_seed() {
    assert_eq!(shop(&in_shop()), shop(&in_shop()));
}

#[test]
fn the_acts_boss_is_known_from_the_start_and_is_the_one_you_fight() {
    for n in 0..20u64 {
        let (mut r, boss) = run_before(NodeKind::Boss);
        r.seed = Seed::from_bits(n);
        let known = r.act_boss();
        assert!(EncounterId::bosses(r.ancient).contains(&known));
        assert_eq!(known, r.act_boss(), "stable");
        r.enter_node(boss).unwrap();
        let (_, kind, fought) = r.start_room_combat().unwrap();
        assert_eq!(kind, RoomKind::Boss);
        assert_eq!(fought, known);
    }
    // Both of an act's bosses turn up across seeds.
    let (mut r, _) = run_before(NodeKind::Boss);
    let seen: std::collections::HashSet<EncounterId> = (0..40u64)
        .map(|n| {
            r.seed = Seed::from_bits(n);
            r.act_boss()
        })
        .collect();
    assert_eq!(seen.len(), 2, "{seen:?}");
}

#[test]
fn beating_the_boss_completes_the_act() {
    let (mut r, boss) = run_before(NodeKind::Boss);
    assert_eq!(r.next_act(), Err(RunError::ActNotComplete));
    assert_eq!(r.enter_node(boss), Ok(NodeKind::Boss));
    let mut c = r.start_combat(&[EnemyKind::MireLeech]).unwrap();
    c.phase = Phase::Won;
    r.finish_combat(&c, RoomKind::Elite);
    // The act is complete as soon as the boss falls, rewards or not.
    assert!(r.act_complete);
    assert_eq!(r.room, None);
    assert!(r.rewards.is_some());
    assert!(r.available_nodes().is_empty());

    let old_map = r.map.clone();
    r.next_act().unwrap();
    assert!(r.rewards.is_none(), "moving on forfeits what is left");
    assert_eq!(r.act, 2);
    assert_eq!(r.position, None);
    assert!(!r.act_complete);
    assert_ne!(r.map, old_map);
}

#[test]
fn visited_nodes_are_tracked_per_act() {
    let mut r = ready();
    let start = r.map.start_nodes()[0];
    r.enter_node(start).unwrap();
    assert_eq!(r.visited, vec![start]);
    r.act_complete = true;
    r.room = None;
    r.next_act().unwrap();
    assert!(r.visited.is_empty());
}

#[test]
fn room_combat_picks_the_group_for_the_room() {
    let mut r = ready();
    let start = r.map.start_nodes()[0];
    r.enter_node(start).unwrap();
    let (c, kind, enc) = r.start_room_combat().unwrap();
    assert_eq!(kind, RoomKind::Normal);
    // The first floors have the easy groups.
    assert!(EncounterId::easy(r.ancient).contains(&enc), "{enc:?}");
    assert_eq!(c.enemies.len(), enc.enemies().len());

    let (mut r, elite) = run_before(NodeKind::Elite);
    r.enter_node(elite).unwrap();
    let (_, kind, enc) = r.start_room_combat().unwrap();
    assert_eq!(kind, RoomKind::Elite);
    assert!(EncounterId::elites(r.ancient).contains(&enc));

    let (mut r, boss) = run_before(NodeKind::Boss);
    r.enter_node(boss).unwrap();
    let (_, _, enc) = r.start_room_combat().unwrap();
    assert!(EncounterId::bosses(r.ancient).contains(&enc));
}

#[test]
fn only_the_first_three_floors_have_the_easy_groups() {
    let mut r = ready();
    let mut seen_easy = false;
    let mut seen_normal = false;
    for floor in 0..crate::map::FLOORS - 1 {
        let Some(id) = r
            .map
            .nodes
            .iter()
            .position(|n| n.floor == floor && n.kind == NodeKind::Fight)
        else {
            continue;
        };
        r.position = Some(id);
        r.room = Some(Room::Fight);
        let (_, kind, enc) = r.start_room_combat().unwrap();
        assert_eq!(kind, RoomKind::Normal);
        if floor < crate::encounter::EASY_FLOORS {
            assert!(
                EncounterId::easy(r.ancient).contains(&enc),
                "floor {floor}: {enc:?}"
            );
            seen_easy = true;
        } else {
            assert!(
                EncounterId::normals(r.ancient).contains(&enc),
                "floor {floor}: {enc:?}"
            );
            seen_normal = true;
        }
    }
    assert!(seen_easy && seen_normal);
}

#[test]
fn each_act_fights_its_own_enemies() {
    let mut r = ready();
    for act in 1..=3 {
        assert_eq!(r.act, act);
        assert_eq!(r.ancient, Ancient::for_act(act));
        r.offers.clear();
        r.room = Some(Room::Boss);
        let (_, _, enc) = r.start_room_combat().unwrap();
        assert_eq!(enc.ancient(), r.ancient);
        assert!(EncounterId::bosses(Ancient::for_act(act)).contains(&enc));
        r.offers.clear();
        r.act_complete = true;
        r.rewards = None;
        r.next_act().unwrap();
    }
}

#[test]
fn room_combat_needs_a_fight_room_and_is_deterministic() {
    let mut r = ready();
    assert!(matches!(r.start_room_combat(), Err(RunError::WrongRoom)));
    let (mut r, rest) = run_before(NodeKind::Rest);
    r.enter_node(rest).unwrap();
    assert!(matches!(r.start_room_combat(), Err(RunError::WrongRoom)));

    let go = || {
        let mut r = ready();
        let start = r.map.start_nodes()[0];
        r.enter_node(start).unwrap();
        let (c, _, enc) = r.start_room_combat().unwrap();
        (enc, c.hand)
    };
    assert_eq!(go(), go());
}

#[test]
fn the_same_seed_gives_the_same_maps() {
    let mut a = run();
    let mut b = run();
    assert_eq!(a.map, b.map);
    for r in [&mut a, &mut b] {
        r.offers.clear();
        r.act_complete = true;
        r.next_act().unwrap();
    }
    assert_eq!(a.map, b.map);
}

// ---- ending the run -------------------------------------------------

fn finish_won(r: &mut Run, kind: RoomKind, kills: u32) {
    let mut c = Combat::new(r.seed, 0, &r.deck, r.hp, r.max_hp, &[EnemyKind::MireLeech]);
    c.phase = Phase::Won;
    c.kills = kills;
    r.room = Some(match kind {
        RoomKind::Normal => Room::Fight,
        RoomKind::Elite => Room::Elite,
        RoomKind::Boss => Room::Boss,
    });
    r.finish_combat(&c, kind);
}

#[test]
fn the_run_counts_rooms_kills_elites_and_bosses() {
    let mut r = ready();
    let start = r.map.start_nodes()[0];
    r.enter_node(start).unwrap();
    assert_eq!(r.stats.rooms, 1);
    finish_won(&mut r, RoomKind::Normal, 2);
    finish_won(&mut r, RoomKind::Elite, 1);
    finish_won(&mut r, RoomKind::Boss, 3);
    assert_eq!(
        r.stats,
        RunStats {
            rooms: 1,
            enemies: 6,
            elites: 1,
            bosses: 1,
            spent: 0,
            ..r.stats
        }
    );
    assert!(!r.won, "one boss is not enough");
}

#[test]
fn kills_count_even_when_the_fight_is_lost() {
    let mut r = ready();
    let mut c = Combat::new(r.seed, 0, &r.deck, r.hp, r.max_hp, &[EnemyKind::MireLeech]);
    c.phase = Phase::Lost;
    c.kills = 2;
    r.finish_combat(&c, RoomKind::Normal);
    assert!(r.dead);
    assert_eq!(r.stats.enemies, 2);
}

#[test]
fn the_third_boss_wins_the_run() {
    let mut r = ready();
    for _ in 0..2 {
        finish_won(&mut r, RoomKind::Boss, 0);
        assert!(!r.won && !r.is_finished_victory());
    }
    finish_won(&mut r, RoomKind::Boss, 0);
    assert!(r.won && r.act_complete);
    assert!(r.is_finished_victory());
}

#[test]
fn the_third_boss_drops_no_rewards_but_the_first_two_do() {
    let mut r = ready();
    for _ in 0..2 {
        finish_won(&mut r, RoomKind::Boss, 0);
        assert!(r.rewards.is_some());
    }
    finish_won(&mut r, RoomKind::Boss, 0);
    assert!(r.won && r.rewards.is_none());
}

// ---- history --------------------------------------------------------

fn kinds(r: &Run) -> Vec<HistoryKind> {
    r.history.iter().map(|e| e.kind).collect()
}

#[test]
fn rooms_and_fights_are_logged_with_their_numbers() {
    let mut r = ready();
    let start = r.map.start_nodes()[0];
    r.enter_node(start).unwrap();
    let (mut c, kind, _) = r.start_room_combat().unwrap();
    c.phase = Phase::Won;
    c.kills = 2;
    c.player.hp = 55;
    let hp_before = r.hp;
    r.finish_combat(&c, kind);
    assert_eq!(kinds(&r), vec![HistoryKind::Room, HistoryKind::Fight]);
    let room = &r.history[0];
    assert_eq!((room.act, room.floor, room.name.as_str()), (1, 1, "Fight"));
    let fight = &r.history[1];
    assert_eq!(fight.note, "won");
    assert_eq!((fight.n1, fight.n2, fight.n4), (hp_before as i64, 55, 2));
    assert!(!fight.name.is_empty());
}

#[test]
fn dying_is_logged_as_a_lost_fight() {
    let mut r = ready();
    let (mut c, kind, _) = {
        let start = r.map.start_nodes()[0];
        r.enter_node(start).unwrap();
        r.start_room_combat().unwrap()
    };
    c.phase = Phase::Lost;
    r.finish_combat(&c, kind);
    let fight = r.history.last().unwrap();
    assert_eq!(
        (fight.kind, fight.note.as_str(), fight.n2),
        (HistoryKind::Fight, "lost", 0)
    );
}

#[test]
fn everything_taken_or_bought_is_logged() {
    let mut r = ready();
    r.rewards = Some(Rewards {
        gold: Some(20),
        cards: Some(vec![
            CardRef::upgraded(CardId::Cut),
            CardRef::new(CardId::Sting),
        ]),
        extra_cards: None,
        then_cards: None,
        relic: Some(RelicId::QuietBell),
        incense: None,
    });
    r.claim_gold().unwrap();
    r.claim_card(0).unwrap();
    r.claim_relic().unwrap();
    let got: Vec<(HistoryKind, String, i64)> = r
        .history
        .iter()
        .map(|e| (e.kind, e.name.clone(), e.n1))
        .collect();
    assert_eq!(got[0], (HistoryKind::Gold, "Gold".to_string(), 20));
    assert_eq!(got[1], (HistoryKind::CardTaken, "Cut+".to_string(), 1));
    assert_eq!(got[2].0, HistoryKind::RelicTaken);
    assert_eq!(got[2].1, "Quiet Bell");

    let mut r = ready();
    r.rewards = Some(Rewards {
        gold: None,
        cards: Some(vec![CardRef::new(CardId::Cut)]),
        extra_cards: None,
        then_cards: None,
        relic: None,
        incense: None,
    });
    r.skip_cards().unwrap();
    assert_eq!(kinds(&r), vec![HistoryKind::CardSkipped]);
}

#[test]
fn shops_and_rest_sites_are_logged() {
    let (mut r, rest) = run_before(NodeKind::Rest);
    r.enter_node(rest).unwrap();
    r.rest_upgrade(0).unwrap();
    assert_eq!(
        kinds(&r),
        vec![HistoryKind::Room, HistoryKind::CardUpgraded]
    );

    let (mut r, rest) = run_before(NodeKind::Rest);
    r.enter_node(rest).unwrap();
    r.hp = 10;
    r.rest_heal().unwrap();
    let rested = r.history.last().unwrap();
    assert_eq!((rested.kind, rested.n1 > 0), (HistoryKind::Rest, true));

    let (mut r, shop) = run_before(NodeKind::Shop);
    r.enter_node(shop).unwrap();
    r.gold = 999;
    r.buy_card(0).unwrap();
    r.buy_relic(0).unwrap();
    r.buy_removal(0).unwrap();
    assert_eq!(
        kinds(&r),
        vec![
            HistoryKind::Room,
            HistoryKind::CardBought,
            HistoryKind::RelicBought,
            HistoryKind::CardRemoved
        ]
    );
    let bought = &r.history[1];
    assert!(bought.n1 >= 20, "the price is logged");
    assert_eq!(r.history[3].note, "shop");
}

#[test]
fn the_record_has_the_score_deck_relics_and_history() {
    let mut r = ready();
    let start = r.map.start_nodes()[0];
    r.enter_node(start).unwrap();
    let rec = r.record(125);
    assert_eq!(rec.entry.secs, 125);
    assert_eq!(rec.entry.score, rec.score.total);
    assert_eq!(rec.entry.seed, r.seed.to_string());
    assert_eq!(rec.deck.len(), r.deck.len());
    assert_eq!(rec.relics, vec!["Pale Wick"]);
    assert_eq!(rec.history, r.history);
    assert_eq!(rec.score.total, 10, "one room, nothing else");
}

// ---- boss rewards ---------------------------------------------------

#[test]
fn beating_the_boss_offers_gold_and_three_rare_cards() {
    use crate::card::CardRarity;
    let mut r = ready();
    r.room = Some(Room::Boss);
    let (mut done, kind, _) = r.start_room_combat().unwrap();
    assert_eq!(kind, RoomKind::Boss, "the boss uses its own rewards");
    done.player.hp = 7;
    done.phase = Phase::Won;
    r.finish_combat(&done, kind);
    let rw = r.rewards.clone().unwrap();
    let (lo, hi) = RoomKind::Boss.gold_range();
    assert_eq!((lo, hi), (90, 110));
    assert!((lo..=hi).contains(&rw.gold.unwrap()));
    assert_eq!(rw.relic, None);
    let cards = rw.cards.unwrap();
    assert_eq!(cards.len(), 3);
    assert!(
        cards.iter().all(|c| c.id.rarity() == CardRarity::Rare),
        "{cards:?}"
    );
    assert!(r.act_complete);
    r.claim_gold().unwrap();
    r.claim_card(0).unwrap();
    // A boss may drop incense too; take it so nothing is left.
    if r.rewards.as_ref().is_some_and(|rw| rw.incense.is_some()) {
        r.claim_incense().unwrap();
    }
    assert!(r.rewards.is_none());
    assert_eq!(r.hp, 7);
    assert!(r.offers.is_empty());
    r.next_act().unwrap();
    assert_eq!(r.hp, r.max_hp);
    assert_eq!(r.ancient, Ancient::Gravewarden);
    assert_eq!(r.offers.len(), 3);
    assert!(r.offers.iter().all(|b| matches!(b.gain, Gain::Relic(id)
        if Ancient::of_relic(id) == Some(r.ancient))));
}

#[test]
fn the_boss_room_rolls_boss_rewards() {
    let mut r = ready();
    r.room = Some(Room::Boss);
    let (_, kind, enc) = r.start_room_combat().unwrap();
    assert_eq!(kind, RoomKind::Boss);
    assert!(EncounterId::bosses(r.ancient).contains(&enc));
}

#[test]
fn intrinsic_bargains_charge_only_the_relic_drawback() {
    use crate::ancient::Tier;
    for (id, loss, gold) in [
        (RelicId::BloodiedBanner, 12, 0),
        (RelicId::TitheChest, 10, 250),
        (RelicId::ObsidianCrown, 0, 0),
        (RelicId::OverfullSatchel, 0, 0),
        (RelicId::ChaliceOfRot, 0, 0),
        (RelicId::AshCrown, 0, 0),
        (RelicId::FurnaceDoor, 0, 0),
    ] {
        let mut r = ready();
        let a = Ancient::of_relic(id).expect("each bargain belongs to an ancient");
        let b = a
            .pool(Tier::Bargain)
            .into_iter()
            .find(|b| b.gain == Gain::Relic(id))
            .unwrap();
        assert_eq!(b.available(&r), id.character().is_none());
        r.character = crate::character::Character::Keeper;
        assert!(b.available(&r));
        let before = (r.max_hp, r.gold);
        offer_of(&mut r, b);
        r.choose_boon(0).unwrap();
        assert_eq!(
            (r.hp, r.max_hp, r.gold),
            (before.0 - loss, before.0 - loss, before.1 + gold)
        );
        assert!(r.relics.contains(&id));
        assert!(!b.available(&r));
        if loss > 0 {
            let mut poor = ready();
            poor.max_hp = loss + 9;
            assert!(!b.available(&poor));
        }
    }
}

#[test]
fn the_bloodied_banner_costs_max_hp_on_pickup() {
    let mut r = ready();
    r.gain_relic(RelicId::BloodiedBanner);
    assert_eq!((r.hp, r.max_hp), (STARTING_HP - 12, STARTING_HP - 12));
    // Owning it twice never happens, but a tiny max HP is never zeroed.
    let mut r = ready();
    r.max_hp = 5;
    r.hp = 5;
    r.gain_relic(RelicId::BloodiedBanner);
    assert_eq!(r.max_hp, 1);
}

#[test]
fn the_chalice_stops_rest_site_healing_only() {
    let mut r = ready();
    r.gain_relic(RelicId::ChaliceOfRot);
    r.gain_relic(RelicId::MarrowBead);
    r.hp = 30;
    won_fight(&mut r, RoomKind::Normal);
    assert_eq!(r.hp, 34, "Marrow Bead still works under the Chalice");

    let (mut r2, rest) = run_before(NodeKind::Rest);
    r2.gain_relic(RelicId::ChaliceOfRot);
    r2.enter_node(rest).unwrap();
    r2.hp = 30;
    assert_eq!(r2.rest_heal(), Err(RunError::CannotHeal));
    assert!(r2.room.is_some(), "you can still do something else here");
    assert!(r2.rest_upgrade(0).is_ok());

    // An ancient's full heal still works.
    let mut r3 = run();
    r3.gain_relic(RelicId::ChaliceOfRot);
    r3.hp = 10;
    offer_of(&mut r3, Boon::gift(Gain::HealFull));
    r3.choose_boon(0).unwrap();
    assert_eq!(r3.hp, r3.max_hp);
}

#[test]
fn marrow_bead_still_heals_without_the_chalice() {
    let mut r = ready();
    r.gain_relic(RelicId::MarrowBead);
    r.hp = 30;
    won_fight(&mut r, RoomKind::Normal);
    assert_eq!(r.hp, 34);
}

#[test]
fn a_quick_fight_offers_no_gold_but_a_normal_one_can() {
    for kind in [RoomKind::Normal, RoomKind::Elite] {
        let mut q = Run::with_mode(seed(1), Character::Haunter, RunMode::Quick);
        q.offers.clear();
        won_fight(&mut q, kind);
        let rw = q.rewards.as_ref().unwrap();
        assert_eq!(rw.gold, None, "{kind:?}");
        assert!(rw.cards.is_some() || rw.relic.is_some());
    }
    let mut r = ready();
    won_fight(&mut r, RoomKind::Normal);
    assert!(r.rewards.unwrap().gold.is_some());
}

#[test]
fn a_quick_record_keeps_its_mode() {
    let q = Run::with_mode(seed(1), Character::Haunter, RunMode::Quick);
    assert_eq!(q.record(10).mode, RunMode::Quick);
    assert_eq!(q.record(10).entry.mode, RunMode::Quick);
    assert_eq!(run().record(10).entry.mode, RunMode::Normal);
}

#[test]
fn a_quick_win_says_three_bosses() {
    let mut q = Run::with_mode(seed(1), Character::Haunter, RunMode::Quick);
    q.offers.clear();
    q.stats.bosses = 2;
    q.room = Some(Room::Boss);
    won_fight(&mut q, RoomKind::Boss);
    assert!(q.won);
    let rec = q.record(60);
    let line = rec
        .score
        .lines
        .iter()
        .find(|l| l.label == "Victory")
        .unwrap();
    assert_eq!(line.detail, "3 bosses beaten");
}

#[test]
fn hired_knife_gold_is_paid_when_the_fight_is_won() {
    let mut r = ready();
    let mut c = r.start_combat(&[EnemyKind::MireLeech]).unwrap();
    c.gold_gained = 25;
    c.phase = Phase::Won;
    let gold = r.gold;
    r.finish_combat(&c, RoomKind::Normal);
    let fight_gold = Rewards::roll(
        RoomKind::Normal,
        r.character,
        &r.relics,
        &mut r.seed.stream_n(Stream::Rewards, r.fights.saturating_sub(1)),
    )
    .gold
    .unwrap();
    assert_eq!(r.rewards.as_ref().unwrap().gold, Some(fight_gold + 25));
    r.claim_gold().unwrap();
    assert_eq!(r.gold, gold + fight_gold + 25);
}

#[test]
fn hired_knife_gold_is_lost_if_you_die() {
    let mut r = ready();
    let mut c = r.start_combat(&[EnemyKind::MireLeech]).unwrap();
    c.gold_gained = 25;
    c.phase = Phase::Lost;
    let gold = r.gold;
    r.finish_combat(&c, RoomKind::Normal);
    assert_eq!(r.gold, gold);
    assert!(r.rewards.is_none());
}

#[test]
fn quick_play_pays_no_combat_gold() {
    let mut q = Run::with_mode(seed(1), Character::Haunter, RunMode::Quick);
    q.offers.clear();
    let mut c = q.start_combat(&[EnemyKind::MireLeech]).unwrap();
    c.gold_gained = 25;
    c.phase = Phase::Won;
    let gold = q.gold;
    q.finish_combat(&c, RoomKind::Normal);
    assert_eq!(q.rewards.as_ref().unwrap().gold, None);
    assert_eq!(q.gold, gold);
}

#[test]
fn hagglers_lamp_makes_the_shop_stock_four_gray_cards_forty_percent_cheaper() {
    let (plain, node) = run_before(NodeKind::Shop);
    let mut lit = plain.clone();
    lit.relics.push(RelicId::HagglersLamp);
    let (mut plain, mut lit) = (plain, lit);
    plain.enter_node(node).unwrap();
    lit.enter_node(node).unwrap();
    let (a, b) = (shop(&plain), shop(&lit));
    assert_eq!(a.gray.len(), 2, "two gray cards without the lamp");
    assert_eq!(b.gray.len(), 4, "four with it");
    // The same cards come first, at 40% off (to the nearest 5).
    for (x, y) in a.gray.iter().zip(&b.gray) {
        assert_eq!(x.item, y.item);
        let cut = (x.price * 60 / 100 + 2) / 5 * 5;
        assert_eq!(y.price, cut, "{} -> {}", x.price, y.price);
        assert!(y.price < x.price);
    }
    let ids: Vec<CardId> = b.gray.iter().map(|g| g.item.id).collect();
    assert!(ids.iter().enumerate().all(|(i, id)| !ids[..i].contains(id)));
    // Nothing else in the shop changes.
    assert_eq!(a.cards, b.cards);
    assert_eq!(a.relics, b.relics);
    assert_eq!(a.incense, b.incense);
}

#[test]
fn a_shop_after_the_lamp_is_bought_in_the_next_act_still_has_four() {
    let (mut r, node) = run_before(NodeKind::Shop);
    r.relics.push(RelicId::HagglersLamp);
    r.enter_node(node).unwrap();
    assert_eq!(shop(&r).gray.len(), 4);
    r.gold = 10_000;
    r.buy_gray(3).unwrap();
    assert!(shop(&r).gray[3].sold);
}

#[test]
fn a_run_that_does_not_hold_together_is_refused_without_panicking() {
    let mut r = ready();
    assert_eq!(r.validate(), Ok(()));
    let first = r.available_nodes()[0];
    r.enter_node(first).unwrap();
    assert_eq!(r.validate(), Ok(()));
    type Edit = (&'static str, fn(&mut Run));
    let edits: [Edit; 11] = [
        ("position", |r| r.position = Some(usize::MAX)),
        ("visited", |r| r.visited.push(99_999)),
        ("hp over", |r| r.hp = r.max_hp + 1),
        ("hp under", |r| r.hp = -1),
        ("max hp", |r| {
            r.max_hp = 0;
            r.hp = 0;
        }),
        ("act", |r| r.act = 99),
        ("act past the last", |r| r.act = MAX_ACT + 1),
        ("act zero", |r| r.act = 0),
        ("no rooms", |r| r.map.nodes.clear()),
        ("next", |r| r.map.nodes[0].next.push(99_999)),
        ("quick shop", |r| {
            r.room = Some(Room::QuickShop(QuickShop {
                offers: Vec::new(),
                taken: 3,
            }));
        }),
    ];
    edits.iter().for_each(|(what, edit)| {
        let mut bad = r.clone();
        edit(&mut bad);
        assert!(bad.validate().is_err(), "{what}");
    });
}

#[test]
fn validate_bounds_the_numbers_of_a_save() {
    let mut r = ready();
    let first = r.available_nodes()[0];
    r.enter_node(first).unwrap();
    assert_eq!(r.validate(), Ok(()));
    type Edit = (&'static str, fn(&mut Run));
    let edits: [Edit; 9] = [
        ("max hp", |r| r.max_hp = i32::MAX),
        ("gold over", |r| r.gold = i32::MAX),
        ("gold under", |r| r.gold = -1),
        ("fights", |r| r.fights = u32::MAX),
        ("rolls", |r| r.rolls = u32::MAX),
        ("removals", |r| r.removals = u32::MAX),
        ("floor", |r| r.map.nodes[0].floor = usize::MAX),
        ("col", |r| r.map.nodes[0].col = usize::MAX),
        ("seed", |r| {
            r.seed = serde_json::from_str(&(1u64 << 40).to_string()).unwrap()
        }),
    ];
    edits.iter().for_each(|(what, edit)| {
        let mut bad = r.clone();
        edit(&mut bad);
        assert!(bad.validate().is_err(), "{what}");
    });
    // A negative shop price.
    let mut bad = r.clone();
    let mut rng = bad.seed.stream(Stream::Rewards);
    bad.room = Some(Room::Shop(Shop::roll(
        bad.character,
        &bad.relics,
        0,
        0,
        0,
        &mut rng,
    )));
    assert_eq!(bad.validate(), Ok(()));
    if let Some(Room::Shop(s)) = &mut bad.room {
        s.removal_price = -5;
    }
    assert!(bad.validate().is_err());
}

#[test]
fn validate_asks_for_no_more_than_safe_indexing() {
    let mut r = ready();
    let first = r.available_nodes()[0];
    r.enter_node(first).unwrap();
    // Where the player stands need not be the last room visited (only in range).
    r.visited.insert(0, r.map.boss());
    assert_eq!(r.validate(), Ok(()));
    r.visited.clear();
    assert_eq!(r.validate(), Ok(()));
    // Any act up to the last is real, whichever Ancient it has.
    (1..=MAX_ACT).for_each(|act| {
        r.act = act;
        assert_eq!(r.validate(), Ok(()), "act {act}");
    });
    // The reason says what is wrong.
    r.position = Some(99_999);
    assert!(r.validate().unwrap_err().contains("99999"));
}

#[test]
fn a_position_outside_the_map_does_not_panic() {
    let mut r = Run::new("K7QM-X2PA".parse().unwrap());
    r.position = Some(usize::MAX);
    assert!(r.available_nodes().is_empty());
    r.log(HistoryEntry::new(HistoryKind::Room, "x"));
    assert_eq!(r.history.last().map(|h| h.floor), Some(0));
}
