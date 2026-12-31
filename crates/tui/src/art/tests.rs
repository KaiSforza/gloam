use super::{
    EMBLEM_H, ICON_W, POSE_ROWS, Pose, ancient, boss_icon, card, character, character_parts,
    emblem, enemy, enemy_icon, frame, incense_icon, poses, relic_icon, status_glyph,
};
use crate::widgets::CARD_W;
use gloam_core::ancient::Ancient;
use gloam_core::card::CardId;
use gloam_core::character::Character;
use gloam_core::encounter::EncounterId;
use gloam_core::enemy::EnemyKind;
use gloam_core::incense::IncenseId;
use gloam_core::relic::RelicId;
use gloam_core::rewards::RoomKind;
use gloam_core::status::Status;

#[test]
fn every_card_has_art_that_fits_the_face() {
    for id in CardId::ALL {
        let art = card(id);
        assert!(
            art.iter().any(|l| !l.trim().is_empty()),
            "{id:?} has no art"
        );
        for line in art {
            assert!(
                line.chars().count() <= (CARD_W - 2) as usize,
                "{id:?}: {line}"
            );
        }
    }
}

/// The tables match the art the cards carried before it left the core crate.
#[test]
fn card_art_matches_the_recorded_copy() {
    let golden = include_str!("../../tests/golden/card_art.txt");
    let mut lines = golden.lines();
    let mut seen = 0;
    while let Some(name) = lines.next() {
        let id = CardId::ALL
            .into_iter()
            .find(|id| format!("{id:?}") == name)
            .unwrap_or_else(|| panic!("recorded card {name} is gone"));
        let want: Vec<String> = (0..5).map(|_| lines.next().unwrap().to_string()).collect();
        let got: Vec<String> = card(id).iter().map(|r| format!("{r:?}")).collect();
        assert_eq!(got, want, "{id:?}");
        seen += 1;
    }
    assert_eq!(seen, CardId::ALL.len(), "every card is recorded");
}

#[test]
fn every_enemy_has_art() {
    for k in EnemyKind::ALL {
        assert!(
            enemy(k).iter().any(|l| !l.trim().is_empty()),
            "{k:?} has no art"
        );
    }
}

#[test]
fn bosses_are_drawn_taller_than_seven_rows() {
    for a in Ancient::ALL {
        for b in EncounterId::bosses(a) {
            let boss = b.enemies();
            let mid = boss[boss.len() / 2];
            assert!(enemy(mid).len() > 7, "{mid:?}");
        }
    }
}

#[test]
fn only_boss_encounters_have_a_map_icon_and_the_two_of_an_act_differ() {
    for e in EncounterId::ALL {
        assert_eq!(boss_icon(e).is_some(), e.tier() == RoomKind::Boss, "{e:?}");
    }
    for a in Ancient::ALL {
        let [one, two] = EncounterId::bosses(a) else {
            panic!("{a:?} has two bosses")
        };
        assert_ne!(boss_icon(*one), boss_icon(*two), "{a:?}");
    }
}

#[test]
fn map_icons_are_one_row_of_matching_cells() {
    for k in EnemyKind::ALL {
        if let Some((cells, paint)) = enemy_icon(k) {
            assert_eq!(cells.chars().count(), ICON_W, "{k:?}");
            assert_eq!(paint.chars().count(), ICON_W, "{k:?}");
        }
    }
}

