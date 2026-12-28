use super::card;
use crate::widgets::CARD_W;
use gloam_core::card::CardId;

#[test]
fn every_card_has_art_that_fits_the_face() {
    for id in CardId::ALL {
        let art = card(id);
        assert!(
            art.iter().any(|l| !l.trim().is_empty()),
            "{id:?} has no art"
        );
        for line in art {
            assert!(
                line.chars().count() <= (CARD_W - 2) as usize,
                "{id:?}: {line}"
            );
        }
    }
}

/// The tables match the art the cards carried before it left the core crate.
#[test]
fn card_art_matches_the_recorded_copy() {
    let golden = include_str!("../../tests/golden/card_art.txt");
    let mut lines = golden.lines();
    let mut seen = 0;
    while let Some(name) = lines.next() {
        let id = CardId::ALL
            .into_iter()
            .find(|id| format!("{id:?}") == name)
            .unwrap_or_else(|| panic!("recorded card {name} is gone"));
        let want: Vec<String> = (0..5).map(|_| lines.next().unwrap().to_string()).collect();
        let got: Vec<String> = card(id).iter().map(|r| format!("{r:?}")).collect();
        assert_eq!(got, want, "{id:?}");
        seen += 1;
    }
    assert_eq!(seen, CardId::ALL.len(), "every card is recorded");
}
