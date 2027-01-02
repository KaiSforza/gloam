//! Scrolling a grid of tall things (cards) by text rows.
//!
//! The offset counts terminal rows, so a card may be cut off at the top and bottom of the
//! viewport. A screen tells the scroll how big its viewport and its content are every frame
//! ([`Scroll::report`]); the offset is clamped to them, wheel ticks move it by
//! [`WHEEL_ROWS`], and moving the selection brings the selected item fully into view.

/// Text rows a wheel tick scrolls in the smooth mode.
pub const WHEEL_ROWS: usize = 3;

/// The part of an item that shows in a viewport.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clip {
    /// Rows of the item cut off at its top.
    pub skip: usize,
    /// Rows of the item that show.
    pub rows: usize,
    /// The row of the viewport where the first shown row goes.
    pub at: usize,
}

/// The scroll of one grid of items.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Scroll {
    /// Rows scrolled off the top.
    pub offset: usize,
    view: usize,
    content: usize,
    cols: usize,
    row_h: usize,
    /// The item last brought into view by [`Scroll::sync`] (or pointed at: [`Scroll::look`]).
    looked: usize,
    /// The key last brought into view by [`Scroll::follow`].
    followed: Option<usize>,
}

impl Scroll {
    /// What the screen shows: a viewport of `view` rows over `items` items laid out `cols`
    /// across, each row of them `row_h` rows tall. Clamps the offset.
    pub fn report(&mut self, view: usize, items: usize, cols: usize, row_h: usize) {
        self.view = view;
        self.cols = cols.max(1);
        self.row_h = row_h;
        self.content = items.div_ceil(self.cols) * row_h;
        self.offset = self.offset.min(self.max_offset());
    }

    /// The most the offset can be: the content's end at the viewport's end.
    pub fn max_offset(&self) -> usize {
        self.content.saturating_sub(self.view)
    }

    pub fn view(&self) -> usize {
        self.view
    }

    pub fn content(&self) -> usize {
        self.content
    }

    /// Scroll `rows` down (negative: up), within the content.
    pub fn by(&mut self, rows: i32) {
        self.offset = self
            .offset
            .saturating_add_signed(rows as isize)
            .min(self.max_offset());
    }

    /// `ticks` wheel ticks down (negative: up).
    pub fn wheel(&mut self, ticks: i32) {
        self.by(ticks.saturating_mul(WHEEL_ROWS as i32));
    }

    /// A viewport down (negative: up).
    pub fn page(&mut self, pages: i32) {
        self.by(pages.saturating_mul(self.view as i32));
    }

    pub fn to_start(&mut self) {
        self.offset = 0;
    }

    pub fn to_end(&mut self) {
        self.offset = self.max_offset();
    }

    /// Back to the top, with nothing remembered.
    pub fn reset(&mut self) {
        *self = Scroll {
            view: self.view,
            content: self.content,
            cols: self.cols,
            row_h: self.row_h,
            ..Scroll::default()
        };
    }

    /// Scroll just enough that rows `top..top + height` show whole (or, if they are taller
    /// than the viewport, from the top).
    pub fn reveal(&mut self, top: usize, height: usize) {
        if top < self.offset || height >= self.view {
            self.offset = top;
        } else if top + height > self.offset + self.view {
            self.offset = top + height - self.view;
        }
        self.offset = self.offset.min(self.max_offset());
    }

    /// Where item `i` starts, in rows from the top of the content.
    pub fn item_top(&self, i: usize) -> usize {
        i / self.cols.max(1) * self.row_h
    }

    /// Bring item `i` fully into view. Does nothing before a screen has reported.
    pub fn reveal_item(&mut self, i: usize) {
        if self.row_h > 0 {
            self.reveal(self.item_top(i), self.row_h);
        }
        self.looked = i;
    }

    /// Keep the selected item in view, but only when the selection moved since the last
    /// call (so a wheel scroll can leave it out of sight).
    pub fn sync(&mut self, selected: usize) {
        if selected != self.looked {
            self.reveal_item(selected);
        }
    }

    /// Keep rows `top..top + height` in view, but only when `key` (what they show) changed
    /// since the last call, so a wheel scroll can leave them out of sight. For content
    /// that is not a grid of items, such as the map.
    pub fn follow(&mut self, key: usize, top: usize, height: usize) {
        if self.followed != Some(key) {
            self.reveal(top, height);
            self.followed = Some(key);
        }
    }

    /// Put content row `bottom` at the foot of the viewport (or as near as the content
    /// allows), but only when `key` changed since the last call, like [`Scroll::follow`]:
    /// what lies above `bottom` shows, such as the map's floors ahead of where you stand.
    pub fn anchor(&mut self, key: usize, bottom: usize) {
        if self.followed != Some(key) {
            self.offset = bottom.saturating_sub(self.view).min(self.max_offset());
            self.followed = Some(key);
        }
    }

    /// Forget the key last followed, so the next [`Scroll::follow`] or [`Scroll::anchor`]
    /// scrolls again.
    pub fn unfollow(&mut self) {
        self.followed = None;
    }

    /// Note that `selected` is pointed at (by the mouse): it is not scrolled into view.
    pub fn look(&mut self, selected: usize) {
        self.looked = selected;
    }

    /// Which rows of an item `top` rows from the content's top and `height` tall are in
    /// view, and where they go; `None` when none are.
    pub fn clip(&self, top: usize, height: usize) -> Option<Clip> {
        let start = top.max(self.offset);
        let end = (top + height).min(self.offset + self.view);
        (start < end).then(|| Clip {
            skip: start - top,
            rows: end - start,
            at: start - self.offset,
        })
    }

