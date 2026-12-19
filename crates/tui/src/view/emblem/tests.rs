use super::*;
use gloam_core::ancient::EMBLEM_MAX_W;
use gloam_core::encounter::EncounterId;
use gloam_core::map::NodeKind;
use std::collections::HashSet;

type Rows<'a> = &'a [(&'a str, &'a str)];

fn glyphs(rows: Rows) -> HashSet<char> {
    rows.iter()
        .flat_map(|(t, _)| t.chars())
        .filter(|c| *c >= '\u{e000}')
        .collect()
}

fn well_formed(rows: Rows, width: Option<usize>, who: &str) {
    let w = width.unwrap_or_else(|| rows[0].0.chars().count());
    for (text, tones) in rows {
        assert_eq!(text.chars().count(), w, "{who} {text:?}");
        assert_eq!(tones.chars().count(), w, "{who} {tones:?}");
        for (c, t) in text.chars().zip(tones.chars()) {
            assert_eq!(c == ' ', t == ' ', "{who}: {text:?} / {tones:?}");
        }
    }
}

#[test]
fn every_emblem_is_a_rectangle_of_the_right_height_with_a_color_for_every_cell() {
    for who in Ancient::ALL {
        let rows = who.emblem();
        assert_eq!(rows.len(), H as usize);
        well_formed(&rows, None, who.name());
        let w = width(who) as usize;
        assert!((8..=EMBLEM_MAX_W).contains(&w), "{who:?} is {w} wide");
    }
}

#[test]
fn each_emblem_has_its_own_glyphs_and_none_is_a_room_icon() {
    let rooms: HashSet<char> = [
        NodeKind::Fight,
        NodeKind::Elite,
        NodeKind::Rest,
        NodeKind::Shop,
        NodeKind::Event,
        NodeKind::Treasure,
        NodeKind::Boss,
    ]
    .into_iter()
    .map(crate::icons::room)
    .collect();
    let mut seen: HashSet<char> = HashSet::new();
    for who in Ancient::ALL {
        let own = glyphs(&who.emblem());
        assert!(!own.is_empty(), "{who:?} wants a glyph");
        assert!(own.is_disjoint(&rooms), "{who:?} reuses a room icon");
        assert!(own.is_disjoint(&seen), "{who:?} shares a glyph");
        // Font Awesome 4, written as escapes in the source.
        assert!(own.iter().all(|c| ('\u{f000}'..='\u{f2e0}').contains(c)));
        seen.extend(own);
    }
}

#[test]
fn every_boss_has_an_icon_of_its_own_with_a_glyph_in_the_middle() {
    let mut seen: Vec<(EncounterId, String)> = Vec::new();
    for who in Ancient::ALL {
        for &boss in EncounterId::bosses(who) {
            let icon = boss.boss_icon().unwrap();
            well_formed(
                &[icon],
                Some(gloam_core::enemy::ICON_W),
                &format!("{boss:?}"),
            );
            let mid = icon.0.chars().nth(gloam_core::enemy::ICON_W / 2).unwrap();
            assert!(('\u{f000}'..='\u{f2e0}').contains(&mid), "{boss:?}");
            let flat = icon.0.to_string();
            for (other, theirs) in &seen {
                assert_ne!(&flat, theirs, "{boss:?} looks like {other:?}");
            }
            seen.push((boss, flat));
        }
    }
    assert_eq!(seen.len(), 6);
}

#[test]
fn the_two_bosses_of_an_act_do_not_share_a_middle_glyph() {
    for who in Ancient::ALL {
        let mids: HashSet<char> = EncounterId::bosses(who)
            .iter()
            .map(|b| b.boss_icon().unwrap().0.chars().nth(3).unwrap())
            .collect();
        assert_eq!(mids.len(), 2, "{who:?}");
    }
}
