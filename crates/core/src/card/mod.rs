//! Card definitions. Each card is data: a cost, a list of [`Effect`]s and a
//! few keywords. Rules text is generated from that data so text and behaviour
//! can't drift apart.

use crate::character::Character;
use crate::combat::{calc_attack, calc_block};
use crate::keyword::{Keyword, split_keywords};
use crate::status::{Status, Statuses};

pub mod ache;
pub mod ambush;
pub mod bank_the_coals;
pub mod brand;
pub mod burn;
pub mod burn_bright;
pub mod chandelier;
pub mod cinder_pass;
pub mod cold_furnace;
pub mod cold_rush;
pub mod creeping_rot;
pub mod curdle;
pub mod cut;
pub mod deep_sleep;
pub mod doubt;
pub mod dusk_cloak;
pub mod ember_rain;
pub mod fade;
pub mod fan_the_flame;
pub mod fangs;
pub mod festering_cut;
pub mod final_wick;
pub mod flare;
pub mod fleeting_cut;
pub mod flicker;
pub mod flurry;
pub mod gale;
pub mod gnaw;
pub mod grudge;
pub mod guttering;
pub mod haunting_gaze;
pub mod haze;
pub mod kindling;
pub mod lamp_oil;
pub mod lantern_swing;
pub mod lost_lullaby;
pub mod miasma;
pub mod needle_storm;
pub mod open_the_flue;
pub mod plague_cloud;
#[cfg(test)]
mod probe;
pub mod pyre;
pub mod reckless_dash;
pub mod rekindle;
pub mod shroud;
pub mod shuffle_step;
pub mod shutter;
pub mod singe;
pub mod siphon;
pub mod skitter;
pub mod slink;
pub mod slipstream;
pub mod sliver;
pub mod sliver_storm;
pub mod spark_dance;
pub mod sting;
pub mod stoke;
pub mod swift_shadow;
pub mod the_long_night;
pub mod torpor;
pub mod trim_the_wick;
pub mod venom_kiss;
pub mod wick_trimmer;
pub mod wildfire;
pub mod wither;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardKind {
    Attack,
    Skill,
    /// Played once per fight; its effect lasts until the fight ends.
    Power,
    /// Junk that enemies put in your deck (shown as "Status").
    StatusCard,
    /// Junk you take on by choice (an event's bargain). It stays until you
    /// pay to remove it.
    Curse,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardTarget {
    /// The player picks one living enemy.
    Enemy,
    AllEnemies,
    /// No target needed (block, draw, self buffs).
    None,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    /// Attack damage, `hits` times on each target.
    Damage {
        amount: i32,
        hits: u32,
    },
    /// Attack damage equal to `multiplier` times the target's stacks of
    /// `status` (e.g. twice its Poison). Affected by Strength, Weak and
    /// Vulnerable like any attack.
    DamageFromStatus {
        status: Status,
        multiplier: i32,
    },
    Block(i32),
    /// Apply a status to the card's target(s).
    Apply {
        status: Status,
        amount: i32,
    },
    /// Double the target's stacks of a status (nothing if it has none).
    DoubleStatus {
        status: Status,
    },
    /// Apply a status to the player. Power statuses make a card a Power.
    ApplySelf {
        status: Status,
        amount: i32,
    },
    Draw(u32),
    Energy(i32),
    /// Gain this much Energy at the start of your next turn.
    EnergyNext(i32),
    /// A random card in your hand that costs something costs this much less this turn.
    CutCostRandom {
        amount: i32,
    },
    /// Every card in your hand costs this much less this turn.
    CutCostHand {
        amount: i32,
    },
    /// The next card you play this turn costs this much less.
    CutNextCard {
        amount: i32,
    },
    /// Create `count` copies of a card in hand (in the discard pile if the
    /// hand is full).
    AddToHand {
        card: CardId,
        count: u32,
    },
    /// The player chooses this many cards from hand to discard.
    /// Must be the last effect on a card.
    Discard(u32),
    /// Discard this many cards from hand at random.
    DiscardRandom(u32),
    /// Damage to you that Block soaks up like any other (Burn).
    TakeDamage(i32),
    /// Lose HP outright: Block doesn't help.
    LoseHp(i32),
    /// Draw this many fewer cards at the start of your next turn.
    DrawLess(u32),
    /// Exhaust every card in your hand. The count is what the next two effects use.
    ExhaustHand,
    /// Draw as many cards as the last ExhaustHand exhausted.
    DrawExhausted,
    /// Gain as much Energy as the last ExhaustHand exhausted.
    EnergyExhausted,
}

impl Effect {
    /// Whether resolving it asks the player to choose something.
    pub fn needs_choice(&self) -> bool {
        matches!(self, Effect::Discard(_))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardDef {
    pub name: &'static str,
    pub cost: i32,
    pub kind: CardKind,
    pub target: CardTarget,
    pub effects: Vec<Effect>,
    /// Removed from the fight after being played.
    pub exhaust: bool,
    /// Stays in hand at end of turn instead of being discarded.
    pub retain: bool,
    /// Exhausted at end of turn if still in hand.
    pub ethereal: bool,
    /// Always in your opening hand.
    pub innate: bool,
    /// Happens when the card is discarded from hand by a card effect (not at
    /// end of turn). Must not need a target or a choice.
    pub on_discard: Vec<Effect>,
    /// This is the upgraded version of the card.
    pub upgraded: bool,
    /// Can't be played.
    pub unplayable: bool,
    /// Happens at the end of your turn if the card is still in your hand.
    pub end_of_turn_in_hand: Vec<Effect>,
    /// Can't be removed or transformed once it is in your deck.
    pub eternal: bool,
    /// Costs X: playing it spends all your Energy.
    pub x_cost: bool,
    /// With `x_cost`: the effects happen X times. Without, they happen once.
    pub x_repeats: bool,
    /// Costs 1 less for each card played earlier this turn.
    pub cheaper_per_play: bool,
}

/// A piece of a card's rules text. Numbers that statuses can change (damage,
/// block) are kept apart so the UI can color them: green when the real value
/// is higher than the printed one, red when lower.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Segment {
    Text(String),
    /// `shown` is what will really happen; `base` is the printed value.
    Number {
        shown: i32,
        base: i32,
    },
    /// A game word the UI highlights and can explain.
    Keyword(Keyword, String),
}

fn text(s: impl Into<String>) -> Segment {
    Segment::Text(s.into())
}

fn plural(n: u32, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

impl CardDef {
    fn new(
        name: &'static str,
        cost: i32,
        kind: CardKind,
        target: CardTarget,
        effects: Vec<Effect>,
    ) -> CardDef {
        CardDef {
            name,
            cost,
            kind,
            target,
            effects,
            exhaust: false,
            retain: false,
            ethereal: false,
            innate: false,
            on_discard: Vec::new(),
            upgraded: false,
            unplayable: false,
            end_of_turn_in_hand: Vec::new(),
            eternal: false,
            x_cost: false,
            x_repeats: false,
            cheaper_per_play: false,
        }
    }

    /// Costs X. `repeats` says whether the effects happen X times.
    fn x_cost(mut self, repeats: bool) -> Self {
        self.x_cost = true;
        self.x_repeats = repeats;
        self
    }

    fn cheaper_per_play(mut self) -> Self {
        self.cheaper_per_play = true;
        self
    }

    /// What the cost badge says: the number, X, or a dash for what can't be played.
    pub fn cost_label(&self) -> String {
        if self.unplayable {
            "-".to_string()
        } else if self.x_cost {
            "X".to_string()
        } else {
            self.cost.to_string()
        }
    }

    fn eternal(mut self) -> Self {
        self.eternal = true;
        self
    }

    fn unplayable(mut self) -> Self {
        self.unplayable = true;
        self
    }

    fn end_of_turn_in_hand(mut self, effects: Vec<Effect>) -> Self {
        self.end_of_turn_in_hand = effects;
        self
    }

    /// The name as shown to players: upgraded cards get a `+`.
    pub fn display_name(&self) -> String {
        if self.upgraded {
            format!("{}+", self.name)
        } else {
            self.name.to_string()
        }
    }

    // ---- upgrade helpers: bump the first matching effect ----

    fn plus_damage(&mut self, n: i32) {
        for e in &mut self.effects {
            if let Effect::Damage { amount, .. } = e {
                *amount += n;
                return;
            }
        }
    }

    fn plus_block(&mut self, n: i32) {
        for e in &mut self.effects {
            if let Effect::Block(b) = e {
                *b += n;
                return;
            }
        }
    }

    fn plus_apply(&mut self, which: Status, n: i32) {
        for e in &mut self.effects {
            if let Effect::Apply { status, amount } = e
                && *status == which
            {
                *amount += n;
                return;
            }
        }
    }

    fn plus_self(&mut self, which: Status, n: i32) {
        for e in &mut self.effects {
            if let Effect::ApplySelf { status, amount } = e
                && *status == which
            {
                *amount += n;
                return;
            }
        }
    }

    fn plus_draw(&mut self, n: u32) {
        for e in &mut self.effects {
            if let Effect::Draw(d) = e {
                *d += n;
                return;
            }
        }
    }

    fn plus_multiplier(&mut self, n: i32) {
        for e in &mut self.effects {
            if let Effect::DamageFromStatus { multiplier, .. } = e {
                *multiplier += n;
                return;
            }
        }
    }

    fn plus_added_cards(&mut self, n: u32) {
        for e in &mut self.effects {
            if let Effect::AddToHand { count, .. } = e {
                *count += n;
                return;
            }
        }
    }

    fn fewer_random_discards(&mut self, n: u32) {
        for e in &mut self.effects {
            if let Effect::DiscardRandom(d) = e {
                *d = d.saturating_sub(n);
                return;
            }
        }
    }

    fn exhaust(mut self) -> Self {
        self.exhaust = true;
        self
    }

    fn retain(mut self) -> Self {
        self.retain = true;
        self
    }

    fn ethereal(mut self) -> Self {
        self.ethereal = true;
        self
    }

    fn innate(mut self) -> Self {
        self.innate = true;
        self
    }

    fn on_discard(mut self, effects: Vec<Effect>) -> Self {
        self.on_discard = effects;
        self
    }

    /// Text for one effect.
    fn effect_segments(&self, e: &Effect, player: &Statuses, target: &Statuses) -> Vec<Segment> {
        let all = self.target == CardTarget::AllEnemies;
        let to_all = if all { " to ALL enemies" } else { "" };
        match *e {
            Effect::Damage { amount, hits } => {
                let shown = calc_attack(amount, player, target);
                let times = if hits == 1 {
                    String::new()
                } else {
                    format!(" {hits} times")
                };
                vec![
                    text("Deal "),
                    Segment::Number {
                        shown,
                        base: amount,
                    },
                    text(format!(" damage{times}{to_all}.")),
                ]
            }
            Effect::DamageFromStatus { status, multiplier } => {
                let by = if multiplier == 1 {
                    String::new()
                } else {
                    format!("{multiplier}x ")
                };
                vec![text(format!(
                    "Deal damage equal to {by}the target's {}.",
                    status.name()
                ))]
            }
            Effect::Block(n) => vec![
                text("Gain "),
                Segment::Number {
                    shown: calc_block(n, player),
                    base: n,
                },
                text(" Block."),
            ],
            Effect::Apply { status, amount } => {
                vec![text(format!("Apply {amount} {}{to_all}.", status.name()))]
            }
            Effect::DoubleStatus { status } => {
                if all {
                    vec![text(format!("Double ALL enemies' {}.", status.name()))]
                } else {
                    vec![text(format!("Double the target's {}.", status.name()))]
                }
            }
            Effect::ApplySelf { status, amount } if status.is_power() => {
                vec![text(status.power_text(amount))]
            }
            Effect::ApplySelf { status, amount } => {
                vec![text(format!("Gain {amount} {}.", status.name()))]
            }
            Effect::TakeDamage(n) => vec![text(format!("Take {n} damage."))],
            Effect::LoseHp(n) => vec![text(format!("Lose {n} HP."))],
            Effect::DrawLess(n) => vec![text(format!("Draw {n} fewer cards next turn."))],
            Effect::ExhaustHand => vec![text("Exhaust your hand.")],
            Effect::DrawExhausted => vec![text("Draw that many.")],
            Effect::EnergyExhausted => vec![text("Gain that much Energy.")],
            Effect::Draw(n) => vec![text(format!("Draw {n}."))],
            Effect::Energy(n) => vec![text(format!("Gain {n} Energy."))],
            Effect::EnergyNext(n) => vec![text(format!("Gain {n} Energy next turn."))],
            Effect::CutCostRandom { amount } => vec![text(format!(
                "A random card in your hand costs {amount} less this turn."
            ))],
            Effect::CutCostHand { amount } => vec![text(format!(
                "Cards in your hand cost {amount} less this turn."
            ))],
            Effect::CutNextCard { amount } => {
                vec![text(format!("Your next card costs {amount} less."))]
            }
            Effect::AddToHand { card, count } => {
                let name = card.def().name;
                let n = if count == 1 {
                    format!("1 {name}")
                } else {
                    format!("{count} {name}s")
                };
                vec![text(format!("Add {n} to your hand."))]
            }
            Effect::Discard(n) => vec![text(format!("Discard {n}."))],
            Effect::DiscardRandom(n) => {
                vec![text(format!(
                    "Discard {} at random.",
                    plural(n, "card", "cards")
                ))]
            }
        }
    }

    /// Rules text with damage and block adjusted for the player's statuses
    /// (Strength, Weak, Dexterity, Frail) and, if `target` is given, that
    /// enemy's (Vulnerable).
    pub fn segments(&self, player: &Statuses, target: Option<&Statuses>) -> Vec<Segment> {
        let none = Statuses::default();
        let target = target.unwrap_or(&none);

        let all = self.target == CardTarget::AllEnemies;
        let mut sentences: Vec<Vec<Segment>> = Vec::new();
        let mut i = 0;
        while i < self.effects.len() {
            // Neighbouring Applies read as one sentence: "Apply 1 Weak and 1
            // Vulnerable."
            let run: Vec<String> = self.effects[i..]
                .iter()
                .map_while(|e| match *e {
                    Effect::Apply { status, amount } => Some(format!("{amount} {}", status.name())),
                    _ => None,
                })
                .collect();
            if run.len() > 1 {
                let (last, rest) = run.split_last().expect("two or more");
                let to_all = if all { " to ALL enemies" } else { "" };
                sentences.push(vec![text(format!(
                    "Apply {} and {last}{to_all}.",
                    rest.join(", ")
                ))]);
                i += run.len();
            } else {
                sentences.push(self.effect_segments(&self.effects[i], player, target));
                i += 1;
            }
        }
        if self.x_cost
            && self.x_repeats
            && let Some(first) = sentences.first_mut()
        {
            first.insert(0, text("X times: "));
        }
        if self.cheaper_per_play {
            sentences.push(vec![text("Costs 1 less for each card played this turn.")]);
        }
        if self.unplayable {
            sentences.push(vec![text("Unplayable.")]);
        }
        if !self.end_of_turn_in_hand.is_empty() {
            let mut s = vec![text("End of turn, if in hand: ")];
            for (i, e) in self.end_of_turn_in_hand.iter().enumerate() {
                if i > 0 {
                    s.push(text(" "));
                }
                s.extend(self.effect_segments(e, player, target));
            }
            sentences.push(s);
        }
        if !self.on_discard.is_empty() {
            let mut s = vec![text("If discarded: ")];
            for (i, e) in self.on_discard.iter().enumerate() {
                if i > 0 {
                    s.push(text(" "));
                }
                s.extend(self.effect_segments(e, player, target));
            }
            sentences.push(s);
        }
        for (on, word) in [
            (self.exhaust, "Exhaust."),
            (self.retain, "Retain."),
            (self.ethereal, "Ethereal."),
            (self.innate, "Innate."),
            (self.eternal, "Eternal."),
        ] {
            if on {
                sentences.push(vec![text(word)]);
            }
        }

        // Join sentences and merge neighbouring text.
        let mut out: Vec<Segment> = Vec::new();
        for (i, sentence) in sentences.into_iter().enumerate() {
            if i > 0 {
                out.push(text(" "));
            }
            out.extend(sentence);
        }
        let mut merged: Vec<Segment> = Vec::new();
        for seg in out {
            match (merged.last_mut(), &seg) {
                (Some(Segment::Text(prev)), Segment::Text(next)) => prev.push_str(next),
                _ => merged.push(seg),
            }
        }
        // Mark the game words so they can be highlighted.
        merged
            .into_iter()
            .flat_map(|seg| match seg {
                Segment::Text(t) => split_keywords(&t)
                    .into_iter()
                    .map(|(k, s)| match k {
                        Some(k) => Segment::Keyword(k, s),
                        None => Segment::Text(s),
                    })
                    .collect::<Vec<_>>(),
                other => vec![other],
            })
            .collect()
    }

    /// Plain rules text with the printed numbers.
    pub fn description(&self) -> String {
        self.segments(&Statuses::default(), None)
            .iter()
            .map(|s| match s {
                Segment::Text(t) | Segment::Keyword(_, t) => t.clone(),
                Segment::Number { shown, .. } => shown.to_string(),
            })
            .collect()
    }

    /// The game words this card uses, once each, in the order they appear
    /// (plus Power for Power cards), for explaining them.
    /// The cards this card creates, with how many of each.
    pub fn created_cards(&self) -> Vec<(CardId, u32)> {
        let mut out: Vec<(CardId, u32)> = Vec::new();
        for e in &self.effects {
            if let Effect::AddToHand { card, count } = e {
                match out.iter_mut().find(|(id, _)| id == card) {
                    Some((_, n)) => *n += count,
                    None => out.push((*card, *count)),
                }
            }
        }
        out
    }

    pub fn keywords(&self) -> Vec<Keyword> {
        let mut out: Vec<Keyword> = Vec::new();
        for seg in self.segments(&Statuses::default(), None) {
            if let Segment::Keyword(k, _) = seg
                && !out.contains(&k)
            {
                out.push(k);
            }
        }
        if self.kind == CardKind::Power && !out.contains(&Keyword::Power) {
            out.insert(0, Keyword::Power);
        }
        if self.x_cost && !out.contains(&Keyword::X) {
            out.insert(0, Keyword::X);
        }
        out
    }

    /// What the card's first attack does to `target`: (damage per hit
    /// with statuses applied, printed damage, number of hits).
    pub fn damage_preview(&self, player: &Statuses, target: &Statuses) -> Option<(i32, i32, u32)> {
        self.effects.iter().find_map(|e| match *e {
            Effect::Damage { amount, hits } => {
                Some((calc_attack(amount, player, target), amount, hits))
            }
            Effect::DamageFromStatus { status, multiplier } => {
                let base = target.get(status) * multiplier;
                Some((calc_attack(base, player, target), base, 1))
            }
            _ => None,
        })
    }

    /// Whether the card needs a chosen or implied enemy to do anything.
    pub fn needs_enemies(&self) -> bool {
        self.effects.iter().any(|e| {
            matches!(
                e,
                Effect::Damage { .. }
                    | Effect::DamageFromStatus { .. }
                    | Effect::Apply { .. }
                    | Effect::DoubleStatus { .. }
            )
        })
    }
}

/// How common a card is in rewards and shops. Cards that are never offered have a
/// rarity for what they are instead.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum CardRarity {
    /// In the starting deck; never offered.
    Starter,
    Common,
    Uncommon,
    Rare,
    /// Only exists by being created mid-fight (tokens); never offered.
    Special,
    /// Junk that enemies put in your deck, like Burn; never offered.
    Status,
    /// Junk you take on by choice in an event; never offered.
    Curse,
}

impl CardRarity {
    /// The rarities cards can be offered at.
    pub const OFFERED: [CardRarity; 3] =
        [CardRarity::Common, CardRarity::Uncommon, CardRarity::Rare];