/// The tables match the art and icons the enemies carried before they left the core
/// crate.
#[test]
fn enemy_art_matches_the_recorded_copy() {
    let golden = include_str!("../../tests/golden/enemy_art.txt");
    let mut lines = golden.lines().peekable();
    let mut seen = 0;
    while let Some(name) = lines.next() {
        if let Some(rest) = name.strip_prefix("boss ") {
            let (enc, want) = rest.split_once(' ').unwrap();
            let id = EncounterId::ALL
                .into_iter()
                .find(|id| format!("{id:?}") == enc)
                .unwrap_or_else(|| panic!("recorded encounter {enc} is gone"));
            assert_eq!(format!("{:?}", boss_icon(id)), want, "{id:?}");
            continue;
        }
        let kind = EnemyKind::ALL
            .into_iter()
            .find(|k| format!("{k:?}") == name)
            .unwrap_or_else(|| panic!("recorded enemy {name} is gone"));
        let icon = lines.next().unwrap().strip_prefix("icon ").unwrap();
        assert_eq!(format!("{:?}", enemy_icon(kind)), icon, "{kind:?}");
        let n: usize = lines
            .next()
            .unwrap()
            .strip_prefix("rows ")
            .unwrap()
            .parse()
            .unwrap();
        let want: Vec<String> = (0..n).map(|_| lines.next().unwrap().to_string()).collect();
        let got: Vec<String> = enemy(kind).iter().map(|r| format!("{r:?}")).collect();
        assert_eq!(got, want, "{kind:?}");
        seen += 1;
    }
    assert_eq!(seen, EnemyKind::ALL.len(), "every enemy is recorded");
}

#[test]
fn no_two_relics_share_an_icon() {
    let mut icons = std::collections::HashSet::new();
    for id in RelicId::ALL {
        assert!(icons.insert(relic_icon(id)), "{id:?}");
    }
}

#[test]
fn no_two_incense_share_an_icon() {
    let mut icons = std::collections::HashSet::new();
    for id in IncenseId::ALL {
        assert!(icons.insert(incense_icon(id)), "{id:?} shares an icon");
    }
}

#[test]
fn no_two_statuses_share_a_glyph() {
    let mut glyphs = std::collections::HashSet::new();
    for s in Status::ALL {
        // Weak is Strength's gavel and Frail is Dexterity's shield, crossed out.
        assert!(glyphs.insert((status_glyph(s), s.broken())), "{s:?}");
    }
}

#[test]
fn icons_are_single_private_use_characters() {
    let all = RelicId::ALL
        .into_iter()
        .map(relic_icon)
        .chain(IncenseId::ALL.into_iter().map(incense_icon))
        .chain(Status::ALL.into_iter().map(status_glyph));
    for c in all {
        let private = ('\u{e000}'..='\u{f8ff}').contains(&c) || c >= '\u{f0000}';
        assert!(private, "{c:?} is not a Nerd Font glyph");
    }
}

#[test]
fn icons_match_the_recorded_copy() {
    let golden = include_str!("../../tests/golden/icons.txt");
    let (mut relics, mut incense, mut statuses) = (0, 0, 0);
    for line in golden.lines() {
        let (kind, rest) = line.split_once(' ').unwrap();
        let (name, want) = rest.split_once(' ').unwrap();
        match kind {
            "relic" => {
                let id = RelicId::ALL
                    .into_iter()
                    .find(|id| format!("{id:?}") == name)
                    .unwrap_or_else(|| panic!("recorded relic {name} is gone"));
                assert_eq!(format!("{:?}", relic_icon(id)), want, "{id:?}");
                relics += 1;
            }
            "incense" => {
                let id = IncenseId::ALL
                    .into_iter()
                    .find(|id| format!("{id:?}") == name)
                    .unwrap_or_else(|| panic!("recorded incense {name} is gone"));
                assert_eq!(format!("{:?}", incense_icon(id)), want, "{id:?}");
                incense += 1;
            }
            "status" => {
                let s = Status::ALL
                    .into_iter()
                    .find(|s| format!("{s:?}") == name)
                    .unwrap_or_else(|| panic!("recorded status {name} is gone"));
                assert_eq!(format!("{:?}", status_glyph(s)), want, "{s:?}");
                statuses += 1;
            }
            other => panic!("unknown record {other}"),
        }
    }
    assert_eq!(relics, RelicId::ALL.len(), "every relic is recorded");
    assert_eq!(incense, IncenseId::ALL.len(), "every incense is recorded");
    assert_eq!(statuses, Status::ALL.len(), "every status is recorded");
}

