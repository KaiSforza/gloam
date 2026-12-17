//! Ancients: figures met at the start of each act, who offer a choice of
//! boons. Each has a different style of offer.
//!
//! For now ancients offer plain choices (gold, HP, deck changes). Relic boons
//! exist in [`Boon`] but are not in any pool yet.

use crate::card::CardId;
use crate::relic::RelicId;
use crate::run::Run;
use crate::seed::Rng;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ancient {
    /// Gifts: gold, max HP, a new card or a thinner deck.
    Lamplighter,
    /// Bargains: give up max HP for gold or a card.
    Gravewarden,
    /// Mends and reshapes: healing, max HP, thinning the deck.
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
    Gold(i32),
    MaxHp(i32),
    HealFull,
    /// Remove `count` copies of `card` from the deck.
    RemoveCards {
        card: CardId,
        count: u32,
    },
    GainCard(CardId),
    MaxHpForGold {
        max_hp_loss: i32,
        gold: i32,
    },
    MaxHpForCard {
        max_hp_loss: i32,
        card: CardId,
    },
}

pub const OFFER_COUNT: usize = 3;

/// Max HP can't be bargained below this.
const MIN_MAX_HP: i32 = 10;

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
            Ancient::Lamplighter => vec![
                Boon::Gold(100),
                Boon::MaxHp(8),
                Boon::GainCard(CardId::VenomKiss),
                Boon::GainCard(CardId::Flurry),
                Boon::GainCard(CardId::Gale),
                Boon::RemoveCards {
                    card: CardId::Cut,
                    count: 1,
                },
            ],
            Ancient::Gravewarden => vec![
                Boon::MaxHpForGold {
                    max_hp_loss: 7,
                    gold: 160,
                },
                Boon::MaxHpForGold {
                    max_hp_loss: 4,
                    gold: 90,
                },
                Boon::MaxHpForCard {
                    max_hp_loss: 6,
                    card: CardId::Gale,
                },
                Boon::MaxHpForCard {
                    max_hp_loss: 6,
                    card: CardId::Flurry,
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
            Boon::Gold(n) => format!("{n} Gold"),
            Boon::MaxHp(n) => format!("+{n} Max HP"),
            Boon::HealFull => "Full Heal".to_string(),
            Boon::RemoveCards { card, count } => format!("Remove {count} {}", card.def().name),
            Boon::GainCard(c) => format!("Gain {}", c.def().name),
            Boon::MaxHpForGold { gold, .. } => format!("Sell blood: {gold} Gold"),
            Boon::MaxHpForCard { card, .. } => format!("Sell blood: {}", card.def().name),
        }
    }

    pub fn description(self) -> String {
        match self {
            Boon::Relic(r) => r.description().to_string(),
            Boon::Bargain { relic, max_hp_loss } => {
                format!("{} Lose {max_hp_loss} max HP.", relic.description())
            }
            Boon::Gold(n) => format!("Gain {n} gold."),
            Boon::MaxHp(n) => format!("Gain {n} max HP and heal that much."),
            Boon::HealFull => "Heal to full HP.".to_string(),
            Boon::RemoveCards { card, count } => {
                let copies = if count == 1 { "copy" } else { "copies" };
                format!(
                    "Remove {count} {copies} of {} from your deck.",
                    card.def().name
                )
            }
            Boon::GainCard(c) => format!("Add {} to your deck.", c.def().name),
            Boon::MaxHpForGold { max_hp_loss, gold } => {
                format!("Lose {max_hp_loss} max HP. Gain {gold} gold.")
            }
            Boon::MaxHpForCard { max_hp_loss, card } => {
                format!(
                    "Lose {max_hp_loss} max HP. Add {} to your deck.",
                    card.def().name
                )
            }
        }
    }

    /// Whether the run can take this boon right now.
    pub fn available(self, run: &Run) -> bool {
        match self {
            Boon::Relic(r) => !run.relics.contains(&r),
            Boon::Bargain { relic, max_hp_loss } => {
                !run.relics.contains(&relic) && run.max_hp > max_hp_loss + MIN_MAX_HP
            }
            Boon::MaxHpForGold { max_hp_loss, .. } | Boon::MaxHpForCard { max_hp_loss, .. } => {
                run.max_hp > max_hp_loss + MIN_MAX_HP
            }
            Boon::Gold(_) | Boon::MaxHp(_) | Boon::GainCard(_) => true,
            Boon::HealFull => run.hp < run.max_hp,
            Boon::RemoveCards { card, count } => {
                run.deck.iter().filter(|&&c| c == card).count() >= count as usize
            }
        }
    }
}