    pub fn name(self) -> &'static str {
        match self {
            CardRarity::Starter => "Starter",
            CardRarity::Common => "Common",
            CardRarity::Uncommon => "Uncommon",
            CardRarity::Rare => "Rare",
            CardRarity::Special => "Special",
            CardRarity::Status => "Status",
            CardRarity::Curse => "Curse",
        }
    }
}

/// Everything a card is. Describe it with the required methods; every card is a unit
/// struct in its own file under `card/`, with its numbers, upgrade and art together.
/// [`CardId`] is the small key a deck is saved with, and [`CardId::spec`] finds the struct.
///
/// To add a card: write its file, add a [`CardId`] variant, and list it in
/// [`CardId::ALL`] and [`CardId::spec`] (and in [`CardId::REWARD_POOL`] if it can be
/// offered). A test checks the lists against the rarities.
pub trait CardSpec: Send + Sync {
    fn id(&self) -> CardId;
    fn rarity(&self) -> CardRarity;
    /// Whose card it is. `None` means every character can have it (curses and status cards).
    fn character(&self) -> Option<Character>;
    /// The card as printed: name, cost, kind, target, effects and keywords.
    fn def(&self) -> CardDef;
    /// Turn the printed card into its upgraded version. Each upgrade is a modest bump
    /// (a few points, one more stack, or a cheaper cost), never a rewrite. Status cards
    /// and curses are never upgraded, so they leave this alone.
    fn upgrade(&self, _def: &mut CardDef) {}
    /// Five lines of box-drawing and block characters for the card's face. Another
    /// front end can draw something else.
    fn art(&self) -> [&'static str; 5];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum CardId {
    // Starter and early cards.
    Cut,
    Shroud,
    Fade,
    Sting,
    VenomKiss,
    Flurry,
    Gale,
    Siphon,
    // Poison.
    CreepingRot,
    FesteringCut,
    Curdle,
    Wither,
    PlagueCloud,
    Miasma,
    Fangs,
    // Many small hits.
    Skitter,
    NeedleStorm,
    SliverStorm,
    /// Created by Sliver Storm; never offered as a reward.
    Sliver,
    // Discard.
    ShuffleStep,
    LostLullaby,
    DeepSleep,
    RecklessDash,
    Grudge,
    // Block.
    DuskCloak,
    Slink,
    Slipstream,
    SwiftShadow,
    // Debuffs, energy and card flow.
    HauntingGaze,
    ColdRush,
    Ambush,
    FleetingCut,
    // Junk added by enemies.
    /// Unplayable; hurts if it is still in your hand at the end of your turn.
    Burn,
    // Curses taken on in events.
    /// Unplayable, and does nothing: a dead card.
    Doubt,
    /// Unplayable; hurts if it is still in your hand at the end of your turn.
    Ache,
    /// Unplayable and Ethereal: clogs a hand for a turn, then is gone for the fight.
    Haze,
    /// Unplayable; costs HP (past Block) if it is still in your hand at turn's end.
    Gnaw,
    /// Unplayable; slows your next draw if it is still in your hand at turn's end.
    Torpor,
    /// Unplayable and Eternal: it can never leave the deck.
    Brand,
    // The Keeper's starters.
    Singe,
    Shutter,
    Kindling,
    Flare,
    // The Keeper's rewards.
    Flicker,
    TrimTheWick,
    BankTheCoals,
    CinderPass,
    Stoke,
    LanternSwing,
    Rekindle,
    LampOil,
    Guttering,
    EmberRain,
    Pyre,
    ColdFurnace,
    SparkDance,
    Wildfire,
    FanTheFlame,
    WickTrimmer,
    BurnBright,
    TheLongNight,
    FinalWick,
    OpenTheFlue,
    Chandelier,
    /// Test cards: not in any list.
    #[cfg(test)]
    ProbeEnergyNext,
    #[cfg(test)]
    ProbeHeavy,
    #[cfg(test)]
    ProbeCutRandom,
    #[cfg(test)]
    ProbeCutHand,
    #[cfg(test)]
    ProbeCutNext,
    #[cfg(test)]
    ProbeFree,
    #[cfg(test)]
    ProbeX,
    #[cfg(test)]
    ProbeXFlat,
    #[cfg(test)]
    ProbeXExhaust,
}

impl CardId {
    pub const ALL: [CardId; 64] = [
        CardId::Cut,
        CardId::Shroud,
        CardId::Fade,
        CardId::Sting,
        CardId::VenomKiss,
        CardId::Flurry,
        CardId::Gale,
        CardId::Siphon,
        CardId::CreepingRot,
        CardId::FesteringCut,
        CardId::Curdle,
        CardId::Wither,
        CardId::PlagueCloud,
        CardId::Miasma,
        CardId::Fangs,
        CardId::Skitter,
        CardId::NeedleStorm,
        CardId::SliverStorm,
        CardId::Sliver,
        CardId::ShuffleStep,
        CardId::LostLullaby,
        CardId::DeepSleep,
        CardId::RecklessDash,
        CardId::Grudge,
        CardId::DuskCloak,
        CardId::Slink,
        CardId::Slipstream,
        CardId::SwiftShadow,
        CardId::HauntingGaze,
        CardId::ColdRush,
        CardId::Ambush,
        CardId::FleetingCut,
        CardId::Burn,
        CardId::Doubt,
        CardId::Ache,
        CardId::Haze,
        CardId::Gnaw,
        CardId::Torpor,
        CardId::Brand,
        CardId::Singe,
        CardId::Shutter,
        CardId::Kindling,
        CardId::Flare,
        CardId::Flicker,
        CardId::TrimTheWick,
        CardId::BankTheCoals,
        CardId::CinderPass,
        CardId::Stoke,
        CardId::LanternSwing,
        CardId::Rekindle,
        CardId::LampOil,
        CardId::Guttering,
        CardId::EmberRain,
        CardId::Pyre,
        CardId::ColdFurnace,
        CardId::SparkDance,
        CardId::Wildfire,
        CardId::FanTheFlame,
        CardId::WickTrimmer,
        CardId::BurnBright,
        CardId::TheLongNight,
        CardId::FinalWick,
        CardId::OpenTheFlue,
        CardId::Chandelier,
    ];

