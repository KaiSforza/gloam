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
use crate::relic::{RelicId, roll_elite_relic};
use crate::run::Run;
use crate::seed::Rng;

mod ashweather;
mod gravewarden;
mod lamplighter;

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

    pub fn tier(self) -> Tier {
        if self.cost.is_some() {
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
            Gain::Relic(r) => !run.relics.contains(&r),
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seed::{Seed, Stream};

    fn run() -> Run {
        let mut r = Run::new("K7QM-X2PA".parse().unwrap());
        r.offers.clear();
        r
    }

    fn rng(n: u64) -> Rng {
        Seed::from_bits(n).stream(Stream::Events)
    }

    #[test]
    fn percentages_round_down_but_never_to_zero() {
        assert_eq!(percent_of(70, 15), 10);
        assert_eq!(percent_of(70, 10), 7);
        assert_eq!(percent_of(5, 10), 1);
        assert_eq!(percent_of(100, 15), 15, "scales with max HP");
    }

    #[test]
    fn a_boon_is_a_gift_exactly_when_it_costs_nothing() {
        assert_eq!(Boon::gift(Gain::Gold(50)).tier(), Tier::Gift);
        assert_eq!(
            Boon::bargain(Gain::RandomRelic, Cost::HpPercent(15)).tier(),
            Tier::Bargain
        );
        for a in Ancient::ALL {
            assert!(a.pool(Tier::Gift).iter().all(|b| b.tier() == Tier::Gift));
            assert!(
                a.pool(Tier::Bargain)
                    .iter()
                    .all(|b| b.tier() == Tier::Bargain)
            );
        }
    }

    #[test]
    fn every_ancient_has_enough_of_each_tier_at_the_start() {
        let r = run();
        for a in Ancient::ALL {
            for (tier, n) in [(Tier::Gift, GIFTS), (Tier::Bargain, BARGAINS)] {
                let ok = a.candidates(tier, &r, &mut rng(1)).len();
                assert!(ok >= n, "{a:?} {tier:?}: {ok} available");
            }
        }
    }

    #[test]
    fn offers_are_one_gift_then_two_bargains() {
        for n in 0..80 {
            let r = Run::new(Seed::from_bits(n));
            let tiers: Vec<Tier> = r.offers.iter().map(|b| b.tier()).collect();
            assert_eq!(
                tiers,
                vec![Tier::Gift, Tier::Bargain, Tier::Bargain],
                "seed {n}"
            );
        }
    }

    #[test]
    fn offers_are_available_distinct_and_have_concrete_relics() {
        for n in 0..80 {
            let r = Run::new(Seed::from_bits(n));
            for (i, b) in r.offers.iter().enumerate() {
                assert!(b.available(&r), "seed {n}: {b:?}");
                assert_ne!(b.gain, Gain::RandomRelic, "seed {n}: unresolved");
                assert!(!r.offers[i + 1..].contains(b), "seed {n}: duplicate");
            }
            // Never the same relic twice.
            let relics: Vec<RelicId> = r
                .offers
                .iter()
                .filter_map(|b| match b.gain {
                    Gain::Relic(r) => Some(r),
                    _ => None,
                })
                .collect();
            let mut dedup = relics.clone();
            dedup.sort_by_key(|r| r.name());
            dedup.dedup();
            assert_eq!(dedup.len(), relics.len(), "seed {n}");
        }
    }

    #[test]
    fn offers_are_deterministic() {
        let a = Run::new(Seed::from_bits(3));
        let b = Run::new(Seed::from_bits(3));
        assert_eq!(a.offers, b.offers);
    }

    #[test]
    fn each_ancient_has_its_own_relics_and_nobody_else_offers_them() {
        use crate::relic::Rarity;
        let own: Vec<RelicId> = RelicId::ALL
            .into_iter()
            .filter(|r| r.rarity() == Rarity::Ancient)
            .collect();
        for relic in &own {
            let givers: Vec<Ancient> = Ancient::ALL
                .into_iter()
                .filter(|a| {
                    [Tier::Gift, Tier::Bargain]
                        .into_iter()
                        .any(|t| a.pool(t).iter().any(|b| b.gain == Gain::Relic(*relic)))
                })
                .collect();
            assert_eq!(givers.len(), 1, "{relic:?}");
            assert_eq!(Ancient::of_relic(*relic), Some(givers[0]));
        }
        for a in Ancient::ALL {
            // Two to give away, four for a price.
            let relics = |t: Tier| {
                a.pool(t)
                    .into_iter()
                    .filter(|b| matches!(b.gain, Gain::Relic(_)))
                    .count()
            };
            assert_eq!(relics(Tier::Gift), 2, "{a:?}");
            assert_eq!(relics(Tier::Bargain), 4, "{a:?}");
            // And that is everything they offer.
            assert_eq!(a.pool(Tier::Gift).len(), 2, "{a:?}");
            assert_eq!(a.pool(Tier::Bargain).len(), 4, "{a:?}");
            // No other pool names a relic that only an ancient gives, outside its own.
            for t in [Tier::Gift, Tier::Bargain] {
                for b in a.pool(t) {
                    if let Gain::Relic(r) = b.gain {
                        assert_eq!(r.rarity(), Rarity::Ancient, "{a:?} {r:?}");
                    }
                }
            }
        }
        // Ancient relics never drop from elites or go on sale.
        for r in own {
            assert!(!RelicId::OFFERABLE.contains(&r) && !RelicId::BOSS.contains(&r));
        }
    }

    #[test]
    fn each_ancient_draws_from_its_own_pools() {
        for n in 0..80 {
            let r = Run::new(Seed::from_bits(n));
            for b in &r.offers {
                let pool = r.ancient.pool(b.tier());
                let known = pool.iter().any(|p| match (p.gain, b.gain) {
                    (Gain::RandomRelic, Gain::Relic(_)) => p.cost == b.cost,
                    _ => p == b,
                });
                assert!(known, "seed {n}: {:?} offered {b:?}", r.ancient);
            }
        }
    }

    #[test]
    fn hp_costs_are_percentages_of_max_hp() {
        let mut r = run();
        assert_eq!(Cost::HpPercent(15).amount(&r), 10);
        r.max_hp = 100;
        assert_eq!(Cost::HpPercent(15).amount(&r), 15);
        assert_eq!(Cost::MaxHpPercent(10).amount(&r), 10);
        // Gold is a flat amount.
        assert_eq!(Cost::Gold(75).amount(&r), 75);
    }

    #[test]
    fn no_hp_cost_in_any_pool_is_a_flat_number() {
        for a in Ancient::ALL {
            for b in a.pool(Tier::Bargain) {
                assert!(
                    matches!(
                        b.cost,
                        Some(Cost::Gold(_) | Cost::HpPercent(_) | Cost::MaxHpPercent(_))
                    ),
                    "{b:?}"
                );
            }
        }
    }

    #[test]
    fn costs_that_would_kill_or_cripple_are_unavailable() {
        let mut r = run();
        r.hp = 10;
        assert!(!Cost::HpPercent(15).affordable(&r), "10 HP can't pay 10");
        r.hp = 11;
        assert!(Cost::HpPercent(15).affordable(&r));
        r.max_hp = 15;
        assert!(
            !Cost::MaxHpPercent(40).affordable(&r),
            "would drop below 10"
        );
        r.gold = 74;
        assert!(!Cost::Gold(75).affordable(&r));
        r.gold = 75;
        assert!(Cost::Gold(75).affordable(&r));
    }

    #[test]
    fn an_unaffordable_cost_makes_the_whole_boon_unavailable() {
        let mut r = run();
        let b = Boon::bargain(Gain::CardChoice(Some(CardRarity::Rare)), Cost::Gold(75));
        assert!(b.available(&r));
        r.gold = 10;
        assert!(!b.available(&r));
    }

    #[test]
    fn full_hp_run_is_not_offered_a_heal() {
        let r = run();
        assert!(!Boon::gift(Gain::HealFull).available(&r));
    }

    #[test]
    fn remove_is_unavailable_without_enough_copies() {
        let mut r = run();
        r.deck.retain(|c| c.id != CardId::Cut);
        let b = Boon::gift(Gain::RemoveCards {
            card: CardId::Cut,
            count: 2,
        });
        assert!(!b.available(&r));
    }

    #[test]
    fn relic_boons_vanish_when_every_relic_is_owned() {
        let mut r = run();
        r.relics = RelicId::ALL.to_vec();
        assert!(!Boon::bargain(Gain::RandomRelic, Cost::HpPercent(15)).available(&r));
        for a in Ancient::ALL {
            let offers = a.roll_offers(&r, &mut rng(2));
            assert!(
                offers.iter().all(|b| !matches!(b.gain, Gain::Relic(_))),
                "{a:?}"
            );
        }
    }

    #[test]
    fn descriptions_spell_out_gain_and_cost() {
        let r = run();
        let b = Boon::bargain(Gain::RandomRelic, Cost::HpPercent(15));
        assert_eq!(b.description(&r), "Gain a random relic. Lose 10 HP.");
        let b = Boon::bargain(Gain::CardChoice(Some(CardRarity::Rare)), Cost::Gold(75));
        assert_eq!(b.name(), "Choose a rare card");
        assert_eq!(b.description(&r), "Choose 1 of 3 rare cards. Lose 75 gold.");
        let b = Boon::gift(Gain::MaxHpPercent(10));
        assert_eq!(b.description(&r), "Gain 10% max HP (7).");
    }

    #[test]
    fn every_ancient_asks_in_their_own_voice_to_whoever_is_asking() {
        let mut seen = std::collections::HashSet::new();
        for a in Ancient::ALL {
            for who in Character::ALL {
                let (g, p) = (a.greeting(who), a.prompt(who));
                assert!(g.len() > 20, "{a:?} to {who:?}: {g}");
                let lower = p.to_lowercase();
                assert!(
                    lower.contains("gift") && lower.contains("bargain"),
                    "{a:?} to {who:?}: {p}"
                );
                assert!(
                    seen.insert(g) && seen.insert(p),
                    "{a:?} to {who:?} repeats words"
                );
            }
        }
    }

    #[test]
    fn every_ancient_has_a_big_picture() {
        for a in Ancient::ALL {
            let art = a.art();
            assert!(
                (25..=30).contains(&art.len()),
                "{a:?} is {} lines",
                art.len()
            );
            let widest = art.iter().map(|l| l.chars().count()).max().unwrap();
            assert!((90..=116).contains(&widest), "{a:?} is {widest} wide");
            for line in art {
                assert!(
                    line.chars().all(|c| c == ' ' || !c.is_ascii()),
                    "{a:?}: plain ASCII in {line:?}"
                );
            }
            // Big eyes, made of many glyphs, each a different shape.
            let eyes = art
                .iter()
                .take(14)
                .map(|l| l.chars().filter(|c| *c == '◉').count())
                .sum::<usize>();
            assert!(eyes >= 12, "{a:?}: eyes are only {eyes} glyphs");
        }
    }

    #[test]
    fn every_boon_has_a_name_and_description() {
        let r = run();
        for a in Ancient::ALL {
            for tier in [Tier::Gift, Tier::Bargain] {
                for b in a.pool(tier) {
                    assert!(
                        !b.name().is_empty() && !b.description(&r).is_empty(),
                        "{b:?}"
                    );
                }
            }
        }
    }
}
