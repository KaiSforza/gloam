use super::*;
use crate::relic::Rarity;

#[test]
fn characters_have_their_own_energy() {
    assert_eq!(Character::Haunter.base_energy(), 3);
    assert_eq!(Character::Keeper.base_energy(), 2);
}

#[test]
fn every_character_starts_with_its_own_twelve_cards_and_relic() {
    for ch in Character::ALL {
        assert_eq!(ch.spec().id(), ch);
        let deck = ch.starter_deck();
        assert_eq!(deck.len(), 12, "{ch:?}");
        assert!(deck.iter().all(|c| c.character() == Some(ch)), "{ch:?}");
        let relic = ch.starter_relic();
        assert_eq!(relic.rarity(), Rarity::Starter, "{ch:?}");
        assert_eq!(relic.character(), Some(ch), "{ch:?}");
        assert!(!ch.name().is_empty() && !ch.tagline().is_empty());
    }
}
