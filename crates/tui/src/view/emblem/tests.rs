use super::*;
use gloam_core::map::NodeKind;
use std::collections::HashSet;

fn glyphs(who: Ancient) -> HashSet<char> {
    rows(who)
        .iter()
        .flat_map(|(t, _)| t.chars())
        .filter(|c| *c >= '\u{e000}')
        .collect()
}

#[test]
fn every_emblem_is_exactly_its_size_with_a_color_for_every_cell() {
    for who in Ancient::ALL {
        for (text, tones) in rows(who) {
            assert_eq!(text.chars().count(), W as usize, "{who:?} {text:?}");
            assert_eq!(tones.chars().count(), W as usize, "{who:?} {tones:?}");
            for (c, t) in text.chars().zip(tones.chars()) {
                assert_eq!(c == ' ', t == ' ', "{who:?}: {text:?} / {tones:?}");
            }
        }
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
        let own = glyphs(who);
        assert!(own.len() >= 2, "{who:?} wants a few glyphs");
        assert!(own.is_disjoint(&rooms), "{who:?} reuses a room icon");
        assert!(own.is_disjoint(&seen), "{who:?} shares a glyph");
        // Font Awesome 4, written as escapes in the source.
        assert!(own.iter().all(|c| ('\u{f000}'..='\u{f2e0}').contains(c)));
        seen.extend(own);
    }
}
