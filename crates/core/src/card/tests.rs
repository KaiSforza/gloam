use super::*;

const STARTERS: [CardId; 4] = [CardId::Cut, CardId::Shroud, CardId::Fade, CardId::Sting];

#[test]
fn every_id_resolves_to_its_own_spec() {
    let mut names = std::collections::HashSet::new();
    for id in CardId::ALL {
        assert_eq!(id.spec().id(), id);
        assert!(!id.def().upgraded, "{id:?}");
        assert!(names.insert(id.def().name), "{id:?} shares a name");
    }
}

#[test]
fn cards_belong_to_a_character_unless_they_are_junk() {
    for id in CardId::ALL {
        let junk = matches!(id.def().kind, CardKind::StatusCard | CardKind::Curse);
        assert_eq!(id.character().is_none(), junk || id.is_gray(), "{id:?}");
    }
    for id in haunter_starter_deck() {
        assert_eq!(id.character(), Some(Character::Haunter), "{id:?}");
    }
}

#[test]
fn repeating_x_cards_never_ask_for_a_choice() {
    let probes = [CardId::ProbeX, CardId::ProbeXFlat, CardId::ProbeXExhaust];
    for id in CardId::ALL.into_iter().chain(probes) {
        let def = id.def();
        if def.x_cost && def.x_repeats {
            assert!(!def.effects.iter().any(|e| e.needs_choice()), "{id:?}");
        }
    }
}

#[test]
fn x_card_text_and_label() {
    let x = CardId::ProbeX.def();
    assert_eq!(x.description(), "X times: Deal 3 damage.");
    assert_eq!(x.cost_label(), "X");
    assert!(x.keywords().contains(&Keyword::X));
    let flat = CardId::ProbeXFlat.def();
    assert_eq!(flat.description(), "Gain 5 Block.");
    assert_eq!(flat.cost_label(), "X");
    assert!(flat.keywords().contains(&Keyword::X));
    assert_eq!(CardId::Cut.def().cost_label(), "1");
    assert_eq!(CardId::Burn.def().cost_label(), "-");
    assert!(!CardId::Cut.def().keywords().contains(&Keyword::X));
}

#[test]
fn the_keepers_starter_deck_matches_the_design() {
    let deck = keeper_starter_deck();
    assert_eq!(deck.len(), 12);
    let count = |id: CardId| deck.iter().filter(|c| **c == id).count();
    assert_eq!(count(CardId::Singe), 5);
    assert_eq!(count(CardId::Shutter), 5);
    assert_eq!(count(CardId::Kindling), 1);
    assert_eq!(count(CardId::Flare), 1);
    for id in deck {
        assert_eq!(id.rarity(), CardRarity::Starter, "{id:?}");
        assert_eq!(id.character(), Some(Character::Keeper), "{id:?}");
        assert!(!id.def().exhaust, "no starter exhausts: {id:?}");
    }
    let text = |id: CardId| id.def().description();
    assert_eq!(text(CardId::Singe), "Deal 6 damage.");
    assert_eq!(text(CardId::Shutter), "Gain 5 Block.");
    assert_eq!(text(CardId::Kindling), "Gain 1 Energized. Draw 1.");
    assert_eq!(text(CardId::Flare), "Deal 4 damage. Gain 1 Energy.");
}

#[test]
fn cost_cut_texts() {
    let text = |id: CardId| id.def().description();
    assert_eq!(
        text(CardId::ProbeCutRandom),
        "A random card in your hand costs 1 less this turn."
    );
    assert_eq!(
        text(CardId::ProbeCutHand),
        "Cards in your hand cost 1 less this turn."
    );
    assert_eq!(text(CardId::ProbeCutNext), "Your next card costs 2 less.");
}

#[test]
fn energy_next_turn_text() {
    let text = CardId::ProbeEnergyNext.def().description();
    assert_eq!(text, "Gain 2 Energized.");
}

#[test]
fn starter_deck_has_twelve_cards() {
    assert_eq!(haunter_starter_deck().len(), 12);
}

#[test]
fn all_lists_every_card_exactly_once() {
    let mut seen = std::collections::HashSet::new();
    for id in CardId::ALL {
        assert!(seen.insert(id), "{id:?} listed twice");
    }
    assert_eq!(seen.len(), 99 + CardId::GRAY.len());
    for id in CardId::GRAY {
        assert!(CardId::ALL.contains(&id), "{id:?}");
    }
}

#[test]
fn gray_cards_are_never_in_the_reward_pool() {
    for id in CardId::GRAY {
        assert!(id.is_gray(), "{id:?}");
        assert!(id.character().is_none(), "{id:?}");
        assert!(!CardId::REWARD_POOL.contains(&id), "{id:?}");
    }
    for character in [Character::Haunter, Character::Keeper, Character::Witch] {
        let pool = CardId::reward_pool_for(character);
        assert!(pool.iter().all(|c| !c.is_gray()), "{character:?}");
    }
    assert!(!CardId::Cut.is_gray() && !CardId::Burn.is_gray());
}

