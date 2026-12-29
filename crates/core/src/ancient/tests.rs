use super::*;
use crate::seed::{Seed, Stream};

fn run() -> Run {
    let mut r = Run::new("K7QM-X2PA".parse().unwrap());
    r.offers.clear();
    r
}

fn rng(n: u64) -> Rng {
    Seed::from_bits(n).stream(Stream::Events)
}

#[test]
fn percentages_round_down_but_never_to_zero() {
    assert_eq!(percent_of(70, 15), 10);
    assert_eq!(percent_of(70, 10), 7);
    assert_eq!(percent_of(5, 10), 1);
    assert_eq!(percent_of(100, 15), 15, "scales with max HP");
}

#[test]
fn bargains_include_both_explicit_and_intrinsic_costs() {
    assert_eq!(Boon::gift(Gain::Gold(50)).tier(), Tier::Gift);
    assert_eq!(
        Boon::bargain(Gain::RandomRelic, Cost::HpPercent(15)).tier(),
        Tier::Bargain
    );
    for a in Ancient::ALL {
        assert!(a.pool(Tier::Gift).iter().all(|b| b.tier() == Tier::Gift));
        assert!(
            a.pool(Tier::Bargain)
                .iter()
                .all(|b| b.tier() == Tier::Bargain)
        );
    }
}

#[test]
fn every_ancient_has_enough_of_each_tier_at_the_start() {
    let r = run();
    for a in Ancient::ALL {
        for (tier, n) in [(Tier::Gift, GIFTS), (Tier::Bargain, BARGAINS)] {
            let ok = a.candidates(tier, &r, &mut rng(1)).len();
            assert!(ok >= n, "{a:?} {tier:?}: {ok} available");
        }
    }
}

#[test]
fn offers_are_one_gift_then_two_bargains() {
    for n in 0..80 {
        let r = Run::new(Seed::from_bits(n));
        let tiers: Vec<Tier> = r.offers.iter().map(|b| b.tier()).collect();
        assert_eq!(
            tiers,
            vec![Tier::Gift, Tier::Bargain, Tier::Bargain],
            "seed {n}"
        );
    }
}

#[test]
fn offers_are_available_distinct_and_have_concrete_relics() {
    for n in 0..80 {
        let r = Run::new(Seed::from_bits(n));
        for (i, b) in r.offers.iter().enumerate() {
            assert!(b.available(&r), "seed {n}: {b:?}");
            assert_ne!(b.gain, Gain::RandomRelic, "seed {n}: unresolved");
            assert!(!r.offers[i + 1..].contains(b), "seed {n}: duplicate");
        }
        // Never the same relic twice.
        let relics: Vec<RelicId> = r
            .offers
            .iter()
            .filter_map(|b| match b.gain {
                Gain::Relic(r) => Some(r),
                _ => None,
            })
            .collect();
        let mut dedup = relics.clone();
        dedup.sort_by_key(|r| r.name());
        dedup.dedup();
        assert_eq!(dedup.len(), relics.len(), "seed {n}");
    }
}

#[test]
fn offers_are_deterministic() {
    let a = Run::new(Seed::from_bits(3));
    let b = Run::new(Seed::from_bits(3));
    assert_eq!(a.offers, b.offers);
}