    /// Cards that can appear as combat rewards and in shops: everything but
    /// the starters and cards that only exist by being created.
    pub const REWARD_POOL: [CardId; 48] = [
        CardId::VenomKiss,
        CardId::Flurry,
        CardId::Gale,
        CardId::Siphon,
        CardId::CreepingRot,
        CardId::FesteringCut,
        CardId::Curdle,
        CardId::Wither,
        CardId::PlagueCloud,
        CardId::Miasma,
        CardId::Fangs,
        CardId::Skitter,
        CardId::NeedleStorm,
        CardId::SliverStorm,
        CardId::ShuffleStep,
        CardId::LostLullaby,
        CardId::DeepSleep,
        CardId::RecklessDash,
        CardId::Grudge,
        CardId::DuskCloak,
        CardId::Slink,
        CardId::Slipstream,
        CardId::SwiftShadow,
        CardId::HauntingGaze,
        CardId::ColdRush,
        CardId::Ambush,
        CardId::FleetingCut,
        CardId::Flicker,
        CardId::TrimTheWick,
        CardId::BankTheCoals,
        CardId::CinderPass,
        CardId::Stoke,
        CardId::LanternSwing,
        CardId::Rekindle,
        CardId::LampOil,
        CardId::Guttering,
        CardId::EmberRain,
        CardId::Pyre,
        CardId::ColdFurnace,
        CardId::SparkDance,
        CardId::Wildfire,
        CardId::FanTheFlame,
        CardId::WickTrimmer,
        CardId::BurnBright,
        CardId::TheLongNight,
        CardId::FinalWick,
        CardId::OpenTheFlue,
        CardId::Chandelier,
    ];