#[test]
fn gray_choice_returns_distinct_gray_cards() {
    let mut rng = crate::seed::Seed::from_bits(7).stream(crate::seed::Stream::Shop);
    let picked = gray_choice(&mut rng, 3);
    assert!(!picked.is_empty() && picked.len() <= 3);
    let unique: std::collections::HashSet<_> = picked.iter().collect();
    assert_eq!(unique.len(), picked.len());
    assert!(picked.iter().all(|c| c.is_gray()));
    assert_eq!(gray_choice(&mut rng, 0), vec![]);
    let all = gray_choice(&mut rng, 100);
    assert_eq!(
        all.len(),
        CardId::GRAY.len(),
        "fewer when the list is short"
    );
}

#[test]
fn reward_pool_is_everything_but_starters_and_created_cards() {
    let expected: Vec<CardId> = CardId::ALL
        .into_iter()
        .filter(|c| {
            c.rarity() != CardRarity::Starter
                && !c.is_gray()
                && !matches!(
                    c,
                    CardId::Sliver
                        | CardId::AcornSeedBed
                        | CardId::Burn
                        | CardId::Doubt
                        | CardId::Ache
                        | CardId::Haze
                        | CardId::Gnaw
                        | CardId::Torpor
                        | CardId::Brand
                )
        })
        .collect();
    assert_eq!(CardId::REWARD_POOL.to_vec(), expected);
    for c in haunter_starter_deck() {
        assert!(!CardId::REWARD_POOL.contains(&c), "{c:?}");
    }
}

#[test]
fn rarities_match_how_cards_are_obtained() {
    for id in CardId::ALL.into_iter().filter(|c| !c.is_gray()) {
        let in_pool = CardId::REWARD_POOL.contains(&id);
        let offered = CardRarity::OFFERED.contains(&id.rarity());
        assert_eq!(in_pool, offered, "{id:?} is {:?}", id.rarity());
    }
    for id in STARTERS {
        assert_eq!(id.rarity(), CardRarity::Starter, "{id:?}");
    }
    for id in haunter_starter_deck() {
        assert_eq!(id.rarity(), CardRarity::Starter, "{id:?}");
    }
    let of = |r: CardRarity| -> Vec<CardId> {
        CardId::ALL
            .into_iter()
            .filter(|c| c.rarity() == r)
            .collect()
    };
    assert_eq!(
        of(CardRarity::Special),
        vec![CardId::Sliver, CardId::AcornSeedBed]
    );
    assert_eq!(of(CardRarity::Status), vec![CardId::Burn]);
    assert_eq!(
        of(CardRarity::Curse),
        vec![
            CardId::Doubt,
            CardId::Ache,
            CardId::Haze,
            CardId::Gnaw,
            CardId::Torpor,
            CardId::Brand,
        ]
    );
    // The rarity says what the card is, so it agrees with the kind.
    for id in CardId::ALL {
        match id.def().kind {
            CardKind::StatusCard => assert_eq!(id.rarity(), CardRarity::Status),
            CardKind::Curse => assert_eq!(id.rarity(), CardRarity::Curse),
            _ => {}
        }
    }
}

#[test]
fn every_offered_rarity_has_cards() {
    let counts: Vec<usize> = CardRarity::OFFERED
        .iter()
        .map(|&r| CardId::of_rarity(r, Character::Haunter).len())
        .collect();
    assert_eq!(counts, vec![11, 10, 8]);
    let keeper: Vec<usize> = CardRarity::OFFERED
        .iter()
        .map(|&r| CardId::of_rarity(r, Character::Keeper).len())
        .collect();
    assert_eq!(keeper, vec![6, 9, 7]);
    let witch: Vec<usize> = CardRarity::OFFERED
        .iter()
        .map(|&r| CardId::of_rarity(r, Character::Witch).len())
        .collect();
    assert_eq!(witch, vec![10, 10, 6]);
    assert_eq!(
        counts.iter().chain(&keeper).chain(&witch).sum::<usize>(),
        CardId::REWARD_POOL.len()
    );
}

#[test]
fn powers_that_shape_a_deck_are_rare() {
    for id in [
        CardId::Miasma,
        CardId::Fangs,
        CardId::Grudge,
        CardId::BriarHide,
    ] {
        assert_eq!(id.rarity(), CardRarity::Rare, "{id:?}");
    }
}

