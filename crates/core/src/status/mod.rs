//! Status effects (buffs and debuffs) carried by the player and enemies.

use crate::card::CardDef;
use crate::combat::Combat;
use std::collections::BTreeMap;

mod ashen;
mod bracing;
mod dawnward;
mod debt;
mod deep_roots;
mod dexterity;
mod echo_chamber;
mod energized;
mod fairy_ring;
mod fangs;
mod first_light;
mod frail;
mod hedge_of_gills;
mod last_stand;
mod miasma;
mod minion;
mod murk;
mod open_the_flue;
mod pin;
mod poison;
mod power;
#[cfg(test)]
mod probe;
mod ring_of_rot;
mod ritual;
mod soot;
mod spite;
mod spore;
mod steadfast;
mod still_water;
mod strength;
mod stunned;
mod tally;
mod thorns;
mod vulnerable;
mod ward;
mod weak;
mod wick_trimmer;

/// A colour for an icon, named for what it means; each front end picks its own shade.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Attack,
    Good,
    Bad,
    Block,
    Gold,
    Power,
    Dim,
}

/// Everything a status is. Each is a unit struct in its own file under `status/`;
/// [`Status::spec`] finds it. How a status changes the numbers (Weak's 25%, Poison's tick)
/// is still done by the combat engine; this holds what it is called, how it reads, how it
/// is drawn and what kind it is.
///
/// To add one: write its file, add a [`Status`] variant, and list it in [`Status::ALL`] and
/// [`Status::spec`].
pub trait StatusSpec: Send + Sync {
    fn status(&self) -> Status;
    fn name(&self) -> &'static str;
    /// What it does, in general (no numbers).
    fn explain(&self) -> &'static str;
    /// What it does at `n` stacks.
    fn describe(&self, _n: i32) -> String {
        self.explain().to_string()
    }
    /// What a power does at `n` stacks, for card text.
    fn power_text(&self, n: i32) -> String {
        self.describe(n)
    }
    /// The name at `n` stacks, for the ones that read differently below zero.
    fn name_at(&self, _n: i32) -> &'static str {
        self.name()
    }
    fn tone(&self) -> Tone;
    /// It may be negative, and then it is a debuff (Strength, Dexterity, Energized).
    fn signed(&self) -> bool {
        false
    }
    /// Drawn greyed out with a cross over it, for things that are taken away (Weak, Frail).
    fn broken(&self) -> bool {
        false
    }
    fn is_debuff(&self) -> bool {
        false
    }
    /// Whether its stack count means anything and is shown (a label like Minion has none).
    fn counted(&self) -> bool {
        true
    }
    /// Duration statuses lose one stack at the end of their owner's turn.
    fn decays(&self) -> bool {
        false
    }
    /// Statuses that exist to be triggered by the combat engine, not read by damage and
    /// block math.
    fn is_power(&self) -> bool {
        false
    }
    /// How much cheaper (negative) or dearer a card is for each of these. Costs never
    /// drop below 0.
    fn cost_modifier(&self, _stacks: i32, _card: &CardDef) -> i32 {
        0
    }
    /// Each turn, once the new hand has been drawn.
    fn on_hand_drawn(&self, _c: &mut Combat, _stacks: i32) {}
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Status {
    /// Flat bonus to attack damage. May be negative.
    Strength,
    /// Flat bonus to block gained. May be negative.
    Dexterity,
    /// Energy at the start of your next turn: more when positive, less (Drained) when
    /// negative. Used up then.
    Energized,
    /// Deals 25% less attack damage. Duration; decays each turn.
    Weak,
    /// Takes 50% more attack damage. Duration; decays each turn.
    Vulnerable,
    /// Gains 25% less block. Duration; decays each turn.
    Frail,
    /// Lose this much HP (ignoring block) at turn start, then decrease by 1.
    Poison,
    // ---- Powers: permanent effects the player gets from Power cards. ----
    /// At the start of your turn, apply this much Poison to ALL enemies.
    Miasma,
    /// At the end of your turn, gain this much Block.
    Murk,
    /// Whenever you play an Attack, apply this much Poison to its target(s).
    Fangs,
    /// Whenever you discard a card, deal this much damage to ALL enemies.
    Spite,
    /// Your Attacks cost this much less.
    WickTrimmer,
    /// At the start of your turn, this many random cards in hand cost 1 less.
    OpenTheFlue,
    // ---- Enemy-only statuses. ----
    /// Whenever the player attacks this creature, the player takes this much
    /// damage (once per hit, ignoring Block).
    Thorns,
    /// At the end of its turn, gains this much Strength.
    Ritual,
    /// Skips its next turn. Whatever just appeared starts this way.
    Stunned,
    /// The next hits of your cards or Mush do 1 damage each; each hit uses up one stack.
    Ward,
    /// Summoned: runs away with the last non-minion, and is no kill for kill-based relics.
    /// Given once when it appears; a label, so it never changes.
    Minion,
    // ---- Given by relics, so you can see what they are doing. ----
    /// Your next Attack deals this much extra damage with every hit; spent by it.
    Power,
    /// At the start of your turn, keep up to this much Block.
    Steadfast,
    /// Whenever an enemy dies, gain this much Strength.
    Tally,
    /// At the start of your turn, gain this much Block.
    Dawnward,
    /// At the start of your next turn, gain this much Block (once).
    Bracing,
    /// Cards that cost 3 or more cost this much less.
    Soot,
    /// The first card you play each turn costs this much less (until one is played).
    FirstLight,
    /// Cards that cost 0 cost this much more.
    Ashen,
    Spore,
    FairyRing,
    HedgeOfGills,
    DeepRoots,
    RingOfRot,
    // ---- Given by gray Power cards. ----
    /// Once a fight, an enemy hit that would kill you leaves you at 1 HP; spent by it.
    LastStand,
    /// The first card you play each turn is played twice.
    EchoChamber,
    /// You keep your hand at end of turn; each turn you draw this many fewer cards.
    StillWater,
    /// At the end of your turn, choose up to this many cards of your hand to keep. Lasts the
    /// whole fight.
    Pin,
    /// Gold owed, in whole gold. It does nothing in the fight; winning it pays the debt
    /// (the fight's gold first, then your purse; the rest is forgiven).
    Debt,
    /// A test status: not in any list.
    #[cfg(test)]
    ProbeHush,
}

