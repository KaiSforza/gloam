use super::*;
use crate::cards::{kind_label, rarity_label};
use gloam_core::card::{CardId, CardKind, CardRarity, CardRef, haunter_starter_deck};
use gloam_core::enemy::EnemyKind;
use gloam_core::seed::Seed;

fn fight(enemies: &[EnemyKind]) -> Combat {
    Combat::new(
        Seed::from_bits(1),
        0,
        &haunter_starter_deck(),
        70,
        70,
        enemies,
    )
}

fn text_of(lines: &[Line]) -> String {
    lines.iter().map(Line::text).collect::<Vec<_>>().join("\n")
}

fn no_glyphs(_: Status) -> String {
    "*".to_string()
}

const LEECH: EnemyKind = EnemyKind::MireLeech;

#[test]
fn run_errors_read_as_sentences() {
    assert_eq!(run_error_text(RunError::NotEnoughGold), "Not enough gold.");
    assert_eq!(
        run_error_text(RunError::BoonPending),
        "Choose a boon first."
    );
    assert_eq!(
        run_error_text(RunError::IncenseFull),
        "Your incense is full: discard one first."
    );
}

#[test]
fn action_errors_read_as_sentences() {
    assert_eq!(
        action_error_text(ActionError::NotEnoughEnergy),
        "Not enough energy."
    );
    assert_eq!(
        action_error_text(ActionError::NeedsTarget),
        "Choose a target."
    );
    assert_eq!(
        action_error_text(ActionError::NoMush),
        "Mush has to be out for that."
    );
}

#[test]
fn labels_disambiguate_duplicates() {
    let c = fight(&[LEECH, EnemyKind::BogWisp, LEECH]);
    assert_eq!(enemy_label(&c, 0), "Mire Leech A");
    assert_eq!(enemy_label(&c, 1), "Bog Wisp");
    assert_eq!(enemy_label(&c, 2), "Mire Leech B");
    assert_eq!(label_in(&[LEECH], 0), "Mire Leech");
    assert_eq!(label_in(&[LEECH, LEECH], 1), "Mire Leech B");
}

#[test]
fn events_are_described_with_who_they_happened_to() {
    let kinds = [LEECH, EnemyKind::BogWisp];
    let line = |e: Event| describe(&kinds, &e);
    assert_eq!(
        line(Event::TurnStarted { turn: 2 }).unwrap(),
        "-- Turn 2 --"
    );
    assert_eq!(
        line(Event::Damage {
            target: Combatant::Player,
            amount: 6,
            blocked: 2,
            hp_loss: 4,
            hp_left: 66,
        })
        .unwrap(),
        "You take 4 damage (2 blocked)."
    );
    assert_eq!(
        line(Event::Damage {
            target: Combatant::Enemy(1),
            amount: 6,
            blocked: 0,
            hp_loss: 6,
            hp_left: 10,
        })
        .unwrap(),
        "Bog Wisp takes 6 damage."
    );
    assert_eq!(
        line(Event::BlockGained {
            who: Combatant::Player,
            amount: 5
        })
        .unwrap(),
        "You gain 5 Block."
    );
    assert_eq!(
        line(Event::EnemyDied { enemy: 0 }).unwrap(),
        "Mire Leech dies."
    );
    assert_eq!(line(Event::Victory).unwrap(), "Victory!");
    assert!(line(Event::EnergyChanged { energy: 1 }).is_none());
}

#[test]
fn strength_words_split_at_three() {
    assert_eq!(strength_word(1), "weak");
    assert_eq!(strength_word(2), "weak");
    assert_eq!(strength_word(3), "strong");
    assert_eq!(strength_word(9), "strong");
}

#[test]
fn every_enemy_intent_is_a_sentence() {
    for kind in [LEECH, EnemyKind::BogWisp, EnemyKind::Mortsafe] {
        let c = fight(&[kind]);
        let s = intent_sentence(&c, 0, c.enemies[0].intent);
        assert!(s.starts_with("Intends to ") && s.ends_with('.'), "{s}");
    }
}

#[test]
fn intent_sentences_name_damage_and_join_parts() {
    let c = fight(&[LEECH]);
    let s = intent_sentence(&c, 0, c.enemies[0].intent);
    assert!(
        s.contains("damage") || s.contains("block") || s.contains("buff"),
        "{s}"
    );
}

#[test]
fn status_text_is_what_the_status_says() {
    assert_eq!(status_text(Status::Weak, 2), Status::Weak.describe(2));
}

#[test]
fn kinds_and_rarities_have_names() {
    assert_eq!(kind_label(CardKind::Attack), "Attack");
    assert_eq!(kind_label(CardKind::StatusCard), "Status");
    assert_eq!(kind_label(CardKind::Curse), "Curse");
    assert_eq!(rarity_label(CardRarity::Uncommon), "Uncommon");
}

#[test]
fn the_cost_badge_says_x_dash_or_the_cost_now() {
    let mut x = CardId::Cut.def();
    x.x_cost = true;
    assert_eq!(badge_text(&x, None), "X");
    assert_eq!(badge_text(&x, Some(0)), "X", "cuts don't touch X");
    assert_eq!(badge_text(&CardId::Burn.def(), None), "-");
    assert_eq!(badge_text(&CardId::Cut.def(), None), "1");
    assert_eq!(badge_text(&CardId::Cut.def(), Some(0)), "0");
}