#[test]
fn every_ancient_has_a_big_picture() {
    for a in Ancient::ALL {
        let art = ancient(a);
        assert!(
            (25..=30).contains(&art.len()),
            "{a:?} is {} lines",
            art.len()
        );
        let widest = art.iter().map(|l| l.chars().count()).max().unwrap();
        assert!((90..=116).contains(&widest), "{a:?} is {widest} wide");
        for line in art {
            assert!(
                line.chars().all(|c| c == ' ' || !c.is_ascii()),
                "{a:?}: plain ASCII in {line:?}"
            );
        }
        // The eyes use multiple glowing cells, even under Sethe's narrow brow.
        let eyes = art
            .iter()
            .take(14)
            .map(|l| l.chars().filter(|c| *c == '◉').count())
            .sum::<usize>();
        assert!(eyes >= 8, "{a:?}: eyes are only {eyes} glyphs");
    }
}

#[test]
fn every_character_has_a_portrait() {
    for ch in Character::ALL {
        assert!(character(ch).iter().any(|l| !l.trim().is_empty()), "{ch:?}");
    }
}

#[test]
fn the_art_is_labelled_cell_for_cell_tall_and_not_too_wide() {
    for ch in Character::ALL {
        let (art, parts) = (character(ch), character_parts(ch));
        assert_eq!(art.len(), parts.len(), "{ch:?}");
        assert!(art.len() == 18, "{ch:?} is {} tall", art.len());
        let mut eyes = 0;
        for (y, (a, p)) in art.iter().zip(parts).enumerate() {
            assert_eq!(a.chars().count(), p.chars().count(), "{ch:?} row {y}");
            assert!(a.chars().count() <= 22, "{ch:?} row {y} is too wide");
            for (x, (c, l)) in a.chars().zip(p.chars()).enumerate() {
                assert_eq!(c == ' ', l == ' ', "{ch:?} ({x},{y}): {c:?} vs {l:?}");
                assert_eq!(c == '◉', l == 'E', "{ch:?} ({x},{y}): {c:?} vs {l:?}");
                eyes += (c == '◉') as usize;
            }
        }
        assert!(eyes >= 1, "{ch:?} has no eyes");
    }
}

#[test]
fn every_pose_is_labelled_cell_for_cell_and_has_eyes() {
    for ch in Character::ALL {
        for pose in Pose::ALL {
            let f = frame(ch, pose);
            let who = format!("{ch:?} {pose:?}");
            assert_eq!(f.art.len(), POSE_ROWS, "{who}");
            assert_eq!(f.parts.len(), POSE_ROWS, "{who}");
            assert!(f.art.iter().any(|l| !l.trim().is_empty()), "{who} is blank");
            let mut eyes = 0;
            for (y, (a, p)) in f.art.iter().zip(&f.parts).enumerate() {
                assert_eq!(a.chars().count(), p.chars().count(), "{who} row {y}");
                // The combat panel is 30 wide and a pose may reach 8 past it.
                assert!(a.chars().count() <= 32, "{who} row {y} is too wide");
                for (x, (c, l)) in a.chars().zip(p.chars()).enumerate() {
                    assert_eq!(c == ' ', l == ' ', "{who} ({x},{y}): {c:?} vs {l:?}");
                    if c == '◉' {
                        assert_eq!(l, 'E', "{who} ({x},{y})");
                    }
                    if l == 'E' {
                        assert!(matches!(c, '◉' | '×' | '─'), "{who} ({x},{y}): {c:?}");
                        eyes += 1;
                    }
                }
            }
            assert!(eyes >= 1, "{who} has no eyes");
        }
    }
}