    /// The card itself.
    pub fn spec(self) -> &'static dyn CardSpec {
        match self {
            CardId::Cut => &cut::Cut,
            CardId::Shroud => &shroud::Shroud,
            CardId::Fade => &fade::Fade,
            CardId::Sting => &sting::Sting,
            CardId::VenomKiss => &venom_kiss::VenomKiss,
            CardId::Flurry => &flurry::Flurry,
            CardId::Gale => &gale::Gale,
            CardId::Siphon => &siphon::Siphon,
            CardId::CreepingRot => &creeping_rot::CreepingRot,
            CardId::FesteringCut => &festering_cut::FesteringCut,
            CardId::Curdle => &curdle::Curdle,
            CardId::Wither => &wither::Wither,
            CardId::PlagueCloud => &plague_cloud::PlagueCloud,
            CardId::Miasma => &miasma::Miasma,
            CardId::Fangs => &fangs::Fangs,
            CardId::Skitter => &skitter::Skitter,
            CardId::NeedleStorm => &needle_storm::NeedleStorm,
            CardId::SliverStorm => &sliver_storm::SliverStorm,
            CardId::Sliver => &sliver::Sliver,
            CardId::ShuffleStep => &shuffle_step::ShuffleStep,
            CardId::LostLullaby => &lost_lullaby::LostLullaby,
            CardId::DeepSleep => &deep_sleep::DeepSleep,
            CardId::RecklessDash => &reckless_dash::RecklessDash,
            CardId::Grudge => &grudge::Grudge,
            CardId::DuskCloak => &dusk_cloak::DuskCloak,
            CardId::Slink => &slink::Slink,
            CardId::Slipstream => &slipstream::Slipstream,
            CardId::SwiftShadow => &swift_shadow::SwiftShadow,
            CardId::HauntingGaze => &haunting_gaze::HauntingGaze,
            CardId::ColdRush => &cold_rush::ColdRush,
            CardId::Ambush => &ambush::Ambush,
            CardId::FleetingCut => &fleeting_cut::FleetingCut,
            CardId::Burn => &burn::Burn,
            CardId::Doubt => &doubt::Doubt,
            CardId::Ache => &ache::Ache,
            CardId::Haze => &haze::Haze,
            CardId::Gnaw => &gnaw::Gnaw,
            CardId::Torpor => &torpor::Torpor,
            CardId::Brand => &brand::Brand,
            CardId::Singe => &singe::Singe,
            CardId::Shutter => &shutter::Shutter,
            CardId::Kindling => &kindling::Kindling,
            CardId::Flare => &flare::Flare,
            CardId::Flicker => &flicker::Flicker,
            CardId::TrimTheWick => &trim_the_wick::TrimTheWick,
            CardId::BankTheCoals => &bank_the_coals::BankTheCoals,
            CardId::CinderPass => &cinder_pass::CinderPass,
            CardId::Stoke => &stoke::Stoke,
            CardId::LanternSwing => &lantern_swing::LanternSwing,
            CardId::Rekindle => &rekindle::Rekindle,
            CardId::LampOil => &lamp_oil::LampOil,
            CardId::Guttering => &guttering::Guttering,
            CardId::EmberRain => &ember_rain::EmberRain,
            CardId::Pyre => &pyre::Pyre,
            CardId::ColdFurnace => &cold_furnace::ColdFurnace,
            CardId::SparkDance => &spark_dance::SparkDance,
            CardId::Wildfire => &wildfire::Wildfire,
            CardId::FanTheFlame => &fan_the_flame::FanTheFlame,
            CardId::WickTrimmer => &wick_trimmer::WickTrimmer,
            CardId::BurnBright => &burn_bright::BurnBright,
            CardId::TheLongNight => &the_long_night::TheLongNight,
            CardId::FinalWick => &final_wick::FinalWick,
            CardId::OpenTheFlue => &open_the_flue::OpenTheFlue,
            CardId::Chandelier => &chandelier::Chandelier,
            #[cfg(test)]
            CardId::ProbeEnergyNext => &probe::ENERGY_NEXT,
            #[cfg(test)]
            CardId::ProbeHeavy => &probe::HEAVY,
            #[cfg(test)]
            CardId::ProbeCutRandom => &probe::CUT_RANDOM,
            #[cfg(test)]
            CardId::ProbeCutHand => &probe::CUT_HAND,
            #[cfg(test)]
            CardId::ProbeCutNext => &probe::CUT_NEXT,
            #[cfg(test)]
            CardId::ProbeFree => &probe::FREE,
            #[cfg(test)]
            CardId::ProbeX => &probe::X,
            #[cfg(test)]
            CardId::ProbeXFlat => &probe::X_FLAT,
            #[cfg(test)]
            CardId::ProbeXExhaust => &probe::X_EXHAUST,
        }
    }