#[test]
fn each_ancient_has_its_own_relics_and_nobody_else_offers_them() {
    use crate::relic::Rarity;
    let own: Vec<RelicId> = RelicId::ALL
        .into_iter()
        .filter(|r| r.rarity() == Rarity::Ancient)
        .collect();
    for relic in &own {
        let givers: Vec<Ancient> = Ancient::ALL
            .into_iter()
            .filter(|a| {
                [Tier::Gift, Tier::Bargain]
                    .into_iter()
                    .any(|t| a.pool(t).iter().any(|b| b.gain == Gain::Relic(*relic)))
            })
            .collect();
        assert_eq!(givers.len(), 1, "{relic:?}");
        assert_eq!(Ancient::of_relic(*relic), Some(givers[0]));
    }
    for a in Ancient::ALL {
        let bargains = match a {
            Ancient::Lamplighter => 7,
            Ancient::Gravewarden => 9,
            Ancient::Ashweather => 8,
        };
        let relics = |t: Tier| {
            a.pool(t)
                .into_iter()
                .filter(|b| matches!(b.gain, Gain::Relic(_)))
                .count()
        };
        // Sethe's third gift is the Crucible, Ashweather's is Pressed Posy; Orrin has two.
        let gifts = if a == Ancient::Lamplighter { 2 } else { 3 };
        assert_eq!(relics(Tier::Gift), gifts, "{a:?}");
        assert_eq!(relics(Tier::Bargain), bargains, "{a:?}");
        // And that is everything they offer.
        assert_eq!(a.pool(Tier::Gift).len(), gifts, "{a:?}");
        assert_eq!(a.pool(Tier::Bargain).len(), bargains, "{a:?}");
        // No other pool names a relic that only an ancient gives, outside its own.
        for t in [Tier::Gift, Tier::Bargain] {
            for b in a.pool(t) {
                if let Gain::Relic(r) = b.gain {
                    assert_eq!(r.rarity(), Rarity::Ancient, "{a:?} {r:?}");
                }
            }
        }
    }
    // Ancient relics never drop from elites or go on sale.
    for r in own {
        assert!(!RelicId::OFFERABLE.contains(&r));
    }
}

#[test]
fn each_ancient_draws_from_its_own_pools() {
    for n in 0..80 {
        let r = Run::new(Seed::from_bits(n));
        for b in &r.offers {
            let pool = r.ancient.pool(b.tier());
            let known = pool.iter().any(|p| match (p.gain, b.gain) {
                (Gain::RandomRelic, Gain::Relic(_)) => p.cost == b.cost,
                _ => p == b,
            });
            assert!(known, "seed {n}: {:?} offered {b:?}", r.ancient);
        }
    }
}

#[test]
fn hp_costs_are_percentages_of_max_hp() {
    let mut r = run();
    assert_eq!(Cost::HpPercent(15).amount(&r), 10);
    r.max_hp = 100;
    assert_eq!(Cost::HpPercent(15).amount(&r), 15);
    assert_eq!(Cost::MaxHpPercent(10).amount(&r), 10);
    // Gold is a flat amount.
    assert_eq!(Cost::Gold(75).amount(&r), 75);
}

#[test]
fn every_bargain_has_exactly_one_price() {
    for a in Ancient::ALL {
        for b in a.pool(Tier::Bargain) {
            let intrinsic = matches!(b.gain, Gain::Relic(r) if r.def().drawback().is_some());
            assert_ne!(b.cost.is_some(), intrinsic, "{b:?}");
        }
    }
}

#[test]
fn costs_that_would_kill_or_cripple_are_unavailable() {
    let mut r = run();
    r.hp = 10;
    assert!(!Cost::HpPercent(15).affordable(&r), "10 HP can't pay 10");
    r.hp = 11;
    assert!(Cost::HpPercent(15).affordable(&r));
    r.max_hp = 15;
    assert!(
        !Cost::MaxHpPercent(40).affordable(&r),
        "would drop below 10"
    );
    r.gold = 74;
    assert!(!Cost::Gold(75).affordable(&r));
    r.gold = 75;
    assert!(Cost::Gold(75).affordable(&r));
}

#[test]
fn an_unaffordable_cost_makes_the_whole_boon_unavailable() {
    let mut r = run();
    let b = Boon::bargain(Gain::CardChoice(Some(CardRarity::Rare)), Cost::Gold(75));
    assert!(b.available(&r));
    r.gold = 10;
    assert!(!b.available(&r));
}

#[test]
fn full_hp_run_is_not_offered_a_heal() {
    let r = run();
    assert!(!Boon::gift(Gain::HealFull).available(&r));
}

#[test]
fn remove_is_unavailable_without_enough_copies() {
    let mut r = run();
    r.deck.retain(|c| c.id != CardId::Cut);
    let b = Boon::gift(Gain::RemoveCards {
        card: CardId::Cut,
        count: 2,
    });
    assert!(!b.available(&r));
}

