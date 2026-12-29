//! The pop-up that shows cards being upgraded outside a fight: one card at a time, the
//! card as it was, a flash, then the card as it is. Pure state and timing; it is driven by
//! the app's clock (`App::tick`), so a test steps it without sleeping.

use crate::anim::AnimSpeed;
use gloam_middle::event::UpgradedCard;
use std::collections::VecDeque;

/// How long the plain card shows before the flash, at normal speed.
pub const SHOW_MS: u64 = 450;
/// How long the flash lasts.
pub const FLASH_MS: u64 = 400;
/// How long the upgraded card holds before the next one plays.
pub const HOLD_MS: u64 = 550;
/// A whole card.
pub const CARD_MS: u64 = SHOW_MS + FLASH_MS + HOLD_MS;

/// Where the current card is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// The card as it was.
    Before,
    /// Sparkling; `per_mille` is how far through the flash (0 to 1000).
    Flash { per_mille: u32 },
    /// The card as it is now, with what changed marked.
    After,
}

#[derive(Clone, Debug)]
pub struct UpgradePop {
    queue: VecDeque<UpgradedCard>,
    /// How many cards the pop-up has shown or will, for "2/3".
    total: usize,
    /// The app clock when the current card began.
    t0: u64,
}

impl UpgradePop {
    pub fn new(cards: Vec<UpgradedCard>, now: u64) -> UpgradePop {
        UpgradePop {
            total: cards.len(),
            queue: cards.into(),
            t0: now,
        }
    }

    /// More cards arrived while it plays: they go to the back.
    pub fn extend(&mut self, cards: Vec<UpgradedCard>) {
        self.total += cards.len();
        self.queue.extend(cards);
    }

    pub fn current(&self) -> Option<UpgradedCard> {
        self.queue.front().copied()
    }

    /// The place of the current card in the whole, from 1.
    pub fn position(&self) -> (usize, usize) {
        (self.total - self.queue.len() + 1, self.total)
    }

    pub fn is_done(&self) -> bool {
        self.queue.is_empty()
    }

    /// A key press: on to the next card.
    pub fn skip_one(&mut self, now: u64) {
        self.queue.pop_front();
        self.t0 = now;
    }

    /// Esc: all of them.
    pub fn skip_all(&mut self) {
        self.queue.clear();
    }

    /// Move on past the cards whose time is up.
    pub fn tick(&mut self, now: u64, speed: AnimSpeed) {
        let each = scaled(CARD_MS, speed);
        while !self.queue.is_empty() && now.saturating_sub(self.t0) >= each {
            self.queue.pop_front();
            self.t0 += each;
        }
    }

    /// Where the current card is at `now`.
    pub fn phase(&self, now: u64, speed: AnimSpeed) -> Phase {
        let t = now.saturating_sub(self.t0);
        let (show, flash) = (scaled(SHOW_MS, speed), scaled(FLASH_MS, speed));
        if t < show {
            Phase::Before
        } else if t < show + flash {
            Phase::Flash {
                per_mille: ((t - show) * 1000 / flash) as u32,
            }
        } else {
            Phase::After
        }
    }
}

fn scaled(ms: u64, speed: AnimSpeed) -> u64 {
    ((ms as f32 * speed.scale()).round() as u64).max(1)
}

/// Which words of the upgraded card's rules text differ from the card as it was, as a flag
/// per word in reading order (words split on spaces, as the card widget wraps them). A
/// presentation aid: the card's own text is compared, not any rule.
pub fn changed_words(
    before: &[gloam_core::card::Segment],
    after: &[gloam_core::card::Segment],
) -> Vec<bool> {
    use gloam_core::card::Segment;
    let same_shape = before.len() == after.len();
    let mut out: Vec<bool> = Vec::new();
    // Characters of the text with whether each belongs to a changed piece.
    let mut flat: Vec<(char, bool)> = Vec::new();
    for (i, seg) in after.iter().enumerate() {
        let changed = if same_shape {
            before[i] != *seg
        } else {
            !before.contains(seg)
        };
        let text = match seg {
            Segment::Text(t) | Segment::Keyword(_, t) => t.clone(),
            Segment::Number { shown, .. } => shown.to_string(),
        };
        flat.extend(text.chars().map(|c| (c, changed)));
    }
    let mut word_changed = false;
    let mut in_word = false;
    for (c, changed) in flat {
        if c == ' ' {
            if in_word {
                out.push(word_changed);
            }
            in_word = false;
            word_changed = false;
        } else {
            in_word = true;
            word_changed |= changed;
        }
    }
    if in_word {
        out.push(word_changed);
    }
    out
}