#[test]
fn thorns_cards_give_block_and_thorns() {
    let thorns = |n| Effect::ApplySelf {
        status: Status::Thorns,
        amount: n,
    };
    let veil = CardId::BrambleVeil.def();
    // Bramble Veil's Thorns last only until your next turn, so they are its own effect.
    let for_a_turn = |effects: &[Effect], block: i32| {
        matches!(
            effects,
            [Effect::Block(b), Effect::Custom(c, 2)] if *b == block && c.name == "thorns_for_a_turn"
        )
    };
    assert!(for_a_turn(&veil.effects, 5), "{:?}", veil.effects);
    assert_eq!(CardId::BrambleVeil.character(), Some(Character::Haunter));
    assert_eq!(CardId::BrambleVeil.rarity(), CardRarity::Uncommon);
    let hide = CardId::BriarHide.def();
    assert_eq!(hide.kind, CardKind::Power);
    assert_eq!(hide.effects, vec![thorns(3)]);
    assert_eq!(CardId::BriarHide.character(), Some(Character::Haunter));
    let wick = CardId::BarbedWick.def();
    assert!(for_a_turn(&wick.effects, 4), "{:?}", wick.effects);
    assert_eq!(CardId::BarbedWick.character(), Some(Character::Keeper));
    assert_eq!(CardId::BarbedWick.rarity(), CardRarity::Uncommon);
    let upgraded = CardId::BrambleVeil.upgraded_def().effects;
    assert!(for_a_turn(&upgraded, 7), "{upgraded:?}");
    assert_eq!(CardId::BriarHide.upgraded_def().effects, vec![thorns(4)]);
    let wick_up = CardId::BarbedWick.upgraded_def().effects;
    assert!(for_a_turn(&wick_up, 6), "{wick_up:?}");
}

#[test]
fn nettle_cap_gives_thorns() {
    let thorns = |n| Effect::ApplySelf {
        status: Status::Thorns,
        amount: n,
    };
    let cap = CardId::NettleCap.def();
    assert_eq!(cap.name, "Nettle Cap");
    assert_eq!(cap.cost, 1);
    assert_eq!(cap.kind, CardKind::Power);
    assert_eq!(cap.effects, vec![thorns(2), Effect::GrowMush(1)]);
    assert_eq!(CardId::NettleCap.character(), Some(Character::Witch));
    assert_eq!(CardId::NettleCap.rarity(), CardRarity::Rare);
    assert_eq!(
        CardId::NettleCap.upgraded_def().effects,
        vec![thorns(3), Effect::GrowMush(1)]
    );
}

#[test]
fn rarity_names() {
    assert_eq!(CardRarity::Uncommon.name(), "Uncommon");
    assert_eq!(CardRarity::Special.name(), "Special");
    assert_eq!(CardRarity::Status.name(), "Status");
    assert_eq!(CardRarity::Curse.name(), "Curse");
}

#[test]
fn every_card_has_a_real_upgrade() {
    for id in CardId::ALL {
        if matches!(id.def().kind, CardKind::StatusCard | CardKind::Curse) {
            continue;
        }
        let (base, up) = (id.def(), id.upgraded_def());
        assert!(up.upgraded && !base.upgraded, "{id:?}");
        let unflagged = CardDef {
            upgraded: false,
            ..up.clone()
        };
        assert_ne!(base, unflagged, "{id:?} upgrade changes nothing");
        assert!(
            base.description() != up.description() || up.cost < base.cost,
            "{id:?}"
        );
        assert_eq!(base.name, up.name, "{id:?}");
        assert_eq!(base.kind, up.kind, "{id:?}");
        assert_eq!(base.target, up.target, "{id:?}");
        assert!(up.cost <= base.cost, "{id:?} got dearer");
        // Keywords stay as they are, except that an upgrade may drop Exhaust.
        assert_eq!(
            (base.retain, base.ethereal, base.innate),
            (up.retain, up.ethereal, up.innate),
            "{id:?}"
        );
        assert!(base.exhaust || !up.exhaust, "{id:?} gained Exhaust");
    }
}

#[test]
fn status_cards_cannot_be_upgraded() {
    assert_eq!(
        CardId::Burn.upgraded_def().description(),
        CardId::Burn.def().description()
    );
    assert!(!CardId::Burn.upgraded_def().upgraded);
}

#[test]
fn curses_are_unplayable_and_cannot_be_upgraded() {
    for id in [CardId::Doubt, CardId::Ache] {
        let d = id.def();
        assert!(d.unplayable && d.kind == CardKind::Curse, "{id:?}");
        assert!(!CardRef::new(id).upgradable());
        assert!(!id.upgraded_def().upgraded);
    }
    assert_eq!(CardId::Doubt.def().description(), "Unplayable.");
    assert_eq!(
        CardId::Ache.def().description(),
        "Unplayable. End of turn, if in hand: Take 1 damage."
    );
    assert!(CardRef::new(CardId::Cut).upgradable());
    assert!(!CardRef::upgraded(CardId::Cut).upgradable());
}

