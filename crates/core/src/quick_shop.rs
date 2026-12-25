//! Quick Play's free shop: six different offers, of which you may take three.
//!
//! Nothing costs gold. An offer that cannot be used (an upgrade with nothing to upgrade,
//! incense with every slot full, removal with only Eternal cards) is never drawn, so the
//! shop may show fewer than [`SHOP_OFFERS`].

use crate::card::{CardRarity, CardRef};
use crate::incense::IncenseId;
use crate::quick::SHOP_OFFERS;
use crate::relic::{Rarity, RelicId, roll_relic_where};
use crate::rewards::{CARD_CHOICES, roll_cards_of};
use crate::run::Run;
use crate::seed::Rng;
use crate::shop::sellable;

/// Max HP the Vitality offer adds (and heals).
pub const VITALITY: i32 = 8;
/// Uncommon cards the Two Cards offer adds.
pub const TWO_CARDS: usize = 2;

/// What an offer gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum OfferKind {
    /// One uncommon or rare relic.
    Relic,
    /// Pick 1 of 3 rare cards.
    RareCards,
    /// Two uncommon cards, both added.
    TwoCards,
    /// One random upgradable card is upgraded.
    RandomUpgrade,
    /// Choose a card to upgrade.
    PickUpgrade,
    /// Choose a card to remove.
    Removal,
    /// One random incense.
    Incense,
    /// Heal to full.
    Heal,
    /// +8 max HP and heal 8.
    Vitality,
}

impl OfferKind {
    pub const ALL: [OfferKind; 9] = [
        OfferKind::Relic,
        OfferKind::RareCards,
        OfferKind::TwoCards,
        OfferKind::RandomUpgrade,
        OfferKind::PickUpgrade,
        OfferKind::Removal,
        OfferKind::Incense,
        OfferKind::Heal,
        OfferKind::Vitality,
    ];

    pub fn name(self) -> &'static str {
        match self {
            OfferKind::Relic => "Random relic",
            OfferKind::RareCards => "Rare card choice",
            OfferKind::TwoCards => "Two cards",
            OfferKind::RandomUpgrade => "Random upgrade",
            OfferKind::PickUpgrade => "Pick an upgrade",
            OfferKind::Removal => "Remove a card",
            OfferKind::Incense => "Incense",
            OfferKind::Heal => "Heal",
            OfferKind::Vitality => "Vitality",
        }
    }

    /// Whether taking it needs a card of your deck chosen.
    pub fn needs_deck_card(self) -> bool {
        matches!(self, OfferKind::PickUpgrade | OfferKind::Removal)
    }
}

/// One offer on the shelf. `relic`, `incense` and `cards` are what its kind rolled.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Offer {
    pub kind: OfferKind,
    pub taken: bool,
    pub relic: Option<RelicId>,
    pub incense: Option<IncenseId>,
    pub cards: Vec<CardRef>,
}

impl Offer {
    fn new(kind: OfferKind) -> Offer {
        Offer {
            kind,
            taken: false,
            relic: None,
            incense: None,
            cards: Vec::new(),
        }
    }
}

/// The free shop: the offers and how many have been taken.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct QuickShop {
    pub offers: Vec<Offer>,
    /// Offers taken so far (a rare-card choice counts as soon as it is opened).
    pub taken: usize,
}

impl QuickShop {
    /// Stock the shop for `run`: shuffle the kinds, then keep the first
    /// [`SHOP_OFFERS`] that can be used right now.
    pub fn roll(run: &Run, rng: &mut Rng) -> QuickShop {
        let mut kinds = OfferKind::ALL;
        rng.shuffle(&mut kinds);
        let offers = kinds
            .into_iter()
            .filter_map(|kind| roll_offer(run, kind, rng))
            .take(SHOP_OFFERS)
            .collect();
        QuickShop { offers, taken: 0 }
    }
}

/// The offer of `kind`, or `None` if it cannot be used by `run`.
fn roll_offer(run: &Run, kind: OfferKind, rng: &mut Rng) -> Option<Offer> {
    let mut offer = Offer::new(kind);
    match kind {
        OfferKind::Relic => {
            offer.relic = Some(roll_relic_where(run.character, &run.relics, rng, |r| {
                matches!(r.rarity(), Rarity::Uncommon | Rarity::Rare) && sellable(r)
            })?);
        }
        OfferKind::RareCards => {
            let cards = roll_cards_of(CardRarity::Rare, run.character, CARD_CHOICES, rng);
            if cards.is_empty() {
                return None;
            }
            offer.cards = cards.into_iter().map(CardRef::new).collect();
        }
        OfferKind::TwoCards => {
            let cards = roll_cards_of(CardRarity::Uncommon, run.character, TWO_CARDS, rng);
            if cards.len() < TWO_CARDS {
                return None;
            }
            offer.cards = cards.into_iter().map(CardRef::new).collect();
        }
        OfferKind::RandomUpgrade | OfferKind::PickUpgrade => {
            if !run.has_upgradable_card() {
                return None;
            }
        }
        OfferKind::Removal => {
            if !run.deck.iter().any(|c| c.removable()) {
                return None;
            }
        }
        OfferKind::Incense => {
            if !run.incense_has_room() {
                return None;
            }
            offer.incense = Some(IncenseId::roll(run.character, rng));
        }
        OfferKind::Heal | OfferKind::Vitality => {}
    }
    Some(offer)
}

#[cfg(test)]
mod tests;