#[test]
fn relic_boons_vanish_when_every_relic_is_owned() {
    let mut r = run();
    r.relics = RelicId::ALL.to_vec();
    assert!(!Boon::bargain(Gain::RandomRelic, Cost::HpPercent(15)).available(&r));
    for a in Ancient::ALL {
        let offers = a.roll_offers(&r, &mut rng(2));
        assert!(
            offers.iter().all(|b| !matches!(b.gain, Gain::Relic(_))),
            "{a:?}"
        );
    }
}

#[test]
fn descriptions_spell_out_gain_and_cost() {
    let r = run();
    let b = Boon::bargain(Gain::RandomRelic, Cost::HpPercent(15));
    assert_eq!(b.description(&r), "Gain a random relic. Lose 10 HP.");
    let b = Boon::bargain(Gain::CardChoice(Some(CardRarity::Rare)), Cost::Gold(75));
    assert_eq!(b.name(), "Choose a rare card");
    assert_eq!(b.description(&r), "Choose 1 of 3 rare cards. Lose 75 gold.");
    let b = Boon::gift(Gain::MaxHpPercent(10));
    assert_eq!(b.description(&r), "Gain 10% max HP (7).");
}

#[test]
fn every_ancient_asks_in_their_own_voice_to_whoever_is_asking() {
    let mut seen = std::collections::HashSet::new();
    for a in Ancient::ALL {
        for who in Character::ALL {
            let (g, p) = (a.greeting(who), a.prompt(who));
            assert!(g.len() > 20, "{a:?} to {who:?}: {g}");
            let lower = p.to_lowercase();
            assert!(
                lower.contains("gift") && lower.contains("bargain"),
                "{a:?} to {who:?}: {p}"
            );
            assert!(
                seen.insert(g) && seen.insert(p),
                "{a:?} to {who:?} repeats words"
            );
        }
    }
}

#[test]
fn every_boon_has_a_name_and_description() {
    let r = run();
    for a in Ancient::ALL {
        for tier in [Tier::Gift, Tier::Bargain] {
            for b in a.pool(tier) {
                assert!(
                    !b.name().is_empty() && !b.description(&r).is_empty(),
                    "{b:?}"
                );
            }
        }
    }
}

#[test]
fn the_first_ancient_offers_nothing_that_changes_base_energy() {
    let first = Ancient::for_act(1);
    for t in [Tier::Gift, Tier::Bargain] {
        for b in first.pool(t) {
            if let Gain::Relic(r) = b.gain {
                assert_eq!(r.def().energy_bonus(), 0, "{first:?} offers {r:?}");
            }
        }
    }
    // They are for later acts, and only ancients hand them out.
    for r in RelicId::ALL {
        if r.def().energy_bonus() != 0 {
            let who = Ancient::of_relic(r).expect("an ancient offers it");
            assert_ne!(who, first, "{r:?}");
            assert!(!RelicId::OFFERABLE.contains(&r), "{r:?}");
        }
    }
}

#[test]
fn the_crucible_says_what_the_starter_relic_becomes() {
    let r = run();
    let text = Boon {
        gain: Gain::Relic(RelicId::Crucible),
        cost: None,
    }
    .description(&r);
    // The Haunter starts with Pale Wick.
    assert!(
        text.contains("Pale Wick") && text.contains("Waxen Wick") && text.contains("draw 3 extra"),
        "{text}"
    );
}

