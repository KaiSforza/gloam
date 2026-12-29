//! Expected strings are lines of the golden transcripts (`crates/harness/tests/golden`).

use super::*;
use crate::command::Command;
use gloam_core::character::Character;
use gloam_core::relic::RelicId;
use gloam_core::seed::Seed;

/// The golden "witch" game's run: seed 4NP5-QR6S, after taking the first boon.
fn witch_run() -> Run {
    let mut run = Run::with_character("4NP5-QR6S".parse::<Seed>().unwrap(), Character::Witch);
    run.choose_boon(0).unwrap();
    run
}

fn witch_fight() -> (Run, Combat) {
    let mut run = witch_run();
    let first = run.available_nodes()[0];
    run.enter_node(first).unwrap();
    let (combat, _, _) = run.start_room_combat().unwrap();
    (run, combat)
}

const NO_INCENSE: [Option<IncenseId>; SLOTS] = [None; SLOTS];

#[test]
fn header_names_screen_seed_hp_and_gold() {
    let run = Run::with_character("4NP5-QR6S".parse::<Seed>().unwrap(), Character::Witch);
    assert_eq!(
        header("Ancient", &run, None, &NO_INCENSE),
        "== Ancient  The Witch · seed 4NP5-QR6S · act 1 · HP 64/64 · 99 gold · 12 cards · relics: Tin Terrarium · incense: [- | - | -]"
    );
}

#[test]
fn header_uses_the_fights_hp_and_floor() {
    let (run, _) = witch_fight();
    let h = header("Combat", &run, Some(60), &NO_INCENSE);
    assert!(h.starts_with("== Combat  The Witch · seed 4NP5-QR6S · act 1 floor 1 · HP 60/64"));
    assert!(header("Combat", &run, Some(-4), &NO_INCENSE).contains("HP 0/64"));
}

#[test]
fn header_drops_gold_in_quick_play() {
    let run = Run::with_mode(
        "4NP5-QR6S".parse::<Seed>().unwrap(),
        Character::Witch,
        RunMode::Quick,
    );
    assert!(!header("Map", &run, None, &NO_INCENSE).contains("gold"));
}

#[test]
fn header_names_held_incense() {
    let run = witch_run();
    let held = [None, Some(IncenseId::Needle), None];
    assert!(header("Combat", &run, None, &held).ends_with("incense: [- | Needle Incense | -]"));
}

#[test]
fn map_choices_lists_the_first_floor() {
    let run = witch_run();
    assert_eq!(
        map_choices(&run, &run.available_nodes()),
        vec![
            "Choose where to go next:",
            " 1. Fight  (floor 1)  leads to: Fight",
            " 2. Fight  (floor 1)  leads to: Fight",
            " 3. Fight  (floor 1)  leads to: Fight",
            " 4. Fight  (floor 1)  leads to: Event",
            " 5. Fight  (floor 1)  leads to: Event",
            "Do: node N, map, deck",
        ]
    );
}

#[test]
fn map_text_marks_where_you_can_go() {
    let run = witch_run();
    let text = map_text(&run, &run.available_nodes());
    let rows: Vec<&str> = text.lines().collect();
    assert!(rows[rows.len() - 3].starts_with(" 1: *1Fight["));
    assert!(rows[rows.len() - 3].contains(" | *2Fight["));
    assert!(rows[rows.len() - 2].starts_with("boss: Boss["));
    assert_eq!(
        rows[rows.len() - 1],
        "([c] column, ->c the columns it leads to on the next floor; @ you, *N you can go: `node N`, + visited)"
    );
}

#[test]
fn incense_text_numbers_the_slots() {
    assert_eq!(
        incense_text(&[Some(IncenseId::Needle), None, None]),
        "Incense:\n 1. Needle Incense: Throw: deal 20 damage to an enemy.\n 2. (empty)\n 3. (empty)"
    );
}

#[test]
fn numbers_are_one_based() {
    assert_eq!(numbers(&[0, 2]), "1, 3");
    assert_eq!(numbers(&[]), "");
}

#[test]
fn kind_words() {
    assert_eq!(kind_word(CardKind::Attack), "attack");
    assert_eq!(kind_word(CardKind::Skill), "skill");
    assert_eq!(kind_word(CardKind::Power), "power");
}

#[test]
fn card_line_reads_name_cost_kind_text() {
    let (run, _) = witch_fight();
    let stem = run.deck.iter().find(|c| c.def().name == "Stem").unwrap();
    assert_eq!(card_line(stem), "Stem [1] attack: Deal 6 damage.");
}