#[test]
fn the_normal_pose_is_the_portrait() {
    for ch in Character::ALL {
        assert_eq!(character(ch), &frame(ch, Pose::Normal).art[..], "{ch:?}");
        assert_eq!(
            character_parts(ch),
            &frame(ch, Pose::Normal).parts[..],
            "{ch:?}"
        );
        assert!(
            poses(ch).width()
                >= character(ch)
                    .iter()
                    .map(|r| r.chars().count())
                    .max()
                    .unwrap()
        );
    }
}

#[test]
fn the_haunter_has_two_horns_and_a_short_muzzle() {
    let art = character(Character::Haunter);
    let parts = character_parts(Character::Haunter);
    // Two horns side by side in the top rows.
    let horns: Vec<usize> = parts[0].match_indices('N').map(|(i, _)| i).collect();
    assert_eq!(horns.len(), 4, "two horns, each two cells wide: {horns:?}");
    assert!(horns[2] - horns[1] > 1, "a gap between the horns");
    let eye = art
        .iter()
        .find_map(|r| r.chars().position(|c| c == '◉'))
        .unwrap();
    let reach = parts
        .iter()
        .filter_map(|p| p.rfind('F'))
        .max()
        .expect("the head has a face");
    assert!(
        ((eye + 3)..=(eye + 5)).contains(&reach),
        "muzzle ends {reach}, eye is at {eye}"
    );
}

/// The tables match the pictures the ancients carried before they left the core crate.
#[test]
fn ancient_art_matches_the_recorded_copy() {
    let golden = include_str!("../../tests/golden/ancient_art.txt");
    let mut lines = golden.lines();
    let mut seen = 0;
    while let Some(name) = lines.next() {
        let who = Ancient::ALL
            .into_iter()
            .find(|a| format!("{a:?}") == name)
            .unwrap_or_else(|| panic!("recorded ancient {name} is gone"));
        let n: usize = lines
            .next()
            .unwrap()
            .strip_prefix("rows ")
            .unwrap()
            .parse()
            .unwrap();
        let want: Vec<String> = (0..n).map(|_| lines.next().unwrap().to_string()).collect();
        let got: Vec<String> = ancient(who).iter().map(|r| format!("{r:?}")).collect();
        assert_eq!(got, want, "{who:?}");
        assert_eq!(lines.next(), Some("emblem"));
        let want: Vec<String> = (0..EMBLEM_H)
            .map(|_| lines.next().unwrap().to_string())
            .collect();
        let got: Vec<String> = emblem(who).iter().map(|r| format!("{r:?}")).collect();
        assert_eq!(got, want, "{who:?} emblem");
        seen += 1;
    }
    assert_eq!(seen, Ancient::ALL.len(), "every ancient is recorded");
}

/// The portraits match what the characters carried before they left the core crate.
#[test]
fn character_art_matches_the_recorded_copy() {
    let golden = include_str!("../../tests/golden/character_art.txt");
    let mut lines = golden.lines();
    let mut seen = 0;
    while let Some(name) = lines.next() {
        let ch = Character::ALL
            .into_iter()
            .find(|c| format!("{c:?}") == name)
            .unwrap_or_else(|| panic!("recorded character {name} is gone"));
        let n: usize = lines
            .next()
            .unwrap()
            .strip_prefix("rows ")
            .unwrap()
            .parse()
            .unwrap();
        let want: Vec<String> = (0..n).map(|_| lines.next().unwrap().to_string()).collect();
        let got: Vec<String> = character(ch).iter().map(|r| format!("{r:?}")).collect();
        assert_eq!(got, want, "{ch:?}");
        let want: Vec<String> = (0..n).map(|_| lines.next().unwrap().to_string()).collect();
        let got: Vec<String> = character_parts(ch)
            .iter()
            .map(|r| format!("{r:?}"))
            .collect();
        assert_eq!(got, want, "{ch:?} parts");
        seen += 1;
    }
    assert_eq!(seen, Character::ALL.len(), "every character is recorded");
}

