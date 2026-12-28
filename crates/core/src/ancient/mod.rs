//! Ancients: figures met at the start of each act, who offer three boons:
//! one [`Tier::Gift`] (good, no strings) and two [`Tier::Bargain`]s (great,
//! but with a [`Cost`]).
//!
//! A boon is a [`Gain`] plus an optional [`Cost`]; the tier is simply whether
//! there is a cost. Each ancient has its own pool per tier, built from the
//! same catalog of gains and costs, so new ones can be added in one place.
//! HP costs are percentages so they stay meaningful as max HP grows.

use crate::card::{CardId, CardRarity};
use crate::character::Character;
use crate::relic::{Drawback, RelicId, roll_elite_relic};
use crate::run::{Run, RunMode};
use crate::seed::Rng;

mod ashweather;
mod gravewarden;
mod lamplighter;

pub const EMBLEM_H: usize = 5;
pub const EMBLEM_MAX_W: usize = 10;

/// A picture for the map: each row is its cells, one character each, and a string of the
/// same length naming what colours them: `F` fold (thin outline), `B` body, `G` glow
/// (lamps, fire, eyes), `M` mote (smoke, ash, sparks); a space for an empty cell.
pub type Emblem = [(&'static str, &'static str); EMBLEM_H];

/// Everything an ancient is: who they are and what they offer. Each is a unit struct in
/// its own file under `ancient/`; [`Ancient::spec`] finds it.
///
/// To add one: write its file, add an [`Ancient`] variant, and list it in
/// [`Ancient::ALL`] and [`Ancient::spec`].
pub trait AncientSpec: Send + Sync {
    fn id(&self) -> Ancient;
    fn name(&self) -> &'static str;
    fn greeting(&self, who: Character) -> &'static str;
    /// How they ask you to choose, in their own voice (and to whoever is asking). It should make clear that a gift
    /// is free and a bargain is not.
    fn prompt(&self, who: Character) -> &'static str;
    /// A big picture of them in block and box-drawing characters: up to 30 lines and 116
    /// columns. The front end centres it and lays the choices over its bottom.
    fn art(&self) -> &'static [&'static str];
    /// A small emblem for the map, [`EMBLEM_H`] rows tall and up to [`EMBLEM_MAX_W`] cells
    /// wide (every row of one emblem the same width).
    fn emblem(&self) -> Emblem;
    /// Every [`Tier::Gift`] this ancient can offer, before filtering by what the run can take.
    fn gifts(&self) -> Vec<Boon>;
    /// Every [`Tier::Bargain`] this ancient can offer, before filtering.
    fn bargains(&self) -> Vec<Boon>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Ancient {
    /// Light: energy, cards, gold and early Strength.
    Lamplighter,
    /// Death and blood: Block, and kills that feed you.
    Gravewarden,
    /// Weather and mending: healing, Weak and Poison.
    Ashweather,
}

/// The bucket a boon belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tier {
    /// Good, and free.
    Gift,
    /// Great, for a price.
    Bargain,
}

/// What a boon gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Gain {
    Gold(i32),
    /// Max HP, and the same amount healed, as a percentage of max HP.
    MaxHpPercent(i32),
    HealFull,
    GainCard(CardId),
    /// Remove `count` copies of `card` from the deck.
    RemoveCards {
        card: CardId,
        count: u32,
    },
    /// Pick one of three cards. `None` uses the odds of a normal fight reward.
    CardChoice(Option<CardRarity>),
    /// Pools hold this; offers turn it into a specific [`Gain::Relic`].
    RandomRelic,
    Relic(RelicId),
}

