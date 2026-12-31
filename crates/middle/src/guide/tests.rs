use super::*;

#[test]
fn every_entry_has_a_title_and_a_body() {
    let all = entries();
    assert!(all.len() >= 15, "{}", all.len());
    for e in &all {
        assert!(!e.title.is_empty() && !e.lines.is_empty(), "{}", e.title);
    }
}

#[test]
fn the_tutorial_comes_first_and_then_the_rules() {
    let all = entries();
    let first_rule = all
        .iter()
        .position(|e| e.section == Section::Rules)
        .unwrap();
    assert!(
        all[..first_rule]
            .iter()
            .all(|e| e.section == Section::Guide)
    );
    assert!(
        all[first_rule..]
            .iter()
            .all(|e| e.section == Section::Rules)
    );
    assert_eq!(first_rule, pages().len());
}

#[test]
fn no_line_is_wider_than_the_limit_and_all_text_is_ascii() {
    for e in entries() {
        assert!(e.title.is_ascii() && e.title.len() <= WIDTH, "{}", e.title);
        for l in &e.lines {
            assert!(l.text.is_ascii(), "{}: {:?}", e.title, l.text);
            assert!(
                l.text.chars().count() <= WIDTH,
                "{}: {} wide: {:?}",
                e.title,
                l.text.chars().count(),
                l.text
            );
        }
    }
}

#[test]
fn numbers_come_from_the_core_constants() {
    let text = |title: &str| -> String {
        entries()
            .into_iter()
            .find(|e| e.title == title)
            .unwrap()
            .lines
            .into_iter()
            .map(|l| l.text)
            .collect::<Vec<_>>()
            .join(" ")
    };
    let turn = text("A turn");
    assert!(turn.contains(&format!("draw {HAND_SIZE} cards")), "{turn}");
    assert!(turn.contains(&format!("at most {MAX_HAND}")), "{turn}");
    let map = text("The map");
    assert!(map.contains(&format!("{FLOORS} floors")), "{map}");
    let goal = text("The goal");
    assert!(goal.contains(&format!("{BOSSES_TO_WIN} bosses")), "{goal}");
    assert!(goal.contains(&format!("{STARTING_HP} HP")), "{goal}");
}

#[test]
fn the_score_entry_lists_every_line_the_score_code_makes() {
    let stats = RunStats {
        rooms: 1,
        enemies: 1,
        elites: 1,
        bosses: 1,
        ..Default::default()
    };
    let lines = score_for(&stats, true, 1, 0, BOSSES_TO_WIN).lines;
    let bonuses = bonus_rules();
    for e in entries().iter().filter(|e| e.title == "Score") {
        let text: String = e
            .lines
            .iter()
            .map(|l| l.text.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        for l in &lines {
            assert!(text.contains(l.label), "{} missing from {text}", l.label);
        }
        for b in &bonuses {
            assert!(text.contains(b.label), "{} missing from {text}", b.label);
        }
    }
}

#[test]
fn every_room_kind_is_described() {
    let rooms = entries()
        .into_iter()
        .find(|e| e.title == "Room kinds")
        .unwrap();
    for kind in [
        NodeKind::Fight,
        NodeKind::Elite,
        NodeKind::Rest,
        NodeKind::Shop,
        NodeKind::Event,
        NodeKind::Treasure,
        NodeKind::Boss,
    ] {
        assert!(
            rooms.lines.iter().any(|l| l.text.contains(kind.name())),
            "{}",
            kind.name()
        );
    }
}

#[test]
fn every_character_has_a_rules_block_with_their_real_numbers() {
    let who = entries()
        .into_iter()
        .find(|e| e.title == "Characters")
        .unwrap();
    for c in Character::ALL {
        assert!(who.lines.iter().any(|l| l.heading && l.text == c.name()));
        let stats = format!("{} HP, {} Energy", c.spec().starting_hp(), c.base_energy());
        assert!(who.lines.iter().any(|l| l.text.contains(&stats)), "{stats}");
    }
}

#[test]
fn wrap_breaks_at_spaces_and_never_overflows() {
    let lines = wrap("one two three four five six seven", 10);
    assert!(lines.iter().all(|l| l.len() <= 10), "{lines:?}");
    assert_eq!(lines.join(" "), "one two three four five six seven");
    let fancy: String = [0x69, 0x74, 0x2019, 0x73, 0x20, 0x201c, 0x78, 0x201d]
        .into_iter()
        .filter_map(char::from_u32)
        .collect();
    assert_eq!(ascii(&fancy), "it's \"x\"");
}