#[test]
fn energy_tooltip_says_what_energy_is_and_the_turn_amount() {
    let t = text_of(&energy_tooltip(&fight(&[LEECH])));
    assert!(t.contains("at the start of each turn"), "{t}");
    assert!(t.contains("You start each turn with 3."), "{t}");
}

#[test]
fn pile_tooltips_name_what_they_hold() {
    let draw = text_of(&pile_tooltip(PileKind::Draw, 12));
    assert!(
        draw.contains("12 cards") && draw.contains("shuffled"),
        "{draw}"
    );
    let discard = text_of(&pile_tooltip(PileKind::Discard, 1));
    assert!(
        discard.contains("1 card\n") && discard.contains("played"),
        "{discard}"
    );
    let exhaust = text_of(&pile_tooltip(PileKind::Exhaust, 2));
    assert!(exhaust.contains("rest of the fight"), "{exhaust}");
}

#[test]
fn the_end_turn_tooltip_names_the_turn() {
    let t = text_of(&end_turn_tooltip(&fight(&[LEECH])));
    assert!(t.contains("Turn 1") && t.contains("Ends your turn"), "{t}");
}

#[test]
fn card_tooltips_explain_keywords_and_the_upgrade() {
    let t = text_of(&card_tooltip(CardRef::new(CardId::Sting)));
    assert!(
        t.contains("Upgrade:") && t.contains("25% less attack damage"),
        "{t}"
    );
    let t = text_of(&card_tooltip(CardRef::upgraded(CardId::Sting)));
    assert!(t.contains("Upgraded") && !t.contains("Upgrade:"), "{t}");
    let t = text_of(&card_tooltip(CardRef::new(CardId::Curdle)));
    assert!(t.contains("Costs 1 instead of 2"), "{t}");
}

#[test]
fn keywords_are_toned_and_the_rest_is_plain() {
    let spans = keyworded("Apply 2 Weak.");
    let weak = spans.iter().find(|s| s.text == "Weak").unwrap();
    assert_eq!((weak.tone, weak.bold), (Tone::Keyword, true));
    assert!(spans.iter().any(|s| s.tone == Tone::Text && !s.bold));
}

#[test]
fn creature_tooltips_show_numbers_and_the_glyph_of_each_status() {
    let mut c = fight(&[LEECH]);
    c.player.statuses.add(Status::Weak, 2);
    let t = player_tooltip(&c, &no_glyphs);
    assert_eq!(t[0].text(), "HP 70/70");
    assert!(text_of(&t).contains("* Weak 2"), "{}", text_of(&t));
    let t = text_of(&player_tooltip(&fight(&[LEECH]), &no_glyphs));
    assert!(t.contains("No buffs or debuffs."), "{t}");
    let e = enemy_tooltip(&c, 0, &no_glyphs);
    assert!(e[0].text().starts_with("HP "), "{}", e[0].text());
    assert!(text_of(&e).contains("Intends to"), "{}", text_of(&e));
}

#[test]
fn a_debuff_title_is_bad_and_a_buff_title_good() {
    let mut c = fight(&[LEECH]);
    c.player.statuses.add(Status::Weak, 2);
    c.player.statuses.add(Status::Strength, 2);
    let t = player_tooltip(&c, &no_glyphs);
    let tone_of = |name: &str| {
        t.iter()
            .find(|l| l.text().contains(name))
            .map(|l| l.spans[0].tone)
    };
    assert_eq!(tone_of("Weak"), Some(Tone::Bad));
    assert_eq!(tone_of("Strength"), Some(Tone::Good));
}

#[test]
fn relic_tooltips_say_the_rarity_and_color_the_price() {
    use gloam_core::relic::RelicId;
    let t = relic_tooltip(RelicId::LuckyFolio);
    assert!(t[0].text().ends_with(" relic"), "{}", t[0].text());
    assert_eq!(t[1].text(), RelicId::LuckyFolio.description());
    // Every relic's text keeps all of its words, price or not, and a price is toned bad.
    for relic in RelicId::ALL {
        let line = relic_text(relic);
        assert_eq!(line.text(), relic.description(), "{relic:?}");
        let priced = line.spans.iter().any(|s| s.tone == Tone::Bad);
        assert_eq!(priced, relic.split_description().1.is_some(), "{relic:?}");
    }
}

#[test]
fn debt_lines_say_where_the_gold_came_from() {
    let paid = |from_reward, from_purse, forgiven| {
        debt_paid_line(&DebtPaid {
            from_reward,
            from_purse,
            forgiven,
        })
    };
    assert_eq!(paid(12, 0, 0), "Debt paid: 12 from the spoils.");
    assert_eq!(
        paid(12, 5, 0),
        "Debt paid: 12 from the spoils, 5 from your purse."
    );
    assert_eq!(paid(0, 5, 3), "Debt paid: 5 from your purse. 3 forgiven.");
    assert_eq!(paid(0, 0, 8), "Debt paid: nothing to take. 8 forgiven.");
    assert_eq!(debt_due_line(12), "The debt of 12 gold comes due.");
    for s in [
        paid(1, 2, 3),
        debt_due_line(4),
        Status::Debt.explain().to_string(),
    ] {
        assert!(s.is_ascii(), "{s}");
    }
}