    pub fn rarity(self) -> CardRarity {
        self.spec().rarity()
    }

    /// Whose card it is; `None` if every character can have it.
    pub fn character(self) -> Option<Character> {
        self.spec().character()
    }

    /// The cards that can be offered at `rarity`, in [`CardId::REWARD_POOL`]
    /// order.
    pub fn of_rarity(rarity: CardRarity, character: Character) -> Vec<CardId> {
        Self::reward_pool_for(character)
            .into_iter()
            .filter(|c| c.rarity() == rarity)
            .collect()
    }

    /// The cards a run as the character can be offered: its own, and any that every
    /// character can have.
    pub fn reward_pool_for(character: Character) -> Vec<CardId> {
        Self::REWARD_POOL
            .into_iter()
            .filter(|c| c.character().is_none_or(|owner| owner == character))
            .collect()
    }

    /// The card as printed.
    pub fn def(self) -> CardDef {
        self.spec().def()
    }

    /// The card after a rest-site upgrade. Junk can't be improved.
    pub fn upgraded_def(self) -> CardDef {
        let mut d = self.def();
        if matches!(d.kind, CardKind::StatusCard | CardKind::Curse) {
            return d;
        }
        d.upgraded = true;
        self.spec().upgrade(&mut d);
        d
    }

    pub fn def_for(self, upgraded: bool) -> CardDef {
        if upgraded {
            self.upgraded_def()
        } else {
            self.def()
        }
    }

    /// The card's face.
    pub fn art(self) -> [&'static str; 5] {
        self.spec().art()
    }
}

/// A card as it sits in the deck: which card, and whether it is upgraded.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct CardRef {
    pub id: CardId,
    pub upgraded: bool,
}

impl CardRef {
    pub fn new(id: CardId) -> CardRef {
        CardRef {
            id,
            upgraded: false,
        }
    }

    pub fn upgraded(id: CardId) -> CardRef {
        CardRef { id, upgraded: true }
    }

    pub fn def(self) -> CardDef {
        self.id.def_for(self.upgraded)
    }

    /// Whether an upgrade would improve it: not if it already is, and never
    /// junk.
    pub fn upgradable(self) -> bool {
        !self.upgraded && !matches!(self.def().kind, CardKind::StatusCard | CardKind::Curse)
    }

    /// Whether it can leave the deck (by removal or transforming). Eternal
    /// cards can't.
    pub fn removable(self) -> bool {
        !self.def().eternal
    }
}

impl From<CardId> for CardRef {
    fn from(id: CardId) -> CardRef {
        CardRef::new(id)
    }
}

/// A specific card in a fight. `uid` distinguishes duplicates (so the UI can
/// track one card as it moves between piles).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Card {
    pub uid: u32,
    pub id: CardId,
    pub upgraded: bool,
}

impl Card {
    pub fn def(self) -> CardDef {
        self.id.def_for(self.upgraded)
    }

    pub fn card_ref(self) -> CardRef {
        CardRef {
            id: self.id,
            upgraded: self.upgraded,
        }
    }
}

/// The Keeper's starting deck: twelve cards, none of which exhaust.
pub fn keeper_starter_deck() -> Vec<CardId> {
    let mut deck = vec![CardId::Singe; 5];
    deck.extend([CardId::Shutter; 5]);
    deck.push(CardId::Kindling);
    deck.push(CardId::Flare);
    deck
}

/// The Haunter's starting deck.
pub fn haunter_starter_deck() -> Vec<CardId> {
    let mut deck = vec![CardId::Cut; 5];
    deck.extend([CardId::Shroud; 5]);
    deck.push(CardId::Fade);
    deck.push(CardId::Sting);
    deck
}

#[cfg(test)]
mod tests {
    use super::*;

    const STARTERS: [CardId; 4] = [CardId::Cut, CardId::Shroud, CardId::Fade, CardId::Sting];

    #[test]
    fn every_id_resolves_to_its_own_spec() {
        let mut names = std::collections::HashSet::new();
        for id in CardId::ALL {
            assert_eq!(id.spec().id(), id);
            assert!(!id.def().upgraded, "{id:?}");
            assert!(names.insert(id.def().name), "{id:?} shares a name");
            assert!(
                id.art().iter().any(|l| !l.trim().is_empty()),
                "{id:?} has no art"
            );
        }
    }

    #[test]
    fn cards_belong_to_a_character_unless_they_are_junk() {
        for id in CardId::ALL {
            let junk = matches!(id.def().kind, CardKind::StatusCard | CardKind::Curse);
            assert_eq!(id.character().is_none(), junk, "{id:?}");
        }
        for id in haunter_starter_deck() {
            assert_eq!(id.character(), Some(Character::Haunter), "{id:?}");
        }
    }

    #[test]
    fn repeating_x_cards_never_ask_for_a_choice() {
        let probes = [CardId::ProbeX, CardId::ProbeXFlat, CardId::ProbeXExhaust];
        for id in CardId::ALL.into_iter().chain(probes) {
            let def = id.def();
            if def.x_cost && def.x_repeats {
                assert!(!def.effects.iter().any(|e| e.needs_choice()), "{id:?}");
            }
        }
    }

    #[test]
    fn x_card_text_and_label() {
        let x = CardId::ProbeX.def();
        assert_eq!(x.description(), "X times: Deal 3 damage.");
        assert_eq!(x.cost_label(), "X");
        assert!(x.keywords().contains(&Keyword::X));
        let flat = CardId::ProbeXFlat.def();
        assert_eq!(flat.description(), "Gain 5 Block.");
        assert_eq!(flat.cost_label(), "X");
        assert!(flat.keywords().contains(&Keyword::X));
        assert_eq!(CardId::Cut.def().cost_label(), "1");
        assert_eq!(CardId::Burn.def().cost_label(), "-");
        assert!(!CardId::Cut.def().keywords().contains(&Keyword::X));
    }

