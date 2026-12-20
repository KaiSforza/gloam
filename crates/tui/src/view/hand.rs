//! Where the cards of the hand are and how much of each shows.
//!
//! The hand sits low, so that the bottom edge of the window cuts the cards off. The card
//! you are pointing at (the focus) is lifted out whole; the cards beside it show less and
//! less the further away they are, down to just a name and the top of the picture. This
//! file only works that out; drawing, mouse areas and flying cards all read the result.

use crate::widgets::{CARD_H, CARD_W, CardRows};
use ratatui::buffer::Buffer;

/// How much of a card shows. Each level is lower (shows fewer rows) than the one before.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    /// The whole card, in front of the others.
    Lifted,
    /// Most of it: the last two rows are cut off.
    Most,
    /// The name, the whole picture and the first line of text.
    Part,
    /// The name and the top two rows of the picture.
    Low,
}

/// Rows a card loses at [`Level::Most`].
const MOST_CUT: u16 = 2;
/// Rows of the picture that still show at [`Level::Low`].
const LOW_ART_ROWS: u16 = 2;

impl Level {
    /// How many rows of the card, counted from its top, show at this level.
    pub fn rows(self, card: CardRows) -> u16 {
        match self {
            Level::Lifted => CARD_H,
            Level::Most => CARD_H - MOST_CUT,
            Level::Part => card.text_top + 1,
            Level::Low => card.art_top + LOW_ART_ROWS,
        }
    }

    /// One level lower. The lowest stays where it is.
    pub fn lower(self) -> Level {
        match self {
            Level::Lifted => Level::Most,
            Level::Most => Level::Part,
            Level::Part | Level::Low => Level::Low,
        }
    }

    /// The level of a card `distance` places from the focus.
    fn at_distance(distance: usize) -> Level {
        match distance {
            0 => Level::Lifted,
            1 => Level::Most,
            2 => Level::Part,
            _ => Level::Low,
        }
    }
}

/// One card of the hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slot {
    /// Its place in the hand.
    pub index: usize,
    /// Its left edge, counted from the left of the area the hand is in.
    pub x: u16,
    pub level: Level,
    /// How many of its rows show: they are the card's top rows.
    pub shown: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HandLayout {
    /// In hand order.
    pub slots: Vec<Slot>,
    /// Hand indexes, the one at the back first and the focus last: draw them in this order
    /// and the one in front wins where two meet.
    pub back_to_front: Vec<usize>,
}

/// Lay out the hand. `rows` has one entry per card, `focus` is the card pointed at (or
/// the selected one; none when no card is pointed at, and then every card rests) and `width` the width of the area the hand is centered in. While
/// `aiming`, everything is one level lower so that the enemies stay in view.
pub fn layout(rows: &[CardRows], focus: Option<usize>, aiming: bool, width: u16) -> HandLayout {
    let n = rows.len();
    if n == 0 {
        return HandLayout {
            slots: Vec::new(),
            back_to_front: Vec::new(),
        };
    }
    let focus = focus.map(|f| f.min(n - 1));

    // A column between cards. A hand too wide for the area squeezes together instead.
    let mut step = CARD_W + 1;
    let span = |step: u16| (n as u16 - 1) * step + CARD_W;
    if n > 1 && span(step) > width {
        step = (width.saturating_sub(CARD_W) / (n as u16 - 1)).max(1);
    }
    let x0 = width.saturating_sub(span(step)) / 2;

    let slots: Vec<Slot> = rows
        .iter()
        .enumerate()
        .map(|(index, card)| {
            // With no focus every card rests.
            let mut level = focus.map_or(Level::Low, |f| Level::at_distance(index.abs_diff(f)));
            if aiming {
                level = level.lower();
            }
            Slot {
                index,
                x: x0 + index as u16 * step,
                level,
                shown: level.rows(*card),
            }
        })
        .collect();

    let mut back_to_front: Vec<usize> = (0..n).collect();
    if let Some(focus) = focus {
        back_to_front.sort_by_key(|&i| std::cmp::Reverse(i.abs_diff(focus)));
    }
    HandLayout {
        slots,
        back_to_front,
    }
}

/// Copy the first `rows` rows of `src` onto `dst` with its top left at (`x`, `y`). Whatever
/// would fall outside `dst` is left out, so a card can be drawn whole and shown in part.
pub fn blit(dst: &mut Buffer, src: &Buffer, x: u16, y: u16, rows: u16) {
    let rows = rows.min(src.area.height);
    for dy in 0..rows {
        for dx in 0..src.area.width {
            let (tx, ty) = (x.saturating_add(dx), y.saturating_add(dy));
            if tx < dst.area.right()
                && ty < dst.area.bottom()
                && tx >= dst.area.x
                && ty >= dst.area.y
            {
                dst[(tx, ty)] = src[(src.area.x + dx, src.area.y + dy)].clone();
            }
        }
    }
}

#[cfg(test)]
mod tests;