#[test]
fn the_other_curses_say_what_they_do() {
    for id in [CardId::Haze, CardId::Gnaw, CardId::Torpor, CardId::Brand] {
        let d = id.def();
        assert!(d.unplayable && d.kind == CardKind::Curse, "{id:?}");
        assert!(!CardRef::new(id).upgradable());
        assert_eq!(id.rarity(), CardRarity::Curse);
        assert!(!CardId::REWARD_POOL.contains(&id));
    }
    assert_eq!(CardId::Haze.def().description(), "Unplayable. Ethereal.");
    assert_eq!(
        CardId::Gnaw.def().description(),
        "Unplayable. End of turn, if in hand: Take 3 damage. Ethereal."
    );
    assert_eq!(
        CardId::Torpor.def().description(),
        "Unplayable. End of turn, if in hand: Draw 2 fewer cards next turn."
    );
    assert_eq!(CardId::Brand.def().description(), "Unplayable. Eternal.");
    assert!(CardId::Brand.def().keywords().contains(&Keyword::Eternal));
}

#[test]
fn only_eternal_cards_cannot_leave_the_deck() {
    for id in CardId::ALL {
        assert_eq!(CardRef::new(id).removable(), id != CardId::Brand, "{id:?}");
    }
}

#[test]
fn burn_is_unplayable_junk_that_bites() {
    let d = CardId::Burn.def();
    assert!(d.unplayable);
    assert_eq!(d.kind, CardKind::StatusCard);
    assert_eq!(
        d.description(),
        "Unplayable. End of turn, if in hand: Take 2 damage."
    );
    assert!(d.keywords().contains(&Keyword::Unplayable));
}

#[test]
fn upgrades_are_modest() {
    // Raising a number never more than doubles it, and a card never both
    // gets cheaper and gets bigger numbers.
    for id in CardId::ALL {
        let (base, up) = (id.def(), id.upgraded_def());
        let nums = |d: &CardDef| -> Vec<i32> {
            d.segments(&Statuses::default(), None)
                .into_iter()
                .filter_map(|s| match s {
                    Segment::Number { base, .. } => Some(base),
                    _ => None,
                })
                .collect()
        };
        let (b, u) = (nums(&base), nums(&up));
        assert_eq!(b.len(), u.len(), "{id:?}");
        for (x, y) in b.iter().zip(&u) {
            assert!(y <= &(x * 2), "{id:?}: {x} -> {y}");
        }
        if up.cost < base.cost {
            assert_eq!(b, u, "{id:?} is cheaper and bigger");
        }
    }
}

#[test]
fn sting_plus_weakens_for_two_turns_and_hits_a_little_harder() {
    let (base, up) = (CardId::Sting.def(), CardId::Sting.upgraded_def());
    assert_eq!(base.description(), "Deal 3 damage. Apply 1 Weak.");
    assert_eq!(up.description(), "Deal 4 damage. Apply 2 Weak.");
    assert_eq!(up.display_name(), "Sting+");
    assert_eq!(base.display_name(), "Sting");
}

#[test]
fn upgraded_cards_keep_their_rules() {
    assert!(CardId::Slink.upgraded_def().retain);
    assert!(CardId::Wither.upgraded_def().exhaust);
    assert_eq!(CardId::Curdle.upgraded_def().cost, 1);
    assert_eq!(
        CardId::SliverStorm.upgraded_def().description(),
        "Add 3 Slivers to your hand."
    );
    assert_eq!(
        CardId::RecklessDash.upgraded_def().description(),
        "Draw 3. Discard 2 cards at random. Exhaust."
    );
    assert_eq!(CardId::RecklessDash.def().cost, 1);
    assert_eq!(CardId::RecklessDash.upgraded_def().cost, 0);
    // Upgrades that drop Exhaust.
    assert!(!CardId::Siphon.upgraded_def().exhaust);
    assert!(!CardId::SliverStorm.upgraded_def().exhaust);
    assert!(!CardId::Pyre.upgraded_def().exhaust);
}

#[test]
fn only_cards_that_add_cards_report_created_ones() {
    assert_eq!(CardId::Cut.def().created_cards(), vec![]);
    let storm = CardId::SliverStorm.def().created_cards();
    assert_eq!(storm.len(), 1);
    assert_eq!(storm[0].0, CardId::Sliver);
}

#[test]
fn card_refs_resolve_to_the_right_def() {
    assert!(!CardRef::new(CardId::Cut).def().upgraded);
    assert!(CardRef::upgraded(CardId::Cut).def().upgraded);
    assert_eq!(CardRef::from(CardId::Cut), CardRef::new(CardId::Cut));
    let c = Card {
        uid: 1,
        id: CardId::Cut,
        upgraded: true,
    };
    assert_eq!(c.def(), CardId::Cut.upgraded_def());
    assert_eq!(c.card_ref(), CardRef::upgraded(CardId::Cut));
}