    #[test]
    fn the_keepers_starter_deck_matches_the_design() {
        let deck = keeper_starter_deck();
        assert_eq!(deck.len(), 12);
        let count = |id: CardId| deck.iter().filter(|c| **c == id).count();
        assert_eq!(count(CardId::Singe), 5);
        assert_eq!(count(CardId::Shutter), 5);
        assert_eq!(count(CardId::Kindling), 1);
        assert_eq!(count(CardId::Flare), 1);
        for id in deck {
            assert_eq!(id.rarity(), CardRarity::Starter, "{id:?}");
            assert_eq!(id.character(), Some(Character::Keeper), "{id:?}");
            assert!(!id.def().exhaust, "no starter exhausts: {id:?}");
        }
        let text = |id: CardId| id.def().description();
        assert_eq!(text(CardId::Singe), "Deal 6 damage.");
        assert_eq!(text(CardId::Shutter), "Gain 5 Block.");
        assert_eq!(text(CardId::Kindling), "Gain 1 Energy next turn. Draw 1.");
        assert_eq!(text(CardId::Flare), "Deal 4 damage. Gain 1 Energy.");
    }

    #[test]
    fn cost_cut_texts() {
        let text = |id: CardId| id.def().description();
        assert_eq!(
            text(CardId::ProbeCutRandom),
            "A random card in your hand costs 1 less this turn."
        );
        assert_eq!(
            text(CardId::ProbeCutHand),
            "Cards in your hand cost 1 less this turn."
        );
        assert_eq!(text(CardId::ProbeCutNext), "Your next card costs 2 less.");
    }

    #[test]
    fn energy_next_turn_text() {
        let text = CardId::ProbeEnergyNext.def().description();
        assert_eq!(text, "Gain 2 Energy next turn.");
    }

    #[test]
    fn starter_deck_has_twelve_cards() {
        assert_eq!(haunter_starter_deck().len(), 12);
    }

    #[test]
    fn all_lists_every_card_exactly_once() {
        let mut seen = std::collections::HashSet::new();
        for id in CardId::ALL {
            assert!(seen.insert(id), "{id:?} listed twice");
        }
        assert_eq!(seen.len(), 64);
    }

    #[test]
    fn reward_pool_is_everything_but_starters_and_created_cards() {
        let expected: Vec<CardId> = CardId::ALL
            .into_iter()
            .filter(|c| {
                c.rarity() != CardRarity::Starter
                    && !matches!(
                        c,
                        CardId::Sliver
                            | CardId::Burn
                            | CardId::Doubt
                            | CardId::Ache
                            | CardId::Haze
                            | CardId::Gnaw
                            | CardId::Torpor
                            | CardId::Brand
                    )
            })
            .collect();
        assert_eq!(CardId::REWARD_POOL.to_vec(), expected);
        for c in haunter_starter_deck() {
            assert!(!CardId::REWARD_POOL.contains(&c), "{c:?}");
        }
    }

    #[test]
    fn rarities_match_how_cards_are_obtained() {
        for id in CardId::ALL {
            let in_pool = CardId::REWARD_POOL.contains(&id);
            let offered = CardRarity::OFFERED.contains(&id.rarity());
            assert_eq!(in_pool, offered, "{id:?} is {:?}", id.rarity());
        }
        for id in STARTERS {
            assert_eq!(id.rarity(), CardRarity::Starter, "{id:?}");
        }
        for id in haunter_starter_deck() {
            assert_eq!(id.rarity(), CardRarity::Starter, "{id:?}");
        }
        let of = |r: CardRarity| -> Vec<CardId> {
            CardId::ALL
                .into_iter()
                .filter(|c| c.rarity() == r)
                .collect()
        };
        assert_eq!(of(CardRarity::Special), vec![CardId::Sliver]);
        assert_eq!(of(CardRarity::Status), vec![CardId::Burn]);
        assert_eq!(
            of(CardRarity::Curse),
            vec![
                CardId::Doubt,
                CardId::Ache,
                CardId::Haze,
                CardId::Gnaw,
                CardId::Torpor,
                CardId::Brand,
            ]
        );
        // The rarity says what the card is, so it agrees with the kind.
        for id in CardId::ALL {
            match id.def().kind {
                CardKind::StatusCard => assert_eq!(id.rarity(), CardRarity::Status),
                CardKind::Curse => assert_eq!(id.rarity(), CardRarity::Curse),
                _ => {}
            }
        }
    }

    #[test]
    fn every_offered_rarity_has_cards() {
        let counts: Vec<usize> = CardRarity::OFFERED
            .iter()
            .map(|&r| CardId::of_rarity(r, Character::Haunter).len())
            .collect();
        assert_eq!(counts, vec![11, 9, 7]);
        let keeper: Vec<usize> = CardRarity::OFFERED
            .iter()
            .map(|&r| CardId::of_rarity(r, Character::Keeper).len())
            .collect();
        assert_eq!(keeper, vec![6, 8, 7]);
        let both = counts.iter().sum::<usize>() + keeper.iter().sum::<usize>();
        assert_eq!(both, CardId::REWARD_POOL.len());
    }

    #[test]
    fn powers_that_shape_a_deck_are_rare() {
        for id in [CardId::Miasma, CardId::Fangs, CardId::Grudge] {
            assert_eq!(id.rarity(), CardRarity::Rare, "{id:?}");
        }
    }

    #[test]
    fn rarity_names() {
        assert_eq!(CardRarity::Uncommon.name(), "Uncommon");
        assert_eq!(CardRarity::Special.name(), "Special");
        assert_eq!(CardRarity::Status.name(), "Status");
        assert_eq!(CardRarity::Curse.name(), "Curse");
    }

    #[test]
    fn every_card_has_a_real_upgrade() {
        for id in CardId::ALL {
            if matches!(id.def().kind, CardKind::StatusCard | CardKind::Curse) {
                continue;
            }
            let (base, up) = (id.def(), id.upgraded_def());
            assert!(up.upgraded && !base.upgraded, "{id:?}");
            let unflagged = CardDef {
                upgraded: false,
                ..up.clone()
            };
            assert_ne!(base, unflagged, "{id:?} upgrade changes nothing");
            assert!(
                base.description() != up.description() || up.cost < base.cost,
                "{id:?}"
            );
            assert_eq!(base.name, up.name, "{id:?}");
            assert_eq!(base.kind, up.kind, "{id:?}");
            assert_eq!(base.target, up.target, "{id:?}");
            assert!(up.cost <= base.cost, "{id:?} got dearer");
            // Keywords stay as they are.
            assert_eq!(
                (base.exhaust, base.retain, base.ethereal, base.innate),
                (up.exhaust, up.retain, up.ethereal, up.innate),
                "{id:?}"
            );
        }
    }

    #[test]
    fn status_cards_cannot_be_upgraded() {
        assert_eq!(
            CardId::Burn.upgraded_def().description(),
            CardId::Burn.def().description()
        );
        assert!(!CardId::Burn.upgraded_def().upgraded);
    }

    #[test]
    fn curses_are_unplayable_and_cannot_be_upgraded() {
        for id in [CardId::Doubt, CardId::Ache] {
            let d = id.def();
            assert!(d.unplayable && d.kind == CardKind::Curse, "{id:?}");
            assert!(!CardRef::new(id).upgradable());
            assert!(!id.upgraded_def().upgraded);
        }
        assert_eq!(CardId::Doubt.def().description(), "Unplayable.");
        assert_eq!(
            CardId::Ache.def().description(),
            "Unplayable. End of turn, if in hand: Take 1 damage."
        );
        assert!(CardRef::new(CardId::Cut).upgradable());
        assert!(!CardRef::upgraded(CardId::Cut).upgradable());
    }

