use super::*;
use crate::widgets::card_rows;
use gloam_core::card::{CardId, CardRef};

fn rows_of(ids: &[CardId]) -> Vec<CardRows> {
    ids.iter().map(|id| card_rows(CardRef::new(*id))).collect()
}

fn ten() -> Vec<CardRows> {
    rows_of(&[CardId::Cut; 10])
}

fn levels(l: &HandLayout) -> Vec<Level> {
    l.slots.iter().map(|s| s.level).collect()
}

#[test]
fn distance_sets_the_level() {
    let l = layout(&ten(), Some(0), false, 150);
    let mut want = vec![Level::Lifted, Level::Most, Level::Part];
    want.extend([Level::Low; 7]);
    assert_eq!(levels(&l), want);
}

#[test]
fn a_card_in_the_middle_is_a_peak() {
    let l = layout(&ten(), Some(4), false, 150);
    use Level::*;
    assert_eq!(
        levels(&l),
        vec![Low, Low, Part, Most, Lifted, Most, Part, Low, Low, Low]
    );
}

#[test]
fn rows_per_level_follow_the_card() {
    let r = card_rows(CardRef::new(CardId::Cut));
    assert_eq!(Level::Lifted.rows(r), 15);
    assert_eq!(Level::Most.rows(r), 13);
    assert_eq!(Level::Part.rows(r), 8);
    assert_eq!(Level::Low.rows(r), 4);
    assert_eq!(Level::Low.lower(), Level::Low);
    assert_eq!(Level::Lifted.lower(), Level::Most);
}

#[test]
fn a_two_line_name_still_shows_name_and_art_at_the_lowest_level() {
    let r = card_rows(CardRef::new(CardId::HedgeOfGills));
    assert_eq!(r.name_rows, 2);
    // The border, both name rows and two rows of art.
    assert_eq!(Level::Low.rows(r), 5);
    assert!(Level::Low.rows(r) > r.name_rows + 2);
    let one = card_rows(CardRef::new(CardId::Cut));
    assert!(Level::Low.rows(one) > one.name_rows + 2);
}

#[test]
fn every_level_shows_at_least_the_name_and_never_more_than_the_card() {
    for id in CardId::ALL {
        let r = card_rows(CardRef::new(id));
        let mut last = u16::MAX;
        for level in [Level::Lifted, Level::Most, Level::Part, Level::Low] {
            let rows = level.rows(r);
            assert!(rows > r.name_rows, "{id:?} {level:?}");
            assert!(rows <= last, "{id:?}: the levels get shorter");
            last = rows;
        }
    }
}

#[test]
fn ten_cards_use_149_columns_of_150() {
    let l = layout(&ten(), Some(0), false, 150);
    let first = l.slots.first().unwrap().x;
    let last = l.slots.last().unwrap().x + CARD_W;
    assert_eq!(last - first, 149);
    assert!(first + 149 <= 150);
    // One column between neighbours, and none overlap.
    for pair in l.slots.windows(2) {
        assert_eq!(pair[1].x - pair[0].x, CARD_W + 1);
    }
}

#[test]
fn a_small_hand_is_centered() {
    let rows = rows_of(&[CardId::Cut; 3]);
    let l = layout(&rows, Some(1), false, 150);
    let first = l.slots[0].x;
    let end = l.slots[2].x + CARD_W;
    assert_eq!(first, 150 - end, "as much room either side");
}

#[test]
fn an_empty_and_a_one_card_hand_do_not_panic() {
    let l = layout(&[], Some(0), false, 150);
    assert!(l.slots.is_empty() && l.back_to_front.is_empty());
    let l = layout(&rows_of(&[CardId::Cut]), Some(0), true, 150);
    assert_eq!(l.slots.len(), 1);
    assert_eq!(l.slots[0].level, Level::Most);
    // A focus past the end is the last card.
    let l = layout(&ten(), Some(99), false, 150);
    assert_eq!(l.slots[9].level, Level::Lifted);
}

#[test]
fn the_focus_is_drawn_last_and_the_farthest_first() {
    let l = layout(&ten(), Some(4), false, 150);
    assert_eq!(*l.back_to_front.last().unwrap(), 4);
    let first = l.back_to_front[0];
    assert_eq!(first, 9, "the farthest from card 4 is card 9");
    assert_eq!(l.back_to_front.len(), 10);
}

#[test]
fn a_hand_wider_than_the_window_squeezes_its_step() {
    let l = layout(&ten(), Some(0), false, 100);
    let last = l.slots.last().unwrap();
    assert!(last.x + CARD_W <= 100, "{last:?}");
    assert!(l.slots[1].x - l.slots[0].x < CARD_W + 1);
}
#[test]
fn aiming_lowers_everything_one_level() {
    use Level::*;
    let l = layout(&ten(), Some(3), true, 150);
    assert_eq!(
        levels(&l),
        vec![Low, Low, Part, Most, Part, Low, Low, Low, Low, Low]
    );
}

#[test]
fn with_no_focus_every_card_rests_low() {
    let l = layout(&ten(), None, false, 150);
    assert!(l.slots.iter().all(|s| s.level == Level::Low));
    assert_eq!(l.back_to_front, (0..10).collect::<Vec<_>>());
}