/// What a boon takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Cost {
    Gold(i32),
    /// Lose this percentage of max HP as current HP (never kills).
    HpPercent(i32),
    /// Lose this percentage of max HP, permanently.
    MaxHpPercent(i32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Boon {
    pub gain: Gain,
    pub cost: Option<Cost>,
}

pub const GIFTS: usize = 1;
pub const BARGAINS: usize = 2;
pub const OFFER_COUNT: usize = GIFTS + BARGAINS;

/// Max HP can't be bargained below this.
const MIN_MAX_HP: i32 = 10;

/// `percent`% of `of`, at least 1.
pub fn percent_of(of: i32, percent: i32) -> i32 {
    (of * percent / 100).max(1)
}

impl Ancient {
    pub const ALL: [Ancient; 3] = [
        Ancient::Lamplighter,
        Ancient::Gravewarden,
        Ancient::Ashweather,
    ];

    /// Their first name, for a short label.
    pub fn short(self) -> &'static str {
        match self {
            Ancient::Lamplighter => "Orrin",
            Ancient::Gravewarden => "Sethe",
            Ancient::Ashweather => "Ashweather",
        }
    }

    /// The place their act is set in.
    pub fn place(self) -> &'static str {
        match self {
            Ancient::Lamplighter => "The Mire",
            Ancient::Gravewarden => "The Barrow",
            Ancient::Ashweather => "The Ashfall",
        }
    }

    /// Which act (1 to 3) is theirs.
    pub fn act(self) -> u32 {
        Self::ALL.iter().position(|a| *a == self).unwrap_or(0) as u32 + 1
    }

    /// Whose act it is: each act has its own ancient, and the order is fixed.
    pub fn for_act(act: u32) -> Ancient {
        Self::ALL[(act.max(1) as usize - 1) % Self::ALL.len()]
    }

    /// The ancient themselves.
    pub fn spec(self) -> &'static dyn AncientSpec {
        match self {
            Ancient::Lamplighter => &lamplighter::Lamplighter,
            Ancient::Gravewarden => &gravewarden::Gravewarden,
            Ancient::Ashweather => &ashweather::Ashweather,
        }
    }

    pub fn name(self) -> &'static str {
        self.spec().name()
    }

    pub fn greeting(self, who: Character) -> &'static str {
        self.spec().greeting(who)
    }

    pub fn prompt(self, who: Character) -> &'static str {
        self.spec().prompt(who)
    }

    pub fn art(self) -> &'static [&'static str] {
        self.spec().art()
    }

    pub fn emblem(self) -> Emblem {
        self.spec().emblem()
    }

    /// Every boon this ancient can offer in `tier`, before filtering by what
    /// the run can take.
    pub fn pool(self, tier: Tier) -> Vec<Boon> {
        match tier {
            Tier::Gift => self.spec().gifts(),
            Tier::Bargain => self.spec().bargains(),
        }
    }

    /// The ancient who offers `relic`, if it is one of the relics only an ancient gives.
    pub fn of_relic(relic: RelicId) -> Option<Ancient> {
        Self::ALL.into_iter().find(|a| {
            [Tier::Gift, Tier::Bargain]
                .into_iter()
                .any(|t| a.pool(t).iter().any(|b| b.gain == Gain::Relic(relic)))
        })
    }

    /// The pool for `tier` with random relics decided and unavailable boons
    /// dropped.
    fn candidates(self, tier: Tier, run: &Run, rng: &mut Rng) -> Vec<Boon> {
        let mut taken: Vec<RelicId> = run.relics.clone();
        let mut out = Vec::new();
        for mut boon in self.pool(tier) {
            if boon.gain == Gain::RandomRelic {
                // Each placeholder gets a different relic.
                let Some(relic) = roll_elite_relic(run.character, &taken, rng) else {
                    continue;
                };
                taken.push(relic);
                boon.gain = Gain::Relic(relic);
            }
            if boon.available(run) && !out.contains(&boon) {
                out.push(boon);
            }
        }
        out
    }

    /// One gift, then two bargains: the offers for the start of an act.
    /// Fewer if the run can't take that many of a tier.
    pub fn roll_offers(self, run: &Run, rng: &mut Rng) -> Vec<Boon> {
        let mut offers = Vec::new();
        for (tier, n) in [(Tier::Gift, GIFTS), (Tier::Bargain, BARGAINS)] {
            let mut pool = self.candidates(tier, run, rng);
            rng.shuffle(&mut pool);
            pool.truncate(n);
            offers.extend(pool);
        }
        offers
    }
}

impl Boon {
    pub fn gift(gain: Gain) -> Boon {
        Boon { gain, cost: None }
    }

    pub fn bargain(gain: Gain, cost: Cost) -> Boon {
        Boon {
            gain,
            cost: Some(cost),
        }
    }

    /// The relic itself supplies the price, including its description.
    fn intrinsic(relic: RelicId) -> Self {
        Self {
            gain: Gain::Relic(relic),
            cost: None,
        }
    }

    pub fn tier(self) -> Tier {
        if self.cost.is_some()
            || matches!(self.gain, Gain::Relic(r) if r.def().drawback().is_some())
        {
            Tier::Bargain
        } else {
            Tier::Gift
        }
    }