    #[test]
    fn the_other_curses_say_what_they_do() {
        for id in [CardId::Haze, CardId::Gnaw, CardId::Torpor, CardId::Brand] {
            let d = id.def();
            assert!(d.unplayable && d.kind == CardKind::Curse, "{id:?}");
            assert!(!CardRef::new(id).upgradable());
            assert_eq!(id.rarity(), CardRarity::Curse);
            assert!(!CardId::REWARD_POOL.contains(&id));
        }
        assert_eq!(CardId::Haze.def().description(), "Unplayable. Ethereal.");
        assert_eq!(
            CardId::Gnaw.def().description(),
            "Unplayable. End of turn, if in hand: Lose 2 HP."
        );
        assert_eq!(
            CardId::Torpor.def().description(),
            "Unplayable. End of turn, if in hand: Draw 2 fewer cards next turn."
        );
        assert_eq!(CardId::Brand.def().description(), "Unplayable. Eternal.");
        assert!(CardId::Brand.def().keywords().contains(&Keyword::Eternal));
    }

    #[test]
    fn only_eternal_cards_cannot_leave_the_deck() {
        for id in CardId::ALL {
            assert_eq!(CardRef::new(id).removable(), id != CardId::Brand, "{id:?}");
        }
    }

    #[test]
    fn burn_is_unplayable_junk_that_bites() {
        let d = CardId::Burn.def();
        assert!(d.unplayable);
        assert_eq!(d.kind, CardKind::StatusCard);
        assert_eq!(
            d.description(),
            "Unplayable. End of turn, if in hand: Take 2 damage."
        );
        assert!(d.keywords().contains(&Keyword::Unplayable));
    }

    #[test]
    fn upgrades_are_modest() {
        // Raising a number never more than doubles it, and a card never both
        // gets cheaper and gets bigger numbers.
        for id in CardId::ALL {
            let (base, up) = (id.def(), id.upgraded_def());
            let nums = |d: &CardDef| -> Vec<i32> {
                d.segments(&Statuses::default(), None)
                    .into_iter()
                    .filter_map(|s| match s {
                        Segment::Number { base, .. } => Some(base),
                        _ => None,
                    })
                    .collect()
            };
            let (b, u) = (nums(&base), nums(&up));
            assert_eq!(b.len(), u.len(), "{id:?}");
            for (x, y) in b.iter().zip(&u) {
                assert!(y <= &(x * 2), "{id:?}: {x} -> {y}");
            }
            if up.cost < base.cost {
                assert_eq!(b, u, "{id:?} is cheaper and bigger");
            }
        }
    }

    #[test]
    fn sting_plus_weakens_for_two_turns_and_hits_a_little_harder() {
        let (base, up) = (CardId::Sting.def(), CardId::Sting.upgraded_def());
        assert_eq!(base.description(), "Deal 3 damage. Apply 1 Weak.");
        assert_eq!(up.description(), "Deal 4 damage. Apply 2 Weak.");
        assert_eq!(up.display_name(), "Sting+");
        assert_eq!(base.display_name(), "Sting");
    }

    #[test]
    fn upgraded_cards_keep_their_rules() {
        assert!(CardId::Slink.upgraded_def().retain);
        assert!(CardId::Wither.upgraded_def().exhaust);
        assert_eq!(CardId::Curdle.upgraded_def().cost, 1);
        assert_eq!(
            CardId::SliverStorm.upgraded_def().description(),
            "Add 4 Slivers to your hand. Exhaust."
        );
        assert_eq!(
            CardId::RecklessDash.upgraded_def().description(),
            "Draw 3. Discard 1 card at random."
        );
    }

    #[test]
    fn only_cards_that_add_cards_report_created_ones() {
        assert_eq!(CardId::Cut.def().created_cards(), vec![]);
        let storm = CardId::SliverStorm.def().created_cards();
        assert_eq!(storm.len(), 1);
        assert_eq!(storm[0].0, CardId::Sliver);
        let up = CardId::SliverStorm.upgraded_def().created_cards();
        assert_eq!(up[0].1, storm[0].1 + 1);
    }

    #[test]
    fn card_refs_resolve_to_the_right_def() {
        assert!(!CardRef::new(CardId::Cut).def().upgraded);
        assert!(CardRef::upgraded(CardId::Cut).def().upgraded);
        assert_eq!(CardRef::from(CardId::Cut), CardRef::new(CardId::Cut));
        let c = Card {
            uid: 1,
            id: CardId::Cut,
            upgraded: true,
        };
        assert_eq!(c.def(), CardId::Cut.upgraded_def());
        assert_eq!(c.card_ref(), CardRef::upgraded(CardId::Cut));
    }

    #[test]
    fn card_text_marks_its_keywords() {
        let segs = CardId::Sting.def().segments(&Statuses::default(), None);
        assert!(segs.contains(&Segment::Keyword(Keyword::Weak, "Weak".to_string())));
        assert_eq!(CardId::Sting.def().keywords(), vec![Keyword::Weak]);
        assert_eq!(
            CardId::Slink.def().keywords(),
            vec![Keyword::Block, Keyword::Retain]
        );
        // Powers always explain what a Power is.
        assert_eq!(CardId::Miasma.def().keywords()[0], Keyword::Power);
        assert!(CardId::Miasma.def().keywords().contains(&Keyword::Poison));
        // Plain text is unchanged by the marking.
        assert_eq!(CardId::Cut.def().description(), "Deal 6 damage.");
    }

    #[test]
    fn every_keyword_in_card_text_can_be_explained() {
        for id in CardId::ALL {
            for up in [false, true] {
                for k in id.def_for(up).keywords() {
                    assert!(!k.explain().is_empty(), "{id:?} {k:?}");
                }
            }
        }
        // And the common ones really do show up somewhere.
        let seen: std::collections::HashSet<Keyword> = CardId::ALL
            .iter()
            .flat_map(|c| c.def().keywords())
            .collect();
        for k in [
            Keyword::Weak,
            Keyword::Vulnerable,
            Keyword::Poison,
            Keyword::Block,
            Keyword::Exhaust,
            Keyword::Retain,
            Keyword::Ethereal,
            Keyword::Innate,
            Keyword::Discard,
            Keyword::Energy,
            Keyword::Dexterity,
            Keyword::Eternal,
            Keyword::Power,
        ] {
            assert!(seen.contains(&k), "{k:?} appears on no card");
        }
    }

    #[test]
    fn card_names_are_unique() {
        let mut names = std::collections::HashSet::new();
        for id in CardId::ALL {
            assert!(names.insert(id.def().name), "{id:?}");
        }
    }

    #[test]
    fn discard_is_always_last_effect() {
        for id in CardId::ALL {
            let effects = id.def().effects;
            for (i, e) in effects.iter().enumerate() {
                if matches!(e, Effect::Discard(_)) {
                    assert_eq!(i, effects.len() - 1, "{id:?}");
                }
            }
        }
    }

    #[test]
    fn discard_triggers_never_need_a_choice_or_a_target() {
        for id in CardId::ALL {
            for e in id.def().on_discard {
                assert!(
                    matches!(
                        e,
                        Effect::Draw(_)
                            | Effect::Energy(_)
                            | Effect::Block(_)
                            | Effect::ApplySelf { .. }
                    ),
                    "{id:?}: {e:?}"
                );
            }
        }
    }

    #[test]
    fn a_card_targets_enemies_exactly_when_it_affects_them() {
        for id in CardId::ALL {
            let def = id.def();
            assert_eq!(
                def.needs_enemies(),
                def.target != CardTarget::None,
                "{id:?}: target {:?} vs effects {:?}",
                def.target,
                def.effects
            );
        }
    }

    #[test]
    fn powers_apply_power_statuses_and_nothing_else_is_a_power() {
        for id in CardId::ALL {
            let def = id.def();
            let applies_power = def
                .effects
                .iter()
                .any(|e| matches!(e, Effect::ApplySelf { status, .. } if status.is_power()));
            if applies_power {
                assert_eq!(def.kind, CardKind::Power, "{id:?}");
            }
            if def.kind == CardKind::Power {
                assert_eq!(def.target, CardTarget::None, "{id:?}");
                assert!(!def.exhaust, "powers leave play on their own: {id:?}");
            }
        }
    }