/// What the poses are made of the sprite files is what the `.poses` files held.
#[test]
fn the_pose_files_load_as_recorded() {
    let golden = include_str!("../../tests/golden/poses.txt");
    let mut lines = golden.lines();
    let mut seen = 0;
    while let Some(head) = lines.next() {
        let (name, width) = head.split_once(" width ").unwrap();
        let ch = Character::ALL
            .into_iter()
            .find(|c| format!("{c:?}") == name)
            .unwrap_or_else(|| panic!("recorded character {name} is gone"));
        assert_eq!(poses(ch).width().to_string(), width, "{ch:?} width");
        for pose in Pose::ALL {
            assert_eq!(
                lines.next().unwrap(),
                format!("{ch:?} {}", pose.key()),
                "{ch:?} pose order"
            );
            let f = frame(ch, pose);
            let want: Vec<String> = (0..POSE_ROWS)
                .map(|_| lines.next().unwrap().to_string())
                .collect();
            let got: Vec<String> = f.art.iter().map(|r| format!("{r:?}")).collect();
            assert_eq!(got, want, "{ch:?} {pose:?} art");
            let want: Vec<String> = (0..POSE_ROWS)
                .map(|_| lines.next().unwrap().to_string())
                .collect();
            let got: Vec<String> = f.parts.iter().map(|r| format!("{r:?}")).collect();
            assert_eq!(got, want, "{ch:?} {pose:?} parts");
        }
        seen += 1;
    }
    assert_eq!(seen, Character::ALL.len(), "every character is recorded");
}

/// Every enemy, ancient and character has a sprite file of its own (none shows the placeholder).
#[test]
fn nothing_shows_the_placeholder() {
    for k in EnemyKind::ALL {
        let sprite = super::enemy_sprite(k);
        assert!(
            !std::ptr::eq(sprite, gloam_art::enemy_placeholder()),
            "{k:?}"
        );
    }
    for a in Ancient::ALL {
        let sprite = super::ancient_sprite(a);
        assert!(
            !std::ptr::eq(sprite, gloam_art::ancient_placeholder()),
            "{a:?}"
        );
    }
    for ch in Character::ALL {
        let sprite = super::character_sprite(ch);
        assert!(
            !std::ptr::eq(sprite, gloam_art::character_placeholder()),
            "{ch:?}"
        );
    }
    for id in CardId::ALL {
        assert!(gloam_art::card(&super::snake(&id)).is_some(), "{id:?}");
    }
    for id in RelicId::ALL {
        assert!(
            gloam_art::icon(&format!("relic_{}", super::snake(&id))).is_some(),
            "{id:?}"
        );
    }
    for id in IncenseId::ALL {
        assert!(
            gloam_art::icon(&format!("incense_{}", super::snake(&id))).is_some(),
            "{id:?}"
        );
    }
    for s in Status::ALL {
        assert!(
            gloam_art::icon(&format!("status_{}", super::snake(&s))).is_some(),
            "{s:?}"
        );
    }
    for id in EncounterId::ALL {
        if id.tier() == RoomKind::Boss {
            let boss = id
                .enemies()
                .iter()
                .find(|e| super::enemy_icon(**e).is_some());
            assert!(boss.is_some(), "{id:?} has no boss icon of its own");
        }
    }
}

/// The colour layers of the enemies use the roles the screen knows (see `enemy_lines`).
#[test]
fn enemy_sprites_use_the_roles_the_screen_knows() {
    for k in EnemyKind::ALL {
        let sprite = super::enemy_sprite(k);
        assert!(sprite.idle().color.is_some(), "{k:?} has no colour layer");
        for (_, role) in sprite.palette {
            assert!(
                ["outline", "body", "accent", "eye"].contains(role),
                "{k:?}: {role}"
            );
        }
    }
}

/// A sprite file name is the id in snake case.
#[test]
fn ids_are_named_in_snake_case() {
    assert_eq!(super::snake(&CardId::BankTheCoals), "bank_the_coals");
    assert_eq!(super::snake(&EnemyKind::AshWretch), "ash_wretch");
}
