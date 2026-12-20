//! Relics that change what you are offered and what is upgraded.

use super::*;
use crate::card::{CardId, CardRarity};
use crate::rewards::{CardOdds, roll_cards_boosted};

fn run() -> Run {
    let mut r = Run::new("K7QM-X2PA".parse().unwrap());
    r.offers.clear();
    r
}

fn upgraded_of(r: &Run, kind: CardKind) -> usize {
    r.deck
        .iter()
        .filter(|c| c.upgraded && c.def().kind == kind)
        .count()
}

#[test]
fn masons_chisel_upgrades_two_skills_and_nothing_else() {
    let mut r = run();
    r.gain_relic(RelicId::MasonsChisel);
    assert_eq!(upgraded_of(&r, CardKind::Skill), 2);
    assert_eq!(upgraded_of(&r, CardKind::Attack), 0);
}

#[test]
fn smiths_anvil_upgrades_two_attacks_and_nothing_else() {
    let mut r = run();
    r.gain_relic(RelicId::SmithsAnvil);
    assert_eq!(upgraded_of(&r, CardKind::Attack), 2);
    assert_eq!(upgraded_of(&r, CardKind::Skill), 0);
}

#[test]
fn the_coins_upgrade_what_there_is_when_there_are_fewer_than_two() {
    let mut r = run();
    r.deck = vec![CardRef::new(CardId::Cut), CardRef::new(CardId::Shroud)];
    r.gain_relic(RelicId::SmithsAnvil);
    assert_eq!(upgraded_of(&r, CardKind::Attack), 1);
    r.gain_relic(RelicId::MasonsChisel);
    assert_eq!(upgraded_of(&r, CardKind::Skill), 1);
}

#[test]
fn the_same_run_upgrades_the_same_cards() {
    let (mut a, mut b) = (run(), run());
    a.gain_relic(RelicId::SmithsAnvil);
    b.gain_relic(RelicId::SmithsAnvil);
    assert_eq!(a.deck, b.deck);
}

#[test]
fn hearth_tongs_upgrade_a_random_card_when_you_rest() {
    let mut r = run();
    r.gain_relic(RelicId::HearthTongs);
    assert_eq!(r.deck.iter().filter(|c| c.upgraded).count(), 0);
    r.room = Some(Room::Rest);
    r.hp = 10;
    r.rest_heal().unwrap();
    assert_eq!(r.deck.iter().filter(|c| c.upgraded).count(), 1);
}

#[test]
fn upgrading_instead_of_resting_does_not_trigger_the_tongs() {
    let mut r = run();
    r.gain_relic(RelicId::HearthTongs);
    r.room = Some(Room::Rest);
    r.rest_upgrade(0).unwrap();
    assert_eq!(r.deck.iter().filter(|c| c.upgraded).count(), 1);
}

#[test]
fn a_rest_without_the_tongs_upgrades_nothing() {
    let mut r = run();
    r.room = Some(Room::Rest);
    r.hp = 10;
    r.rest_heal().unwrap();
    assert!(r.deck.iter().all(|c| !c.upgraded));
}

#[test]
fn anvil_tooth_doubles_the_chance_of_an_upgraded_offer() {
    assert_eq!(CardOdds::for_relics(&[]).upgraded_percent, 25);
    assert_eq!(
        CardOdds::for_relics(&[RelicId::AnvilTooth]).upgraded_percent,
        50
    );
    let count = |relics: &[RelicId]| {
        let mut upgraded = 0;
        for n in 0..300u64 {
            let mut rng = Seed::from_bits(n).stream(Stream::Rewards);
            let rw = Rewards::roll(RoomKind::Normal, Character::Haunter, relics, &mut rng);
            upgraded += rw.cards.unwrap().iter().filter(|c| c.upgraded).count();
        }
        upgraded
    };
    let (plain, toothed) = (count(&[]), count(&[RelicId::AnvilTooth]));
    assert!(toothed > plain * 3 / 2, "{plain} vs {toothed}");
}

#[test]
fn prospectors_lens_makes_rare_cards_twice_as_likely() {
    assert_eq!(
        CardOdds::for_relics(&[RelicId::ProspectorsLens]).rare_boost,
        2
    );
    let rares = |boost: u32| {
        let mut rares = 0;
        for n in 0..1500u64 {
            let mut rng = Seed::from_bits(n).stream(Stream::Rewards);
            let cards =
                roll_cards_boosted(RoomKind::Normal, Character::Haunter, 3, boost, &mut rng);
            rares += cards
                .iter()
                .filter(|c| c.rarity() == CardRarity::Rare)
                .count();
        }
        rares
    };
    let (plain, boosted) = (rares(1), rares(2));
    assert!(boosted > plain * 3 / 2, "{plain} vs {boosted}");
}

#[test]
fn a_boss_still_offers_only_rares_with_the_lens() {
    let mut rng = Seed::from_bits(5).stream(Stream::Rewards);
    let cards = roll_cards_boosted(RoomKind::Boss, Character::Haunter, 3, 2, &mut rng);
    assert!(cards.iter().all(|c| c.rarity() == CardRarity::Rare));
}