    #[test]
    fn costs_are_sane() {
        for id in CardId::ALL {
            let c = id.def().cost;
            assert!((0..=4).contains(&c), "{id:?} costs {c}");
        }
    }

    #[test]
    fn keywords_show_in_the_text() {
        assert!(CardId::Slink.def().description().contains("Retain."));
        assert!(
            CardId::FleetingCut
                .def()
                .description()
                .contains("Ethereal.")
        );
        assert!(CardId::Ambush.def().description().contains("Innate."));
        assert!(CardId::Siphon.def().description().contains("Exhaust."));
        assert!(
            CardId::LostLullaby
                .def()
                .description()
                .contains("If discarded: Gain 1 Energy.")
        );
    }

    #[test]
    fn new_effect_texts() {
        assert_eq!(
            CardId::Curdle.def().description(),
            "Double the target's Poison. Exhaust."
        );
        assert_eq!(
            CardId::Wither.def().description(),
            "Deal damage equal to 2x the target's Poison. Exhaust."
        );
        assert_eq!(
            CardId::SliverStorm.def().description(),
            "Add 3 Slivers to your hand. Exhaust."
        );
        assert_eq!(
            CardId::RecklessDash.def().description(),
            "Draw 3. Discard 2 cards at random."
        );
        assert_eq!(
            CardId::NeedleStorm.def().description(),
            "Deal 3 damage 2 times to ALL enemies."
        );
        assert_eq!(
            CardId::HauntingGaze.def().description(),
            "Apply 1 Weak and 1 Vulnerable to ALL enemies."
        );
        assert_eq!(
            CardId::HauntingGaze.upgraded_def().description(),
            "Apply 2 Weak and 2 Vulnerable to ALL enemies."
        );
    }

    #[test]
    fn power_texts_say_what_the_power_does() {
        assert_eq!(
            CardId::Miasma.def().description(),
            "Turn start: 1 Poison to ALL enemies."
        );
        assert_eq!(
            CardId::DuskCloak.def().description(),
            "Turn end: gain 3 Block."
        );
        assert_eq!(
            CardId::Fangs.def().description(),
            "Unblocked hits apply 1 Poison."
        );
        assert_eq!(
            CardId::Grudge.def().description(),
            "On discard: 3 damage to ALL enemies."
        );
        assert_eq!(CardId::SwiftShadow.def().description(), "Gain 2 Dexterity.");
    }

    #[test]
    fn descriptions_are_tidy_and_not_too_long_for_a_card() {
        for id in CardId::ALL {
            let d = id.def().description();
            assert!(!d.is_empty(), "{id:?}");
            assert!(!d.contains("  "), "{id:?}: {d:?}");
            assert!(!d.ends_with(' '), "{id:?}: {d:?}");
            assert!(
                d.chars().count() <= 70,
                "{id:?} text too long to fit a card: {d:?}"
            );
        }
    }

    fn numbers(segs: &[Segment]) -> Vec<(i32, i32)> {
        segs.iter()
            .filter_map(|s| match s {
                Segment::Number { shown, base } => Some((*shown, *base)),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn all_enemy_cards_say_so() {
        assert_eq!(
            CardId::Gale.def().description(),
            "Deal 4 damage to ALL enemies."
        );
        // Single-target and self cards don't.
        assert!(!CardId::Cut.def().description().contains("ALL"));
        assert!(!CardId::Shroud.def().description().contains("ALL"));
        // Every area card says so somewhere.
        for id in CardId::ALL {
            let def = id.def();
            if def.target == CardTarget::AllEnemies {
                assert!(def.description().contains("ALL enemies"), "{id:?}");
            }
        }
    }

    #[test]
    fn strength_raises_and_weak_lowers_the_shown_damage() {
        let cut = CardId::Cut.def();
        let mut strong = Statuses::default();
        strong.add(Status::Strength, 3);
        assert_eq!(numbers(&cut.segments(&strong, None)), vec![(9, 6)]);
        let mut weak = Statuses::default();
        weak.add(Status::Weak, 1);
        assert_eq!(numbers(&cut.segments(&weak, None)), vec![(4, 6)]);
        assert_eq!(
            numbers(&cut.segments(&Statuses::default(), None)),
            vec![(6, 6)]
        );
    }

    #[test]
    fn a_vulnerable_target_raises_the_shown_damage() {
        let cut = CardId::Cut.def();
        let mut vuln = Statuses::default();
        vuln.add(Status::Vulnerable, 1);
        let me = Statuses::default();
        assert_eq!(numbers(&cut.segments(&me, Some(&vuln))), vec![(9, 6)]);
        // Without a target in mind, vulnerability isn't known.
        assert_eq!(numbers(&cut.segments(&me, None)), vec![(6, 6)]);
    }

    #[test]
    fn dexterity_and_frail_change_the_shown_block() {
        let shroud = CardId::Shroud.def();
        let mut dex = Statuses::default();
        dex.add(Status::Dexterity, 2);
        assert_eq!(numbers(&shroud.segments(&dex, None)), vec![(7, 5)]);
        let mut frail = Statuses::default();
        frail.add(Status::Frail, 1);
        assert_eq!(numbers(&shroud.segments(&frail, None)), vec![(3, 5)]);
    }

    #[test]
    fn segments_and_description_agree() {
        for id in CardId::ALL {
            let def = id.def();
            let from_segments: String = def
                .segments(&Statuses::default(), None)
                .iter()
                .map(|s| match s {
                    Segment::Text(t) | Segment::Keyword(_, t) => t.clone(),
                    Segment::Number { shown, .. } => shown.to_string(),
                })
                .collect();
            assert_eq!(from_segments, def.description(), "{id:?}");
        }
    }

    #[test]
    fn only_damage_and_block_numbers_are_adjustable() {
        for id in CardId::ALL {
            let def = id.def();
            let expected = def
                .effects
                .iter()
                .chain(def.on_discard.iter())
                .filter(|e| matches!(e, Effect::Damage { .. } | Effect::Block(_)))
                .count();
            assert_eq!(
                numbers(&def.segments(&Statuses::default(), None)).len(),
                expected,
                "{id:?}"
            );
        }
    }

    #[test]
    fn damage_preview() {
        let cut = CardId::Cut.def();
        let me = Statuses::default();
        let mut vuln = Statuses::default();
        vuln.add(Status::Vulnerable, 1);
        assert_eq!(cut.damage_preview(&me, &vuln), Some((9, 6, 1)));
        assert_eq!(
            CardId::Flurry.def().damage_preview(&me, &vuln),
            Some((4, 3, 3))
        );
        assert_eq!(CardId::Shroud.def().damage_preview(&me, &vuln), None);
    }

    #[test]
    fn wither_previews_twice_the_targets_poison() {
        let wither = CardId::Wither.def();
        let me = Statuses::default();
        let mut target = Statuses::default();
        target.add(Status::Poison, 6);
        assert_eq!(wither.damage_preview(&me, &target), Some((12, 12, 1)));
        target.add(Status::Vulnerable, 1);
        assert_eq!(wither.damage_preview(&me, &target), Some((18, 12, 1)));
        // Nothing to detonate: zero.
        assert_eq!(
            wither.damage_preview(&me, &Statuses::default()),
            Some((0, 0, 1))
        );
    }

    #[test]
    fn descriptions() {
        assert_eq!(CardId::Cut.def().description(), "Deal 6 damage.");
        assert_eq!(CardId::Flurry.def().description(), "Deal 3 damage 3 times.");
        assert_eq!(CardId::Siphon.def().description(), "Draw 2. Exhaust.");
        assert_eq!(
            CardId::Sting.def().description(),
            "Deal 3 damage. Apply 1 Weak."
        );
    }
}