#[test]
fn card_text_marks_its_keywords() {
    let segs = CardId::Sting.def().segments(&Statuses::default(), None);
    assert!(segs.contains(&Segment::Keyword(Keyword::Weak, "Weak".to_string())));
    assert_eq!(CardId::Sting.def().keywords(), vec![Keyword::Weak]);
    assert_eq!(
        CardId::Slink.def().keywords(),
        vec![Keyword::Block, Keyword::Retain]
    );
    // Powers always explain what a Power is.
    assert_eq!(CardId::Miasma.def().keywords()[0], Keyword::Power);
    assert!(CardId::Miasma.def().keywords().contains(&Keyword::Poison));
    // Plain text is unchanged by the marking.
    assert_eq!(CardId::Cut.def().description(), "Deal 6 damage.");
}

#[test]
fn every_keyword_in_card_text_can_be_explained() {
    for id in CardId::ALL {
        for up in [false, true] {
            for k in id.def_for(up).keywords() {
                assert!(!k.explain().is_empty(), "{id:?} {k:?}");
            }
        }
    }
    // And the common ones really do show up somewhere.
    let seen: std::collections::HashSet<Keyword> = CardId::ALL
        .iter()
        .flat_map(|c| c.def().keywords())
        .collect();
    for k in [
        Keyword::Weak,
        Keyword::Vulnerable,
        Keyword::Poison,
        Keyword::Block,
        Keyword::Exhaust,
        Keyword::Retain,
        Keyword::Ethereal,
        Keyword::Innate,
        Keyword::Discard,
        Keyword::Energy,
        Keyword::Dexterity,
        Keyword::Eternal,
        Keyword::Power,
    ] {
        assert!(seen.contains(&k), "{k:?} appears on no card");
    }
}

#[test]
fn card_names_are_unique() {
    let mut names = std::collections::HashSet::new();
    for id in CardId::ALL {
        assert!(names.insert(id.def().name), "{id:?}");
    }
}

#[test]
fn discard_is_always_last_effect() {
    for id in CardId::ALL {
        let effects = id.def().effects;
        for (i, e) in effects.iter().enumerate() {
            if matches!(e, Effect::Discard(_)) {
                assert_eq!(i, effects.len() - 1, "{id:?}");
            }
        }
    }
}

#[test]
fn discard_triggers_never_need_a_choice_or_a_target() {
    for id in CardId::ALL {
        for e in id.def().on_discard {
            assert!(
                matches!(
                    e,
                    Effect::Draw(_)
                        | Effect::Energy(_)
                        | Effect::Block(_)
                        | Effect::ApplySelf { .. }
                ),
                "{id:?}: {e:?}"
            );
        }
    }
}

#[test]
fn a_card_targets_enemies_exactly_when_it_affects_them() {
    for id in CardId::ALL {
        let def = id.def();
        assert_eq!(
            def.needs_enemies(),
            def.target != CardTarget::None,
            "{id:?}: target {:?} vs effects {:?}",
            def.target,
            def.effects
        );
    }
}

#[test]
fn powers_apply_power_statuses_and_nothing_else_is_a_power() {
    for id in CardId::ALL {
        let def = id.def();
        let applies_power = def
            .effects
            .iter()
            .any(|e| matches!(e, Effect::ApplySelf { status, .. } if status.is_power()));
        if applies_power {
            assert_eq!(def.kind, CardKind::Power, "{id:?}");
        }
        if def.kind == CardKind::Power {
            assert_eq!(def.target, CardTarget::None, "{id:?}");
            assert!(!def.exhaust, "powers leave play on their own: {id:?}");
        }
    }
}

#[test]
fn costs_are_sane() {
    for id in CardId::ALL {
        let c = id.def().cost;
        assert!((0..=4).contains(&c), "{id:?} costs {c}");
    }
}

#[test]
fn keywords_show_in_the_text() {
    assert!(CardId::Slink.def().description().contains("Retain."));
    assert!(
        CardId::FleetingCut
            .def()
            .description()
            .contains("Ethereal.")
    );
    assert!(CardId::Ambush.def().description().contains("Innate."));
    assert!(CardId::Siphon.def().description().contains("Exhaust."));
    assert!(
        CardId::LostLullaby
            .def()
            .description()
            .contains("If discarded: Gain 1 Energy.")
    );
}

#[test]
fn new_effect_texts() {
    assert_eq!(
        CardId::Curdle.def().description(),
        "Double the target's Poison. Exhaust."
    );
    assert_eq!(
        CardId::Wither.def().description(),
        "Deal damage equal to 2x the target's Poison. Exhaust."
    );
    assert_eq!(
        CardId::SliverStorm.def().description(),
        "Add 3 Slivers to your hand. Exhaust."
    );
    assert_eq!(
        CardId::RecklessDash.def().description(),
        "Draw 3. Discard 2 cards at random. Exhaust."
    );
    assert_eq!(
        CardId::NeedleStorm.def().description(),
        "Deal 3 damage 2 times to ALL enemies."
    );
    assert_eq!(
        CardId::HauntingGaze.def().description(),
        "Apply 1 Weak and 1 Vulnerable to ALL enemies."
    );
    assert_eq!(
        CardId::HauntingGaze.upgraded_def().description(),
        "Apply 2 Weak and 2 Vulnerable to ALL enemies."
    );
}