#[test]
fn statuses_text_counts_and_brackets() {
    let (_, mut c) = witch_fight();
    assert_eq!(statuses_text(&c.player.statuses), "  [Dexterity 1]");
    c.player.statuses.add(Status::Weak, 1);
    assert_eq!(statuses_text(&c.player.statuses), "  [Dexterity 1, Weak 1]");
}

#[test]
fn enemy_text_gives_hp_and_intent() {
    let (_, c) = witch_fight();
    assert_eq!(
        enemy_text(&c, 0, &c.enemies[0]),
        " 1. Bog Wisp A  HP 8/8  next: Flicker · blocks 6"
    );
}

#[test]
fn combat_text_matches_the_golden_opening() {
    let (_, c) = witch_fight();
    let lines = combat_text(&c, "Wisp Swarm", |i| {
        c.def_of(&c.hand[i]).segments(&c.player.statuses, None)
    });
    let text = lines.join("\n");
    assert_eq!(
        text,
        "Wisp Swarm (turn 1)
You: HP 64/64  Block 0  Energy 3  [Dexterity 1]
Mush: HP 5/5
Enemies:
 1. Bog Wisp A  HP 8/8  next: Flicker · blocks 6
 2. Bog Wisp B  HP 8/8  next: Flicker · blocks 6
 3. Bog Wisp C  HP 8/8  next: Flicker · blocks 6
Hand:
 1. Stem [1] attack: Deal 6 damage.  [damage vs 1: 6, 2: 6, 3: 6]  (target)
 2. Cap [1] skill: Gain 7 Block.
 3. Stem [1] attack: Deal 6 damage.  [damage vs 1: 6, 2: 6, 3: 6]  (target)
 4. Cap [1] skill: Gain 7 Block.
 5. Cap [1] skill: Gain 7 Block.
Piles: draw 7, discard 0, exhausted 0
Do: play H [T], end"
    );
}

#[test]
fn entry_line_prices_and_reasons() {
    let relic = RelicId::WhetstoneChip;
    let preview = format!("      {}: {}", relic.name(), relic.description());
    let facts = |price, enabled, why_not| {
        let mut e = Entry::new(Command::Leave, "Whetstone Chip", "Hit harder.")
            .previews(vec![Preview::Relic(relic)])
            .enabled(enabled);
        e.price = price;
        e.why_not = why_not;
        e
    };
    assert_eq!(
        entry_line(6, &facts(Some(170), false, None), 123, &|_| '?'),
        vec![
            " 7. Whetstone Chip  [170 gold] — Hit harder.  (can't: costs 170, you have 123)",
            preview.as_str(),
        ]
    );
    assert_eq!(
        entry_line(0, &facts(None, false, None), 0, &|_| '?')[0],
        " 1. Whetstone Chip — Hit harder.  (can't: not available now)"
    );
    assert_eq!(
        entry_line(0, &facts(None, false, Some("too tired")), 0, &|_| '?')[0],
        " 1. Whetstone Chip — Hit harder.  (can't: too tired)"
    );
    assert_eq!(
        entry_line(0, &facts(None, true, None), 0, &|_| '?')[0],
        " 1. Whetstone Chip — Hit harder."
    );
}

#[test]
fn entry_line_puts_the_icon_the_front_end_draws_before_the_title() {
    let e = Entry::new(Command::RewardRelic, "Relic: Whetstone Chip", "")
        .icon(IconKind::Relic(RelicId::WhetstoneChip));
    let draw = |k: IconKind| match k {
        IconKind::Relic(_) => 'R',
        IconKind::Incense(_) => 'I',
        IconKind::Gold => 'G',
        _ => '?',
    };
    assert_eq!(
        entry_line(0, &e, 0, &draw)[0],
        " 1. R Relic: Whetstone Chip"
    );
    let gold = Entry::new(Command::Gold, "15 gold", "").icon(IconKind::Gold);
    assert_eq!(entry_line(0, &gold, 0, &draw)[0], " 1. G 15 gold");
}

#[test]
fn menu_hints() {
    assert_eq!(
        pick_card_hint(PickKind::Upgrade),
        "Choose a card (Upgrade); it shows what it becomes first, choose again to confirm."
    );
    // Only an upgrade asks twice: the other picks, and the shop's removal, are done at once.
    for hint in [
        pick_card_hint(PickKind::Remove),
        pick_card_hint(PickKind::Transform),
        SHOP_REMOVAL_HINT.to_string(),
    ] {
        assert!(
            hint.contains("one choose") && !hint.contains("again"),
            "{hint}"
        );
    }
    assert_eq!(MENU_DO, "Do: choose N, deck, relics");
}
