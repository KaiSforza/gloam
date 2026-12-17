//! Ancients: figures met at the start of each act, who offer a choice of
//! boons. Each has a different style of offer.

use crate::card::CardId;
use crate::relic::RelicId;
use crate::run::Run;
use crate::seed::Rng;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ancient {
    /// Plain gifts: three relics, take one.
    Lamplighter,
    /// Bargains: powerful relics that cost max HP.
    Gravewarden,
    /// Mends and reshapes: healing, max HP, deck changes.
    Ashweather,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Boon {
    Relic(RelicId),
    /// A relic in exchange for max HP.
    Bargain {
        relic: RelicId,
        max_hp_loss: i32,
    },
    MaxHp(i32),
    HealFull,
    /// Remove `count` copies of `card` from the deck.
    RemoveCards {
        card: CardId,
        count: u32,
    },
    GainCard(CardId),
}

pub const OFFER_COUNT: usize = 3;

impl Ancient {
    pub const ALL: [Ancient; 3] = [
        Ancient::Lamplighter,
        Ancient::Gravewarden,
        Ancient::Ashweather,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Ancient::Lamplighter => "Orrin the Lamplighter",
            Ancient::Gravewarden => "Sethe, Gravewarden",
            Ancient::Ashweather => "Mother Ashweather",
        }
    }

    pub fn greeting(self) -> &'static str {
        match self {
            Ancient::Lamplighter => "Take a light, wanderer. The Mire is dark.",
            Ancient::Gravewarden => "Everything has a price. Name yours.",
            Ancient::Ashweather => "Sit, child. Let me see what can be mended.",
        }
    }

    /// Every boon this ancient can offer (before filtering by availability).
    pub fn pool(self) -> Vec<Boon> {
        match self {
            Ancient::Lamplighter => RelicId::OFFERABLE.iter().map(|&r| Boon::Relic(r)).collect(),
            Ancient::Gravewarden => vec![
                Boon::Bargain {
                    relic: RelicId::RustedSpur,
                    max_hp_loss: 6,
                },
                Boon::Bargain {
                    relic: RelicId::MourningVeil,
                    max_hp_loss: 5,
                },
                Boon::Bargain {
                    relic: RelicId::AdderFang,
                    max_hp_loss: 8,
                },
                Boon::Bargain {
                    relic: RelicId::MarrowBead,
                    max_hp_loss: 4,
                },
            ],
            Ancient::Ashweather => vec![
                Boon::HealFull,
                Boon::MaxHp(10),
                Boon::RemoveCards {
                    card: CardId::Cut,
                    count: 2,
                },
                Boon::RemoveCards {
                    card: CardId::Shroud,
                    count: 2,
                },
                Boon::GainCard(CardId::VenomKiss),
                Boon::GainCard(CardId::Gale),
                Boon::GainCard(CardId::Flurry),
            ],
        }
    }

    /// Up to [`OFFER_COUNT`] distinct boons the run can actually take.
    pub fn roll_offers(self, run: &Run, rng: &mut Rng) -> Vec<Boon> {
        let mut pool: Vec<Boon> = self
            .pool()
            .into_iter()
            .filter(|b| b.available(run))
            .collect();
        rng.shuffle(&mut pool);
        pool.truncate(OFFER_COUNT);
        pool
    }
}

impl Boon {
    pub fn name(self) -> String {
        match self {
            Boon::Relic(r) | Boon::Bargain { relic: r, .. } => r.name().to_string(),
            Boon::MaxHp(n) => format!("+{n} Max HP"),
            Boon::HealFull => "Full Heal".to_string(),
            Boon::RemoveCards { card, count } => format!("Remove {count} {}", card.def().name),
            Boon::GainCard(c) => format!("Gain {}", c.def().name),
        }
    }

    pub fn description(self) -> String {
        match self {
            Boon::Relic(r) => r.description().to_string(),
            Boon::Bargain { relic, max_hp_loss } => {
                format!("{} Lose {max_hp_loss} max HP.", relic.description())
            }
            Boon::MaxHp(n) => format!("Gain {n} max HP and heal that much."),
            Boon::HealFull => "Heal to full HP.".to_string(),
            Boon::RemoveCards { card, count } => {
                format!(
                    "Remove {count} copies of {} from your deck.",
                    card.def().name
                )
            }
            Boon::GainCard(c) => format!("Add {} to your deck.", c.def().name),
        }
    }

    /// Whether the run can take this boon right now.
    pub fn available(self, run: &Run) -> bool {
        match self {
            Boon::Relic(r) => !run.relics.contains(&r),
            Boon::Bargain { relic, max_hp_loss } => {
                !run.relics.contains(&relic) && run.max_hp > max_hp_loss + 10
            }
            Boon::MaxHp(_) | Boon::GainCard(_) => true,
            Boon::HealFull => run.hp < run.max_hp,
            Boon::RemoveCards { card, count } => {
                run.deck.iter().filter(|&&c| c == card).count() >= count as usize
            }
        }
    }
}