#[test]
fn power_texts_say_what_the_power_does() {
    assert_eq!(
        CardId::Miasma.def().description(),
        "Turn start: 1 Poison to ALL enemies."
    );
    assert_eq!(
        CardId::DuskCloak.def().description(),
        "Turn end: gain 3 Block."
    );
    assert_eq!(
        CardId::Fangs.def().description(),
        "Unblocked hits apply 1 Poison."
    );
    assert_eq!(
        CardId::Grudge.def().description(),
        "On discard: 3 damage to ALL enemies."
    );
    assert_eq!(CardId::SwiftShadow.def().description(), "Gain 2 Dexterity.");
}

#[test]
fn descriptions_are_tidy_and_not_too_long_for_a_card() {
    for id in CardId::ALL {
        let d = id.def().description();
        assert!(!d.is_empty(), "{id:?}");
        assert!(!d.contains("  "), "{id:?}: {d:?}");
        assert!(!d.ends_with(' '), "{id:?}: {d:?}");
        assert!(
            d.chars().count() <= 70,
            "{id:?} text too long to fit a card: {d:?}"
        );
    }
}

fn numbers(segs: &[Segment]) -> Vec<(i32, i32)> {
    segs.iter()
        .filter_map(|s| match s {
            Segment::Number { shown, base } => Some((*shown, *base)),
            _ => None,
        })
        .collect()
}

#[test]
fn all_enemy_cards_say_so() {
    assert_eq!(
        CardId::Gale.def().description(),
        "Deal 4 damage to ALL enemies."
    );
    // Single-target and self cards don't.
    assert!(!CardId::Cut.def().description().contains("ALL"));
    assert!(!CardId::Shroud.def().description().contains("ALL"));
    // Every area card says so somewhere.
    for id in CardId::ALL {
        let def = id.def();
        if def.target == CardTarget::AllEnemies {
            assert!(def.description().contains("ALL enemies"), "{id:?}");
        }
    }
}

#[test]
fn strength_raises_and_weak_lowers_the_shown_damage() {
    let cut = CardId::Cut.def();
    let mut strong = Statuses::default();
    strong.add(Status::Strength, 3);
    assert_eq!(numbers(&cut.segments(&strong, None)), vec![(9, 6)]);
    let mut weak = Statuses::default();
    weak.add(Status::Weak, 1);
    assert_eq!(numbers(&cut.segments(&weak, None)), vec![(4, 6)]);
    assert_eq!(
        numbers(&cut.segments(&Statuses::default(), None)),
        vec![(6, 6)]
    );
}

#[test]
fn a_vulnerable_target_raises_the_shown_damage() {
    let cut = CardId::Cut.def();
    let mut vuln = Statuses::default();
    vuln.add(Status::Vulnerable, 1);
    let me = Statuses::default();
    assert_eq!(numbers(&cut.segments(&me, Some(&vuln))), vec![(9, 6)]);
    // Without a target in mind, vulnerability isn't known.
    assert_eq!(numbers(&cut.segments(&me, None)), vec![(6, 6)]);
}

#[test]
fn dexterity_and_frail_change_the_shown_block() {
    let shroud = CardId::Shroud.def();
    let mut dex = Statuses::default();
    dex.add(Status::Dexterity, 2);
    assert_eq!(numbers(&shroud.segments(&dex, None)), vec![(7, 5)]);
    let mut frail = Statuses::default();
    frail.add(Status::Frail, 1);
    assert_eq!(numbers(&shroud.segments(&frail, None)), vec![(3, 5)]);
}

#[test]
fn segments_and_description_agree() {
    for id in CardId::ALL {
        let def = id.def();
        let from_segments: String = def
            .segments(&Statuses::default(), None)
            .iter()
            .map(|s| match s {
                Segment::Text(t) | Segment::Keyword(_, t) => t.clone(),
                Segment::Number { shown, .. } => shown.to_string(),
            })
            .collect();
        assert_eq!(from_segments, def.description(), "{id:?}");
    }
}

#[test]
fn only_damage_and_block_numbers_are_adjustable() {
    for id in CardId::ALL {
        let def = id.def();
        let expected = def
            .effects
            .iter()
            .chain(def.on_discard.iter())
            .filter(|e| {
                matches!(
                    e,
                    Effect::Damage { .. } | Effect::MushAttack { .. } | Effect::Block(_)
                )
            })
            .count();
        assert_eq!(
            numbers(&def.segments(&Statuses::default(), None)).len(),
            expected,
            "{id:?}"
        );
    }
}

