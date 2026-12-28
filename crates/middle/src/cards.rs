//! Filtering and sorting the cards in the library and the deck viewer.

use gloam_core::card::{CardKind, CardRarity, CardRef};

/// What the cards are ordered by.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CardSort {
    /// As they come: the game's order in the library, the deck's order in a
    /// deck.
    #[default]
    Default,
    Name,
    Cost,
    Type,
    Rarity,
}

impl CardSort {
    pub(crate) const ALL: [CardSort; 5] = [
        CardSort::Default,
        CardSort::Name,
        CardSort::Cost,
        CardSort::Type,
        CardSort::Rarity,
    ];

    pub fn name(self) -> &'static str {
        match self {
            CardSort::Default => "Default",
            CardSort::Name => "Name",
            CardSort::Cost => "Cost",
            CardSort::Type => "Type",
            CardSort::Rarity => "Rarity",
        }
    }
}

pub(crate) const KINDS: [CardKind; 5] = [
    CardKind::Attack,
    CardKind::Skill,
    CardKind::Power,
    CardKind::StatusCard,
    CardKind::Curse,
];

pub(crate) const RARITIES: [CardRarity; 7] = [
    CardRarity::Starter,
    CardRarity::Common,
    CardRarity::Uncommon,
    CardRarity::Rare,
    CardRarity::Special,
    CardRarity::Status,
    CardRarity::Curse,
];

pub fn kind_label(kind: CardKind) -> &'static str {
    match kind {
        CardKind::Attack => "Attack",
        CardKind::Skill => "Skill",
        CardKind::Power => "Power",
        CardKind::StatusCard => "Status",
        CardKind::Curse => "Curse",
    }
}

pub fn rarity_label(rarity: CardRarity) -> &'static str {
    match rarity {
        CardRarity::Starter => "Starter",
        CardRarity::Common => "Common",
        CardRarity::Uncommon => "Uncommon",
        CardRarity::Rare => "Rare",
        CardRarity::Special => "Special",
        CardRarity::Status => "Status",
        CardRarity::Curse => "Curse",
    }
}

fn kind_rank(kind: CardKind) -> usize {
    KINDS.iter().position(|k| *k == kind).unwrap_or(0)
}

fn rarity_rank(rarity: CardRarity) -> usize {
    RARITIES.iter().position(|r| *r == rarity).unwrap_or(0)
}

/// Show every card upgraded (the viewers' `u`). What a card costs now is for the card as
/// it is, so that note goes.
pub fn show_upgraded(items: &mut [(CardRef, Option<i32>)]) {
    for (card, cost) in items {
        card.upgraded = true;
        *cost = None;
    }
}

/// How the cards on show are narrowed and ordered.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CardView {
    pub sort: CardSort,
    /// Only this type of card, if set.
    pub kind: Option<CardKind>,
    /// Only this rarity, if set.
    pub rarity: Option<CardRarity>,
}

/// The step after `current` in `all`, with "everything" (`None`) before the
/// first and after the last.
pub(crate) fn next_of<T: Copy + PartialEq>(all: &[T], current: Option<T>) -> Option<T> {
    match current {
        None => all.first().copied(),
        Some(c) => {
            let at = all.iter().position(|x| *x == c).unwrap_or(0);
            all.get(at + 1).copied()
        }
    }
}

impl CardView {
    pub fn cycle_sort(&mut self) {
        let at = CardSort::ALL
            .iter()
            .position(|s| *s == self.sort)
            .unwrap_or(0);
        self.sort = CardSort::ALL[(at + 1) % CardSort::ALL.len()];
    }

    pub fn cycle_kind(&mut self) {
        self.kind = next_of(&KINDS, self.kind);
    }

    pub fn cycle_rarity(&mut self) {
        self.rarity = next_of(&RARITIES, self.rarity);
    }

    /// Step option `which` (0 sort, 1 type, 2 rarity).
    pub fn cycle(&mut self, which: usize) {
        match which {
            0 => self.cycle_sort(),
            1 => self.cycle_kind(),
            _ => self.cycle_rarity(),
        }
    }

    /// The label for option `which`, and whether it narrows or reorders.
    pub fn label(&self, which: usize) -> (String, bool) {
        match which {
            0 => (
                format!("Sort: {}", self.sort.name()),
                self.sort != CardSort::Default,
            ),
            1 => (
                format!("Type: {}", self.kind.map_or("All", kind_label)),
                self.kind.is_some(),
            ),
            _ => (
                format!("Rarity: {}", self.rarity.map_or("All", rarity_label)),
                self.rarity.is_some(),
            ),
        }
    }

    /// Keep what matches, in the chosen order (equal cards keep their order).
    pub fn apply(&self, cards: Vec<CardRef>) -> Vec<CardRef> {
        let mut cards: Vec<CardRef> = cards
            .into_iter()
            .filter(|c| self.kind.is_none_or(|k| c.def().kind == k))
            .filter(|c| self.rarity.is_none_or(|r| c.id.rarity() == r))
            .collect();
        let name = |c: &CardRef| (c.id.def().name, c.upgraded);
        match self.sort {
            CardSort::Default => {}
            CardSort::Name => cards.sort_by_key(name),
            CardSort::Cost => cards.sort_by_key(|c| {
                let d = c.def();
                (d.unplayable, d.cost, name(c))
            }),
            CardSort::Type => cards.sort_by_key(|c| (kind_rank(c.def().kind), name(c))),
            CardSort::Rarity => cards.sort_by_key(|c| (rarity_rank(c.id.rarity()), name(c))),
        }
        cards
    }
}

#[cfg(test)]
mod tests;
