use super::*;

#[test]
fn every_keyword_has_a_name_and_an_explanation() {
    for k in Keyword::ALL {
        assert!(!k.name().is_empty() && k.explain().len() > 20, "{k:?}");
    }
    let mut names: Vec<_> = Keyword::ALL.iter().map(|k| k.name()).collect();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), Keyword::ALL.len());
}

#[test]
fn words_found_in_text_are_split_out_and_rejoin_losslessly() {
    let text = "Deal 4 damage. Apply 2 Weak to ALL enemies. If discarded: Gain 1 Energy. Exhaust.";
    let parts = split_keywords(text);
    let joined: String = parts.iter().map(|(_, s)| s.as_str()).collect();
    assert_eq!(joined, text);
    let kws: Vec<Keyword> = parts.iter().filter_map(|(k, _)| *k).collect();
    assert_eq!(
        kws,
        vec![
            Keyword::Weak,
            Keyword::Discard,
            Keyword::Energy,
            Keyword::Exhaust
        ]
    );
}

#[test]
fn only_whole_words_match() {
    // "Poisoned" and "Blocks" are not the keywords.
    let parts = split_keywords("Poisoned Blocks Weakest");
    assert!(parts.iter().all(|(k, _)| k.is_none()));
    let parts = split_keywords("Block.");
    assert_eq!(parts[0], (Some(Keyword::Block), "Block".to_string()));
}

#[test]
fn status_keywords_match_status_names() {
    for s in [
        Status::Weak,
        Status::Vulnerable,
        Status::Frail,
        Status::Strength,
        Status::Dexterity,
        Status::Poison,
    ] {
        assert_eq!(Keyword::of_status(s).unwrap().name(), s.name());
    }
    assert_eq!(Keyword::of_status(Status::Miasma), None);
}

#[test]
fn the_game_words_cards_use_are_all_keywords() {
    use crate::card::{CardId, CardRef};
    let words = |id: CardId| -> Vec<Keyword> { CardRef::new(id).def().keywords() };
    assert!(words(CardId::Kindling).contains(&Keyword::Energized));
    assert!(words(CardId::Kindling).contains(&Keyword::Draw));
    assert!(words(CardId::BrambleVeil).contains(&Keyword::Thorns));
    assert!(words(CardId::SeedBed).contains(&Keyword::Grow));
    assert!(words(CardId::MushJab).contains(&Keyword::Mush));
    assert!(words(CardId::MushroomMilk).contains(&Keyword::Heal));
    // A grown Mush is just "Grow 2": the word explains itself.
    assert_eq!(CardRef::new(CardId::SeedBed).def().description(), "Grow 2.");
}

#[test]
fn debuffs_are_marked() {
    assert!(Keyword::Weak.is_debuff() && Keyword::Poison.is_debuff());
    assert!(!Keyword::Block.is_debuff() && !Keyword::Exhaust.is_debuff());
}