#[test]
fn damage_preview() {
    let cut = CardId::Cut.def();
    let me = Statuses::default();
    let mut vuln = Statuses::default();
    vuln.add(Status::Vulnerable, 1);
    assert_eq!(cut.damage_preview(&me, &vuln), Some((9, 6, 1)));
    assert_eq!(
        CardId::Flurry.def().damage_preview(&me, &vuln),
        Some((4, 3, 3))
    );
    assert_eq!(CardId::Shroud.def().damage_preview(&me, &vuln), None);
}

#[test]
fn an_attacks_preview_counts_the_power_it_will_spend() {
    let mut me = Statuses::default();
    me.add(Status::Power, 4);
    let target = Statuses::default();
    // Every hit of an Attack gets the Power (Whetstone Chip), and the printed number does not.
    assert_eq!(
        CardId::Cut.def().damage_preview(&me, &target),
        Some((10, 6, 1))
    );
    assert_eq!(
        CardId::Flurry.def().damage_preview(&me, &target),
        Some((7, 3, 3))
    );
    // A Skill is not an Attack: it would not spend the Power, and it has no damage to show.
    assert_eq!(CardId::Shroud.def().damage_preview(&me, &target), None);
}

#[test]
fn wither_previews_twice_the_targets_poison() {
    let wither = CardId::Wither.def();
    let me = Statuses::default();
    let mut target = Statuses::default();
    target.add(Status::Poison, 6);
    assert_eq!(wither.damage_preview(&me, &target), Some((12, 12, 1)));
    target.add(Status::Vulnerable, 1);
    assert_eq!(wither.damage_preview(&me, &target), Some((18, 12, 1)));
    // Nothing to detonate: zero.
    assert_eq!(
        wither.damage_preview(&me, &Statuses::default()),
        Some((0, 0, 1))
    );
}

#[test]
fn descriptions() {
    assert_eq!(CardId::Cut.def().description(), "Deal 6 damage.");
    assert_eq!(CardId::Flurry.def().description(), "Deal 3 damage 3 times.");
    assert_eq!(CardId::Siphon.def().description(), "Draw 2. Exhaust.");
    assert_eq!(
        CardId::Sting.def().description(),
        "Deal 3 damage. Apply 1 Weak."
    );
}

#[test]
fn every_custom_effect_has_its_own_name() {
    let mut seen: Vec<&Custom> = Vec::new();
    for id in CardId::ALL {
        for def in [id.def(), id.upgraded_def()] {
            for effect in &def.effects {
                if let Effect::Custom(custom, _) = effect
                    && !seen.iter().any(|c| std::ptr::eq(*c, *custom))
                {
                    assert!(
                        seen.iter().all(|c| c.name != custom.name),
                        "two customs are both called {}",
                        custom.name
                    );
                    seen.push(custom);
                }
            }
        }
    }
    assert!(!seen.is_empty());
}

/// How many variants the enum has besides the test-only probes. Update with `ordinal`.
const VARIANT_COUNT: usize = 110;