    /// The items with a row in view, as the first and one past the last.
    pub fn visible_items(&self, items: usize) -> std::ops::Range<usize> {
        if self.row_h == 0 {
            return 0..0;
        }
        let first_row = self.offset / self.row_h;
        let end_row = (self.offset + self.view).div_ceil(self.row_h);
        (first_row * self.cols).min(items)..(end_row * self.cols).min(items)
    }

    /// How many items a page of the keys moves the selection by (whole rows that fit).
    pub fn page_items(&self) -> usize {
        if self.row_h == 0 {
            return self.cols.max(1);
        }
        (self.view / self.row_h).max(1) * self.cols
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 12 cards, 5 across (3 rows) of 15 rows each, in a 30-row viewport.
    fn grid() -> Scroll {
        let mut s = Scroll::default();
        s.report(30, 12, 5, 15);
        s
    }

    #[test]
    fn the_content_is_whole_rows_and_the_offset_never_leaves_it() {
        let mut s = grid();
        assert_eq!((s.content(), s.max_offset()), (45, 15));
        s.by(-4);
        assert_eq!(s.offset, 0);
        s.by(1000);
        assert_eq!(s.offset, 15);
        s.report(30, 3, 5, 15);
        assert_eq!(s.offset, 0, "a shorter content pulls the offset back");
    }

    #[test]
    fn a_wheel_tick_is_three_text_rows() {
        let mut s = grid();
        s.wheel(1);
        assert_eq!(s.offset, 3);
        s.wheel(2);
        assert_eq!(s.offset, 9);
        s.wheel(-1);
        assert_eq!(s.offset, 6);
        s.wheel(-100);
        assert_eq!(s.offset, 0);
    }

    #[test]
    fn a_page_is_a_viewport_and_home_and_end_go_to_the_ends() {
        let mut s = Scroll::default();
        s.report(30, 25, 5, 15);
        s.page(1);
        assert_eq!(s.offset, 30);
        s.page(5);
        assert_eq!(s.offset, s.max_offset());
        s.to_start();
        assert_eq!(s.offset, 0);
        s.to_end();
        assert_eq!(s.offset, s.max_offset());
    }

    #[test]
    fn clipping_gives_the_rows_of_an_item_that_show() {
        let mut s = grid();
        s.by(5);
        // The first row of cards: its top five rows are above the viewport.
        let at = |skip, rows, at| Some(Clip { skip, rows, at });
        assert_eq!(s.clip(0, 15), at(5, 10, 0));
        // The second row is whole.
        assert_eq!(s.clip(15, 15), at(0, 15, 10));
        // The third shows its top five rows at the bottom.
        assert_eq!(s.clip(30, 15), at(0, 5, 25));
        s.by(10);
        assert_eq!(s.clip(0, 15), None, "scrolled right off");
    }

    #[test]
    fn the_visible_items_are_those_with_a_row_in_view() {
        let mut s = grid();
        assert_eq!(s.visible_items(12), 0..10);
        s.by(5);
        assert_eq!(s.visible_items(12), 0..12);
        s.by(10);
        assert_eq!(s.visible_items(12), 5..12);
    }

    #[test]
    fn moving_the_selection_scrolls_just_enough_to_show_it_whole() {
        let mut s = grid();
        s.wheel(1); // offset 3
        s.sync(0); // already "looked at": nothing moves
        assert_eq!(s.offset, 3);
        s.sync(7); // second row: 15..30 is inside 3..33
        assert_eq!(s.offset, 3);
        s.sync(11); // third row, 30..45: the viewport must end at 45
        assert_eq!(s.offset, 15);
        s.sync(2); // back to the first row
        assert_eq!(s.offset, 0);
    }

    #[test]
    fn pointing_at_an_item_does_not_scroll_it_into_view() {
        let mut s = grid();
        s.look(11);
        s.sync(11);
        assert_eq!(s.offset, 0);
        s.sync(10);
        assert_eq!(s.offset, 15, "a key moving the selection does");
    }

    #[test]
    fn a_tall_item_in_a_short_viewport_is_shown_from_its_top() {
        let mut s = Scroll::default();
        s.report(10, 4, 1, 15);
        s.reveal_item(2);
        assert_eq!(s.offset, 30);
    }

    #[test]
    fn nothing_scrolls_before_a_screen_has_reported() {
        let mut s = Scroll::default();
        s.wheel(3);
        s.reveal_item(9);
        assert_eq!((s.offset, s.visible_items(5)), (0, 0..0));
        assert_eq!(s.page_items(), 1);
    }

    #[test]
    fn following_a_new_key_reveals_it_once() {
        let mut s = Scroll::default();
        s.report(10, 100, 1, 1);
        s.follow(5, 50, 3);
        assert_eq!(s.offset, 43);
        s.by(-20);
        s.follow(5, 50, 3);
        assert_eq!(s.offset, 23, "the same key again leaves a scroll alone");
        s.follow(6, 0, 3);
        assert_eq!(s.offset, 0);
    }

    #[test]
    fn reset_forgets_the_followed_key() {
        let mut s = Scroll::default();
        s.report(10, 100, 1, 1);
        s.follow(1, 50, 3);
        s.reset();
        s.follow(1, 50, 3);
        assert_eq!(s.offset, 43);
    }

    #[test]
    fn reset_goes_back_to_the_top_and_keeps_the_size() {
        let mut s = grid();
        s.wheel(2);
        s.reset();
        assert_eq!((s.offset, s.view()), (0, 30));
    }
}