impl Status {
    pub const ALL: [Status; 36] = [
        Status::Strength,
        Status::Dexterity,
        Status::Energized,
        Status::Weak,
        Status::Vulnerable,
        Status::Frail,
        Status::Poison,
        Status::Miasma,
        Status::Murk,
        Status::Fangs,
        Status::Spite,
        Status::WickTrimmer,
        Status::OpenTheFlue,
        Status::Thorns,
        Status::Ritual,
        Status::Stunned,
        Status::Ward,
        Status::Minion,
        Status::Power,
        Status::Steadfast,
        Status::Tally,
        Status::Dawnward,
        Status::Bracing,
        Status::Soot,
        Status::FirstLight,
        Status::Ashen,
        Status::Spore,
        Status::FairyRing,
        Status::HedgeOfGills,
        Status::DeepRoots,
        Status::RingOfRot,
        Status::LastStand,
        Status::EchoChamber,
        Status::StillWater,
        Status::Pin,
        Status::Debt,
    ];

    /// The status itself.
    pub fn spec(self) -> &'static dyn StatusSpec {
        match self {
            Status::Strength => &strength::Strength,
            Status::Dexterity => &dexterity::Dexterity,
            Status::Energized => &energized::Energized,
            Status::Weak => &weak::Weak,
            Status::Vulnerable => &vulnerable::Vulnerable,
            Status::Frail => &frail::Frail,
            Status::Poison => &poison::Poison,
            Status::Miasma => &miasma::Miasma,
            Status::Murk => &murk::Murk,
            Status::Fangs => &fangs::Fangs,
            Status::Spite => &spite::Spite,
            Status::WickTrimmer => &wick_trimmer::WickTrimmer,
            Status::OpenTheFlue => &open_the_flue::OpenTheFlue,
            Status::Thorns => &thorns::Thorns,
            Status::Ritual => &ritual::Ritual,
            Status::Stunned => &stunned::Stunned,
            Status::Ward => &ward::Ward,
            Status::Minion => &minion::Minion,
            Status::Power => &power::Power,
            Status::Steadfast => &steadfast::Steadfast,
            Status::Tally => &tally::Tally,
            Status::Dawnward => &dawnward::Dawnward,
            Status::Bracing => &bracing::Bracing,
            Status::Soot => &soot::Soot,
            Status::FirstLight => &first_light::FirstLight,
            Status::Ashen => &ashen::Ashen,
            Status::Spore => &spore::Spore,
            Status::FairyRing => &fairy_ring::FairyRing,
            Status::HedgeOfGills => &hedge_of_gills::HedgeOfGills,
            Status::DeepRoots => &deep_roots::DeepRoots,
            Status::RingOfRot => &ring_of_rot::RingOfRot,
            Status::LastStand => &last_stand::LastStand,
            Status::EchoChamber => &echo_chamber::EchoChamber,
            Status::StillWater => &still_water::StillWater,
            Status::Pin => &pin::Pin,
            Status::Debt => &debt::Debt,
            #[cfg(test)]
            Status::ProbeHush => &probe::ProbeHush,
        }
    }

    pub fn name(self) -> &'static str {
        self.spec().name()
    }

    /// The name at `n` stacks (Energized reads Drained below zero).
    pub fn name_at(self, n: i32) -> &'static str {
        self.spec().name_at(n)
    }

    /// Below zero it is a debuff, for the statuses that can go there.
    pub fn is_debuff_at(self, n: i32) -> bool {
        self.is_debuff() || (n < 0 && self.spec().signed())
    }

    /// What it does, in general.
    pub fn explain(self) -> &'static str {
        self.spec().explain()
    }

    /// What it does at `n` stacks.
    pub fn describe(self, n: i32) -> String {
        self.spec().describe(n)
    }

    /// Statuses that exist to be triggered by the combat engine, not read by
    /// damage and block math.
    pub fn is_power(self) -> bool {
        self.spec().is_power()
    }

    /// What a power does at `n` stacks, for card text.
    pub fn power_text(self, n: i32) -> String {
        self.spec().power_text(n)
    }

    pub fn is_debuff(self) -> bool {
        self.spec().is_debuff()
    }

    /// Whether its stack count is worth showing.
    pub fn counted(self) -> bool {
        self.spec().counted()
    }

    /// Duration statuses lose one stack at the end of their owner's turn.
    pub fn decays(self) -> bool {
        self.spec().decays()
    }

    pub fn tone(self) -> Tone {
        self.spec().tone()
    }

    pub fn broken(self) -> bool {
        self.spec().broken()
    }
}

/// Stack counts per status. A status at zero is removed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Statuses(BTreeMap<Status, i32>);

impl Statuses {
    pub fn get(&self, status: Status) -> i32 {
        self.0.get(&status).copied().unwrap_or(0)
    }

    /// Adds `delta` stacks and returns the new total. The total stops at the `i32` limits.
    pub fn add(&mut self, status: Status, delta: i32) -> i32 {
        let total = self.get(status).saturating_add(delta);
        if total == 0 {
            self.0.remove(&status);
        } else {
            self.0.insert(status, total);
        }
        total
    }

    pub fn iter(&self) -> impl Iterator<Item = (Status, i32)> + '_ {
        self.0.iter().map(|(&s, &n)| (s, n))
    }
}

#[cfg(test)]
mod tests;