    pub fn name(self) -> String {
        match self.gain {
            Gain::Gold(n) => format!("{n} Gold"),
            Gain::MaxHpPercent(p) => format!("+{p}% Max HP"),
            Gain::HealFull => "Full Heal".to_string(),
            Gain::GainCard(c) => format!("Gain {}", c.def().name),
            Gain::RemoveCards { card, count } => format!("Remove {count} {}", card.def().name),
            Gain::CardChoice(None) => "Choose a card".to_string(),
            Gain::CardChoice(Some(r)) => format!("Choose a {} card", r.name().to_lowercase()),
            Gain::RandomRelic => "A random relic".to_string(),
            Gain::Relic(r) => r.name().to_string(),
        }
    }

    /// What taking the boon does, including its cost, with percentages worked
    /// out for `run`.
    pub fn description(self, run: &Run) -> String {
        let gain = match self.gain {
            Gain::Gold(n) => format!("Gain {n} gold."),
            Gain::MaxHpPercent(p) => format!("Gain {p}% max HP ({}).", percent_of(run.max_hp, p)),
            Gain::HealFull => "Heal to full HP.".to_string(),
            Gain::GainCard(c) => format!("Add {} to your deck.", c.def().name),
            Gain::RemoveCards { card, count } => {
                let copies = if count == 1 { "copy" } else { "copies" };
                format!(
                    "Remove {count} {copies} of {} from your deck.",
                    card.def().name
                )
            }
            Gain::CardChoice(None) => "Choose 1 of 3 cards, as after a fight.".to_string(),
            Gain::CardChoice(Some(r)) => {
                format!("Choose 1 of 3 {} cards.", r.name().to_lowercase())
            }
            Gain::RandomRelic => "Gain a random relic.".to_string(),
            Gain::Relic(RelicId::Crucible) => crucible_text(run),
            Gain::Relic(r) => r.description().to_string(),
        };
        match self.cost {
            None => gain,
            Some(cost) => format!("{gain} {}", cost.description(run)),
        }
    }

    /// Whether the run can take this boon right now.
    pub fn available(self, run: &Run) -> bool {
        let gain_ok = match self.gain {
            Gain::Relic(r) => {
                !run.relics.contains(&r)
                    && (run.mode != RunMode::Quick || r.offered_in_quick_play())
                    && r.character().is_none_or(|ch| ch == run.character)
                    && !matches!(r.def().drawback(), Some(Drawback::MaxHp(n)) if run.max_hp - n < MIN_MAX_HP)
            }
            Gain::RandomRelic => RelicId::offerable_for(run.character)
                .iter()
                .any(|r| !run.relics.contains(r)),
            Gain::HealFull => run.hp < run.max_hp,
            Gain::RemoveCards { card, count } => {
                run.deck.iter().filter(|c| c.id == card).count() >= count as usize
            }
            // A character's own cards, or ones everyone can have.
            Gain::GainCard(c) => c.character().is_none_or(|ch| ch == run.character),
            // Only if there is something to choose from.
            Gain::CardChoice(rarity) => CardId::reward_pool_for(run.character)
                .iter()
                .any(|c| rarity.is_none_or(|r| c.rarity() == r)),
            Gain::Gold(_) | Gain::MaxHpPercent(_) => true,
        };
        gain_ok && self.cost.is_none_or(|c| c.affordable(run))
    }
}

impl Cost {
    /// The amount this takes from `run`.
    pub fn amount(self, run: &Run) -> i32 {
        match self {
            Cost::Gold(n) => n,
            Cost::HpPercent(p) | Cost::MaxHpPercent(p) => percent_of(run.max_hp, p),
        }
    }

    pub fn description(self, run: &Run) -> String {
        let n = self.amount(run);
        match self {
            Cost::Gold(_) => format!("Lose {n} gold."),
            Cost::HpPercent(_) => format!("Lose {n} HP."),
            Cost::MaxHpPercent(_) => format!("Lose {n} max HP."),
        }
    }

    /// Whether the run can pay without dying or dropping below the floor.
    pub fn affordable(self, run: &Run) -> bool {
        let n = self.amount(run);
        match self {
            Cost::Gold(_) => run.gold >= n,
            Cost::HpPercent(_) => run.hp - n >= 1,
            Cost::MaxHpPercent(_) => run.max_hp - n >= MIN_MAX_HP,
        }
    }
}

/// What the Crucible says it will do for this run: which starter relic it awakens, into what.
fn crucible_text(run: &Run) -> String {
    let awakened = run
        .relics
        .iter()
        .find_map(|r| r.def().awakened().map(|a| (*r, a)));
    match awakened {
        Some((from, to)) => format!(
            "Your {} becomes {}: {}",
            from.name(),
            to.name(),
            to.description()
        ),
        None => RelicId::Crucible.description().to_string(),
    }
}

#[cfg(test)]
mod tests;