/// Position of `id` among the real variants. The match is exhaustive, so the compiler
/// asks for an arm when a variant is added; add it to `ALL` too.
fn ordinal(id: CardId) -> Option<usize> {
    match id {
        CardId::Cut => Some(0),
        CardId::Shroud => Some(1),
        CardId::Fade => Some(2),
        CardId::Sting => Some(3),
        CardId::VenomKiss => Some(4),
        CardId::Flurry => Some(5),
        CardId::Gale => Some(6),
        CardId::Siphon => Some(7),
        CardId::CreepingRot => Some(8),
        CardId::FesteringCut => Some(9),
        CardId::Curdle => Some(10),
        CardId::Wither => Some(11),
        CardId::PlagueCloud => Some(12),
        CardId::Miasma => Some(13),
        CardId::Fangs => Some(14),
        CardId::Skitter => Some(15),
        CardId::NeedleStorm => Some(16),
        CardId::SliverStorm => Some(17),
        CardId::Sliver => Some(18),
        CardId::ShuffleStep => Some(19),
        CardId::LostLullaby => Some(20),
        CardId::DeepSleep => Some(21),
        CardId::RecklessDash => Some(22),
        CardId::Grudge => Some(23),
        CardId::DuskCloak => Some(24),
        CardId::Slink => Some(25),
        CardId::Slipstream => Some(26),
        CardId::SwiftShadow => Some(27),
        CardId::HauntingGaze => Some(28),
        CardId::ColdRush => Some(29),
        CardId::Ambush => Some(30),
        CardId::FleetingCut => Some(31),
        CardId::Burn => Some(32),
        CardId::Doubt => Some(33),
        CardId::Ache => Some(34),
        CardId::Haze => Some(35),
        CardId::Gnaw => Some(36),
        CardId::Torpor => Some(37),
        CardId::Brand => Some(38),
        CardId::Singe => Some(39),
        CardId::Shutter => Some(40),
        CardId::Kindling => Some(41),
        CardId::Flare => Some(42),
        CardId::Flicker => Some(43),
        CardId::TrimTheWick => Some(44),
        CardId::BankTheCoals => Some(45),
        CardId::CinderPass => Some(46),
        CardId::Stoke => Some(47),
        CardId::LanternSwing => Some(48),
        CardId::Rekindle => Some(49),
        CardId::LampOil => Some(50),
        CardId::Guttering => Some(51),
        CardId::EmberRain => Some(52),
        CardId::Pyre => Some(53),
        CardId::ColdFurnace => Some(54),
        CardId::SparkDance => Some(55),
        CardId::Wildfire => Some(56),
        CardId::FanTheFlame => Some(57),
        CardId::WickTrimmer => Some(58),
        CardId::BurnBright => Some(59),
        CardId::TheLongNight => Some(60),
        CardId::FinalWick => Some(61),
        CardId::OpenTheFlue => Some(62),
        CardId::Chandelier => Some(63),
        CardId::Stem => Some(64),
        CardId::Cap => Some(65),
        CardId::SeedBed => Some(66),
        CardId::SporeShot => Some(67),
        CardId::MushJab => Some(68),
        CardId::BarkTea => Some(69),
        CardId::Mulch => Some(70),
        CardId::GillVolley => Some(71),
        CardId::Puffball => Some(72),
        CardId::RainJar => Some(73),
        CardId::Understory => Some(74),
        CardId::CompostDart => Some(75),
        CardId::RootStitch => Some(76),
        CardId::CrookedStem => Some(77),
        CardId::Sporeglass => Some(78),
        CardId::RootCellar => Some(79),
        CardId::Nightcap => Some(80),
        CardId::Capstone => Some(81),
        CardId::FairyRing => Some(82),
        CardId::MushroomMilk => Some(83),
        CardId::RotSling => Some(84),
        CardId::HedgeOfGills => Some(85),
        CardId::DeepRoots => Some(86),
        CardId::NeedleRot => Some(87),
        CardId::Pustule => Some(88),
        CardId::MossShield => Some(89),
        CardId::GiantParasol => Some(90),
        CardId::BlackMorel => Some(91),
        CardId::RingOfRot => Some(92),
        CardId::LastSpore => Some(93),
        CardId::BrambleVeil => Some(94),
        CardId::BriarHide => Some(95),
        CardId::BarbedWick => Some(96),
        CardId::NettleCap => Some(97),
        CardId::AcornSeedBed => Some(98),
        CardId::BloodPrice => Some(99),
        CardId::Temper => Some(100),
        CardId::BorrowedHand => Some(101),
        CardId::EtchingNeedle => Some(102),
        CardId::HiredKnife => Some(103),
        CardId::Censer => Some(104),
        CardId::SecondBreath => Some(105),
        CardId::LastStand => Some(106),
        CardId::EchoChamber => Some(107),
        CardId::StillWater => Some(108),
        CardId::StolenHour => Some(109),
        CardId::ProbeEnergyNext
        | CardId::ProbeHeavy
        | CardId::ProbeCutRandom
        | CardId::ProbeCutHand
        | CardId::ProbeCutNext
        | CardId::ProbeFree
        | CardId::ProbeX
        | CardId::ProbeXFlat
        | CardId::ProbeXExhaust
        | CardId::ProbePin => None,
    }
}

#[test]
fn every_variant_is_in_all_once() {
    assert_eq!(
        CardId::ALL.len(),
        VARIANT_COUNT,
        "ALL and the variants differ in number"
    );
    let mut seen: Vec<usize> = CardId::ALL
        .iter()
        .map(|id| ordinal(*id).unwrap_or_else(|| panic!("{id:?} is a test-only variant in ALL")))
        .collect();
    seen.sort_unstable();
    assert_eq!(
        seen,
        (0..VARIANT_COUNT).collect::<Vec<_>>(),
        "a variant is missing or doubled in ALL"
    );
}

#[test]
fn reward_pool_is_in_all_once() {
    for (i, id) in CardId::REWARD_POOL.iter().enumerate() {
        assert!(CardId::ALL.contains(id), "{id:?} is not in ALL");
        assert!(
            !CardId::REWARD_POOL[..i].contains(id),
            "{id:?} is listed twice"
        );
    }
}

#[test]
fn gray_is_in_all_once() {
    for (i, id) in CardId::GRAY.iter().enumerate() {
        assert!(CardId::ALL.contains(id), "{id:?} is not in ALL");
        assert!(!CardId::GRAY[..i].contains(id), "{id:?} is listed twice");
    }
}
