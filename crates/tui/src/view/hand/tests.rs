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
    // No card's name needs two rows now that cards are wide, but a longer name still can.
    assert_eq!(card_rows(CardRef::new(CardId::HedgeOfGills)).name_rows, 1);
    let r = CardRows {
        name_rows: 2,
        art_top: 3,
        text_top: 8,
    };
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
fn ten_cards_overlap_at_rest_and_fit_the_window() {
    let l = layout(&ten(), None, false, 150);
    let first = l.slots.first().unwrap().x;
    let last = l.slots.last().unwrap().x + CARD_W;
    assert!(last <= 150 && last - first == 9 * (CARD_W + 1 - 4) + CARD_W);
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
    let l = layout(&ten(), None, false, 100);
    let last = l.slots.last().unwrap();
    assert!(last.x + CARD_W <= 100, "{last:?}");
    assert!(l.slots[1].x - l.slots[0].x < CARD_W + 1);
    // Even with the cards around the focus opened up, nothing leaves the area.
    let l = layout(&ten(), Some(9), false, 100);
    assert!(l.slots.iter().all(|s| s.x + CARD_W <= 100));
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

// ---- overlap ---------------------------------------------------------------

fn step_between(l: &HandLayout, i: usize) -> u16 {
    l.slots[i + 1].x - l.slots[i].x
}

fn hand_of(n: usize) -> Vec<CardRows> {
    rows_of(&vec![CardId::Cut; n])
}

#[test]
fn four_cards_or_fewer_do_not_overlap_focused_or_not() {
    for n in 1..=4 {
        for focus in [None, Some(0), Some(n - 1)] {
            let l = layout(&hand_of(n), focus, false, 150);
            for i in 0..n - 1 {
                assert_eq!(step_between(&l, i), CARD_W + 1, "{n} cards, {focus:?}");
            }
        }
    }
}

#[test]
fn the_more_cards_the_more_they_overlap_at_rest() {
    let rest = |n: usize| step_between(&layout(&hand_of(n), None, false, 150), 0);
    let steps: Vec<u16> = (4..=10).map(rest).collect();
    assert!(steps.windows(2).all(|w| w[1] <= w[0]), "{steps:?}");
    assert_eq!(rest(4), CARD_W + 1);
    // At ten, a few cells are shared by neighbours: 16 wide, 13 apart.
    assert_eq!(rest(10), CARD_W + 1 - 4);
}

#[test]
fn cards_overlap_less_around_the_focus() {
    let l = layout(&hand_of(10), Some(5), false, 150);
    // The gaps either side of the focus open fully (no overlap), the next ones halfway.
    assert_eq!(step_between(&l, 4), CARD_W + 1);
    assert_eq!(step_between(&l, 5), CARD_W + 1);
    assert_eq!(step_between(&l, 3), CARD_W + 1 - 2);
    assert_eq!(step_between(&l, 6), CARD_W + 1 - 2);
    // And the rest stay at the resting overlap.
    assert_eq!(step_between(&l, 0), CARD_W + 1 - 4);
    assert_eq!(step_between(&l, 8), CARD_W + 1 - 4);
}

#[test]
fn the_row_stays_centered_whichever_card_has_the_focus() {
    for n in 2..=10 {
        for focus in std::iter::once(None).chain((0..n).map(Some)) {
            let l = layout(&hand_of(n), focus, false, 150);
            let left = l.slots[0].x;
            let right = 150 - (l.slots[n - 1].x + CARD_W);
            assert!(
                left.abs_diff(right) <= 1,
                "{n} cards, {focus:?}: {left} / {right}"
            );
        }
    }
}

#[test]
fn a_card_in_the_middle_stays_where_it_rests_when_it_takes_the_focus() {
    let rest = layout(&hand_of(9), None, false, 150);
    let l = layout(&hand_of(9), Some(4), false, 150);
    assert_eq!(l.slots[4].x, rest.slots[4].x);
}

#[test]
fn the_row_never_leaves_the_window_and_never_reorders() {
    for n in 1..=10 {
        for focus in [None, Some(0), Some(n / 2), Some(n - 1)] {
            let l = layout(&hand_of(n), focus, false, 150);
            assert!(l.slots.windows(2).all(|w| w[0].x < w[1].x), "{n} {focus:?}");
            assert!(l.slots.iter().all(|s| s.x + CARD_W <= 150), "{n} {focus:?}");
        }
    }
}

#[test]
fn the_card_nearer_the_focus_is_in_front_where_two_overlap() {
    let l = layout(&hand_of(10), Some(2), false, 150);
    let pos = |i: usize| l.back_to_front.iter().position(|&x| x == i).unwrap();
    for i in 3..9 {
        assert!(
            pos(i + 1) < pos(i),
            "card {i} is drawn after card {}",
            i + 1
        );
    }
}