#[test]
fn the_gray_card_relics_are_in_their_ancients_pools_with_the_right_tier_and_cost() {
    use crate::relic::Rarity;
    let own = |a: Ancient, tier: Tier| -> Vec<Boon> { a.pool(tier) };
    let has = |a: Ancient, tier: Tier, relic: RelicId| -> Option<Boon> {
        own(a, tier)
            .into_iter()
            .find(|b| b.gain == Gain::Relic(relic))
    };
    // (ancient, tier, relic, cost)
    let table = [
        (
            Ancient::Lamplighter,
            Tier::Bargain,
            RelicId::PedlarsCoin,
            Some(Cost::Gold(50)),
        ),
        (
            Ancient::Lamplighter,
            Tier::Bargain,
            RelicId::HagglersLamp,
            Some(Cost::MaxHpPercent(8)),
        ),
        (
            Ancient::Gravewarden,
            Tier::Bargain,
            RelicId::GraveRobbersHook,
            Some(Cost::HpPercent(20)),
        ),
        (
            Ancient::Gravewarden,
            Tier::Bargain,
            RelicId::BoneChime,
            None,
        ),
        (Ancient::Ashweather, Tier::Gift, RelicId::PressedPosy, None),
        (
            Ancient::Ashweather,
            Tier::Bargain,
            RelicId::HeirloomLocket,
            Some(Cost::MaxHpPercent(10)),
        ),
    ];
    for (ancient, tier, relic, cost) in table {
        assert_eq!(relic.rarity(), Rarity::Ancient, "{relic:?}");
        let boon = has(ancient, tier, relic).unwrap_or_else(|| panic!("{ancient:?} {relic:?}"));
        assert_eq!(boon.cost, cost, "{relic:?}");
        assert_eq!(boon.tier(), tier, "{relic:?}");
        assert_eq!(Ancient::of_relic(relic), Some(ancient));
        // Nobody else offers it, and it is not for sale or an elite drop.
        for other in Ancient::ALL.into_iter().filter(|a| *a != ancient) {
            assert!(has(other, Tier::Gift, relic).is_none());
            assert!(has(other, Tier::Bargain, relic).is_none());
        }
        assert!(!RelicId::OFFERABLE.contains(&relic));
    }
    // The Bone Chime's price is its own: one fewer card drawn each turn.
    assert!(RelicId::BoneChime.def().drawback_text().is_some());
}

#[test]
fn pedlars_coin_is_a_bargain_for_fifty_gold_and_never_a_gift() {
    let coin = Gain::Relic(RelicId::PedlarsCoin);
    let pool = Ancient::Lamplighter;
    assert!(pool.pool(Tier::Gift).iter().all(|b| b.gain != coin));
    let deal = pool
        .pool(Tier::Bargain)
        .into_iter()
        .find(|b| b.gain == coin)
        .unwrap();
    assert_eq!(deal.cost, Some(Cost::Gold(50)));

    let mut r = run();
    r.gold = 49;
    assert!(!deal.available(&r), "49 gold cannot buy it");
    r.gold = 120;
    assert!(deal.available(&r));
    r.offers = vec![deal];
    r.choose_boon(0).unwrap();
    assert_eq!(r.gold, 70);
    assert!(r.relics.contains(&RelicId::PedlarsCoin));
    assert_eq!(r.rewards.as_ref().unwrap().cards.as_ref().unwrap().len(), 3);
}

#[test]
fn the_gray_card_relics_have_the_names_and_texts_of_the_spec() {
    let table = [
        (
            RelicId::PedlarsCoin,
            "Pedlar's Coin",
            "Choose 1 of 3 gray cards to add to your deck.",
        ),
        (
            RelicId::HagglersLamp,
            "Haggler's Lamp",
            "Shops have 4 gray cards, and gray cards cost 40% less.",
        ),
        (
            RelicId::GraveRobbersHook,
            "Grave-robber's Hook",
            "After each elite fight, choose 1 of 3 gray cards.",
        ),
        (
            RelicId::PressedPosy,
            "Pressed Posy",
            "The first gray card you play each fight heals 5 HP.",
        ),
        (
            RelicId::HeirloomLocket,
            "Heirloom Locket",
            "Choose a card in your deck. It is Innate for the run.",
        ),
    ];
    for (relic, name, text) in table {
        assert_eq!((relic.name(), relic.description()), (name, text));
    }
    assert_eq!(RelicId::BoneChime.name(), "Bone Chime");
    assert!(
        RelicId::BoneChime
            .description()
            .starts_with("Each fight starts with a random gray card in your hand, for that fight.")
    );
}
