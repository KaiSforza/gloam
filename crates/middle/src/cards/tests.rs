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
