//! The library's encounters tab and its "How to play" tab.

use gloam_core::encounter::EncounterId;
use gloam_core::rewards::RoomKind;
use gloam_core::seed::Seed;
use gloam_middle::command::Command;
use gloam_middle::guide;
use gloam_middle::library::Filters;
use gloam_middle::session::{LibTab, Session};

fn library_at(tab: LibTab) -> Session {
    let mut s = Session::new("K7QM-X2PA".parse::<Seed>().unwrap());
    s.apply(Command::OpenLibrary);
    let at = LibTab::ALL.iter().position(|t| *t == tab).unwrap();
    s.apply(Command::LibraryTab(at));
    s
}

fn text_of(s: &Session) -> String {
    let d = s.library_detail();
    d.lines
        .iter()
        .map(|l| l.text.as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn the_new_tabs_come_after_the_old_ones_and_have_names() {
    let all = LibTab::ALL;
    assert_eq!(all.len(), 9, "the gui has nine digit keys");
    assert_eq!(all[7], LibTab::Encounters);
    assert_eq!(all[8], LibTab::Guide);
    assert_eq!(LibTab::Encounters.name(), "Encounters");
    assert_eq!(LibTab::Guide.name(), "How to play");
    assert_eq!(LibTab::Encounters.len(), EncounterId::ALL.len());
    assert_eq!(LibTab::Guide.len(), guide::entries().len());
}

#[test]
fn every_encounter_is_listed_and_names_its_enemies_hp_and_moves() {
    let mut s = library_at(LibTab::Encounters);
    assert_eq!(s.library_rows().len(), EncounterId::ALL.len());
    for (i, id) in EncounterId::ALL.iter().enumerate() {
        s.apply(Command::LibrarySelect(i));
        let d = s.library_detail();
        assert_eq!(d.title, id.name());
        let text = text_of(&s);
        for kind in id.enemies() {
            let (lo, hi) = kind.hp_range();
            assert!(text.contains(kind.name()), "{}: {}", id.name(), kind.name());
            assert!(text.contains(&format!("HP {lo}-{hi}")), "{}", id.name());
            for mv in kind.moves() {
                assert!(text.contains(mv.name()), "{}: {}", id.name(), mv.name());
            }
        }
        assert!(text.contains("Met in:"), "{}", id.name());
        assert!(
            text.contains(&format!("act {}", id.ancient().act())),
            "{}",
            id.name()
        );
    }
}

#[test]
fn a_move_is_worded_like_the_enemies_tab_words_it() {
    let s = library_at(LibTab::Encounters);
    let kind = EncounterId::ALL[0].enemies()[0];
    let mv = kind.moves()[0];
    let want = gloam_middle::session::move_text(mv);
    assert!(text_of(&s).contains(&want), "{want}");
}

#[test]
fn the_tier_filter_narrows_encounters_to_the_bosses() {
    let mut s = library_at(LibTab::Encounters);
    let all = s.library_rows().len();
    let boss = s
        .library_filter_rows()
        .iter()
        .find(|r| !r.group && r.label == "Boss")
        .and_then(|r| r.index)
        .expect("a boss box");
    s.apply(Command::LibraryFilter(boss));
    let kept = s.ui.library.encounters.apply();
    assert!(!kept.is_empty() && kept.len() < all);
    assert!(kept.iter().all(|e| e.tier() == RoomKind::Boss));
    assert_eq!(s.library_rows().len(), kept.len());
    s.apply(Command::LibraryClearFilters);
    assert_eq!(s.library_rows().len(), all);
    assert!(s.ui.library.encounters.groups().len() == 2);
}

#[test]
fn where_an_encounter_is_found_follows_its_tier() {
    use gloam_middle::session::encounter_rooms;
    for id in EncounterId::ALL {
        let text = encounter_rooms(id);
        match id.tier() {
            RoomKind::Boss => assert!(text.contains("Boss"), "{text}"),
            RoomKind::Elite => assert!(text.contains("Elite"), "{text}"),
            RoomKind::Normal => assert!(text.contains("Fight"), "{text}"),
        }
    }
}

#[test]
fn the_guide_lists_every_page_and_shows_the_one_under_the_cursor() {
    let mut s = library_at(LibTab::Guide);
    let entries = guide::entries();
    assert_eq!(s.library_rows().len(), entries.len());
    assert_eq!(s.library_len(), entries.len());
    assert!(s.library_filter_rows().is_empty(), "no filter column");
    for (i, e) in entries.iter().enumerate() {
        s.apply(Command::LibrarySelect(i));
        let d = s.library_detail();
        assert_eq!(d.title, e.title);
        assert_eq!(d.lines.len(), e.lines.len());
        assert!(
            d.lines
                .iter()
                .all(|l| l.text.is_ascii() && l.text.len() <= 70)
        );
    }
    let rows = s.library_rows();
    assert_eq!(rows[0].sub, "Guide");
    assert_eq!(rows.last().unwrap().sub, "Rules");
}

#[test]
fn a_long_entry_scrolls_and_a_new_entry_starts_at_the_top() {
    let mut s = library_at(LibTab::Guide);
    let last = s.library_detail().lines.len() - 1;
    s.apply(Command::LibraryScroll(5));
    assert_eq!(s.ui.library.detail_scroll, 5.min(last));
    s.apply(Command::LibraryScroll(-100));
    assert_eq!(s.ui.library.detail_scroll, 0);
    s.apply(Command::LibraryScroll(10_000));
    assert_eq!(s.ui.library.detail_scroll, last, "never past the last line");
    s.apply(Command::LibraryMove(1));
    assert_eq!(
        s.ui.library.detail_scroll, 0,
        "the next page starts at the top"
    );
    s.apply(Command::LibraryScroll(2));
    s.apply(Command::LibrarySelect(1));
    assert_eq!(
        s.ui.library.detail_scroll, 2,
        "pointing at the same page keeps its place"
    );
    s.apply(Command::LibraryTab(0));
    assert_eq!(s.ui.library.detail_scroll, 0);
}

#[test]
fn the_empty_texts_and_old_tabs_are_unchanged() {
    let s = library_at(LibTab::Encounters);
    assert_eq!(
        s.library_empty_text(),
        "No encounter matches these filters."
    );
    let s = library_at(LibTab::Cards);
    assert_eq!(s.library_len(), gloam_core::card::CardId::ALL.len());
}
