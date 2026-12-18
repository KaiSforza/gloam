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
    const ALL: [CardSort; 5] = [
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

const KINDS: [CardKind; 5] = [
    CardKind::Attack,
    CardKind::Skill,
    CardKind::Power,
    CardKind::StatusCard,
    CardKind::Curse,
];

const RARITIES: [CardRarity; 7] = [
    CardRarity::Starter,
    CardRarity::Common,
    CardRarity::Uncommon,
    CardRarity::Rare,
    CardRarity::Special,
    CardRarity::Status,
    CardRarity::Curse,
];

pub fn kind_label(kind: CardKind) -> &'static str {
    crate::widgets::kind_name(kind)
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
mod tests {
    use super::*;
    use gloam_core::card::CardId;

    fn refs(ids: &[CardId]) -> Vec<CardRef> {
        ids.iter().map(|&id| CardRef::new(id)).collect()
    }

    #[test]
    fn the_default_view_changes_nothing() {
        let cards = refs(&[CardId::Shroud, CardId::Cut, CardId::Shroud]);
        assert_eq!(CardView::default().apply(cards.clone()), cards);
    }

    #[test]
    fn sorting_by_name_puts_equal_cards_together() {
        let view = CardView {
            sort: CardSort::Name,
            ..CardView::default()
        };
        let sorted = view.apply(refs(&[CardId::Shroud, CardId::Cut, CardId::Shroud]));
        assert_eq!(sorted, refs(&[CardId::Cut, CardId::Shroud, CardId::Shroud]));
    }

    #[test]
    fn filters_narrow_by_type_and_rarity() {
        let all: Vec<CardRef> = CardId::ALL.iter().map(|&id| CardRef::new(id)).collect();
        let attacks = CardView {
            kind: Some(CardKind::Attack),
            ..CardView::default()
        }
        .apply(all.clone());
        assert!(!attacks.is_empty() && attacks.len() < all.len());
        assert!(attacks.iter().all(|c| c.def().kind == CardKind::Attack));
        let rares = CardView {
            rarity: Some(CardRarity::Rare),
            ..CardView::default()
        }
        .apply(all);
        assert!(rares.iter().all(|c| c.id.rarity() == CardRarity::Rare));
    }

    #[test]
    fn each_option_steps_through_everything_and_back_to_all() {
        let mut v = CardView::default();
        for _ in 0..KINDS.len() {
            v.cycle_kind();
            assert!(v.kind.is_some());
        }
        v.cycle_kind();
        assert_eq!(v.kind, None);
        for _ in 0..CardSort::ALL.len() {
            v.cycle_sort();
        }
        assert_eq!(v.sort, CardSort::Default);
    }

    #[test]
    fn labels_say_what_is_set() {
        let mut v = CardView::default();
        assert_eq!(v.label(1), ("Type: All".to_string(), false));
        v.cycle_kind();
        assert_eq!(v.label(1), ("Type: Attack".to_string(), true));
    }
}
