//! Card definitions. Each card lives in its own file: a cost, a few keywords and a
//! [`CardSpec::script`] saying what it does. The script records a list of [`Effect`]s
//! (one-off effects are a [`Custom`] in the card's own file). Rules text, previews and
//! the fight all read that list, so text and behaviour can't drift apart.

use crate::character::Character;
use crate::combat::{calc_attack, calc_block};
use crate::keyword::{Keyword, split_keywords};
use crate::status::{Status, Statuses};

pub mod ache;
pub mod acorn_seed_bed;
pub mod ambush;
pub mod bank_the_coals;
pub mod barbed_wick;
pub mod bark_tea;
pub mod black_morel;
pub mod blood_price;
pub mod borrowed_hand;
pub mod bramble_veil;
pub mod brand;
pub mod briar_hide;
pub mod burn;
pub mod burn_bright;
pub mod cap;
pub mod capstone;
pub mod censer;
pub mod chandelier;
pub mod cinder_pass;
pub mod cold_furnace;
pub mod cold_rush;
pub mod compost_dart;
pub mod creeping_rot;
pub mod crooked_stem;
pub mod curdle;
pub mod cut;
pub mod deep_roots;
pub mod deep_sleep;
pub mod doubt;
pub mod dusk_cloak;
pub mod echo_chamber;
pub mod ember_rain;
pub mod etching_needle;
pub mod fade;
pub mod fairy_ring;
pub mod fan_the_flame;
pub mod fangs;
pub mod festering_cut;
pub mod final_wick;
pub mod flare;
pub mod fleeting_cut;
pub mod flicker;
pub mod flurry;
pub mod gale;
pub mod giant_parasol;
pub mod gill_volley;
pub mod gnaw;
pub mod grudge;
pub mod guttering;
pub mod haunting_gaze;
pub mod haze;
pub mod hedge_of_gills;
pub mod hired_knife;
pub mod kindling;
pub mod lamp_oil;
pub mod lantern_swing;
pub mod last_spore;
pub mod last_stand;
pub mod lost_lullaby;
pub mod miasma;
pub mod moss_shield;
pub mod mulch;
pub mod mush_jab;
pub mod mushroom_milk;
pub mod needle_rot;
pub mod needle_storm;
pub mod nettle_cap;
pub mod nightcap;
pub mod open_the_flue;
pub mod plague_cloud;
#[cfg(test)]
mod probe;
pub mod puffball;
pub mod pustule;
pub mod pyre;
pub mod rain_jar;
pub mod reckless_dash;
pub mod rekindle;
pub mod ring_of_rot;
pub mod root_cellar;
pub mod root_stitch;
pub mod rot_sling;
pub mod second_breath;
pub mod seed_bed;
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
pub mod spore_shot;
pub mod sporeglass;
pub mod stem;
pub mod still_water;
pub mod sting;
pub mod stoke;
pub mod stolen_hour;
pub mod swift_shadow;
pub mod temper;
pub mod the_long_night;
pub mod torpor;
pub mod trim_the_wick;
pub mod understory;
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
    /// Junk that stays in the deck until you pay to remove it. Mostly taken on by choice
    /// (an event's bargain); some enemies also add Haze, Gnaw and Doubt.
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

/// What cards (and enemy moves) do, shared with everything that acts: see [`crate::effect`].
pub use crate::effect::{Custom, Effect, Script};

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
            Effect::MushAttack {
                amount,
                hp_multiplier,
                hits,
            } => {
                let scaled = match hp_multiplier {
                    0 => String::new(),
                    1 => " + his HP".into(),
                    n => format!(" + {n}x his HP"),
                };
                let times = if hits == 1 {
                    String::new()
                } else {
                    format!(" {hits} times")
                };
                vec![
                    text("Mush deals "),
                    Segment::Number {
                        shown: amount,
                        base: amount,
                    },
                    text(format!("{scaled} damage{times}.")),
                ]
            }
            Effect::Custom(custom, arg) => vec![text((custom.text)(arg))],
            Effect::GrowMush(n) => vec![text(format!("Grow {n}."))],
            Effect::HealMush(n) => vec![text(format!("Heal Mush {n}."))],
            Effect::HealMushFully => vec![text("Full heal,")],
            Effect::RemoveMush => vec![text("Remove him.")],
            Effect::Damage { amount, hits } => {
                let shown = calc_attack(amount + target.get(Status::Spore), player, target);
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
            Effect::DamageFromStatus {
                status,
                multiplier,
                base,
            } => {
                let by = if multiplier == 1 {
                    String::new()
                } else {
                    format!("{multiplier}x ")
                };
                if base > 0 {
                    vec![text(format!(
                        "Deal damage equal to {by}{} + {base}.",
                        status.name()
                    ))]
                } else {
                    vec![text(format!(
                        "Deal damage equal to {by}the target's {}.",
                        status.name()
                    ))]
                }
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
            Effect::ApplyAllies { status, amount } => {
                vec![text(format!("Allies gain {amount} {}.", status.name()))]
            }
            Effect::AddToDiscard { card, count } => {
                let name = card.def().name;
                vec![text(format!("Add {count} {name} to your discard pile."))]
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
            Effect::Pin(n) => vec![text(Status::Pin.power_text(n))],
            Effect::Draw(n) => vec![text(format!("Draw {n}."))],
            Effect::Energy(n) => vec![text(format!("Gain {n} Energy."))],
            Effect::EnergyNext(n) => vec![text(format!("Gain {n} Energized."))],
            Effect::Borrow { energy, debt } => vec![text(format!(
                "Gain {energy} Energy. Owe {debt} gold when the fight is won."
            ))],
            Effect::Owe(n) => vec![text(format!("Owe {n} gold when the fight is won."))],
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
        if self.retain && self.effects.contains(&Effect::HealMushFully) {
            sentences.push(vec![text("Retain.")]);
        }
        let mut i = 0;
        while i < self.effects.len() {
            match self.effects[i..] {
                [
                    Effect::Damage { amount, hits: 1 },
                    Effect::Apply {
                        status: Status::Spore,
                        amount: spore,
                    },
                    ..,
                ] if all => {
                    sentences.push(vec![
                        text("Deal "),
                        Segment::Number {
                            shown: calc_attack(amount + target.get(Status::Spore), player, target),
                            base: amount,
                        },
                        text(format!(" damage and {spore} Spore to ALL enemies.")),
                    ]);
                    i += 2;
                    continue;
                }
                [
                    Effect::GrowMush(n),
                    Effect::HealMushFully,
                    Effect::Block(block),
                    ..,
                ] => {
                    sentences.push(vec![
                        text(format!("Grow {n}. Full heal, +")),
                        Segment::Number {
                            shown: calc_block(block, player),
                            base: block,
                        },
                        text(" Block."),
                    ]);
                    i += 3;
                    continue;
                }
                _ => {}
            }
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
            (
                self.retain && !self.effects.contains(&Effect::HealMushFully),
                "Retain.",
            ),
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
        // Power is spent by the next Attack, and adds to every hit of it.
        let power = if self.kind == CardKind::Attack {
            player.get(Status::Power)
        } else {
            0
        };
        self.effects.iter().find_map(|e| match *e {
            Effect::Damage { amount, hits } => {
                let spore = target.get(Status::Spore);
                Some((
                    calc_attack(amount + power + spore, player, target),
                    amount,
                    hits,
                ))
            }
            Effect::DamageFromStatus {
                status,
                multiplier,
                base,
            } => {
                let base = target.get(status) * multiplier + base;
                Some((calc_attack(base + power, player, target), base, 1))
            }
            _ => None,
        })
    }

    /// Whether Mush is the one who hits (the animations send him at the target).
    pub fn attacks_with_mush(&self) -> bool {
        self.effects
            .iter()
            .any(|e| matches!(e, Effect::MushAttack { .. }))
    }

    pub fn requires_mush(&self) -> bool {
        self.effects.iter().any(|effect| {
            if let Effect::Custom(custom, _) = effect {
                return custom.needs_mush;
            }
            matches!(effect, Effect::MushAttack { .. } | Effect::HealMush(_))
        })
    }

    /// Whether the card has this custom effect.
    pub(crate) fn has_custom(&self, which: &Custom) -> bool {
        self.effects
            .iter()
            .any(|e| matches!(e, Effect::Custom(c, _) if c.name == which.name))
    }

    /// Whether the card needs a chosen or implied enemy to do anything.
    pub fn needs_enemies(&self) -> bool {
        self.effects.iter().any(|e| {
            if let Effect::Custom(custom, _) = e {
                return custom.needs_enemies;
            }
            matches!(
                e,
                Effect::Damage { .. }
                    | Effect::MushAttack { .. }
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
    /// Junk you take on in an event, or that some enemies add; never offered.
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
/// struct in its own file under `card/`, with its numbers and upgrade together.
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
    /// The card as printed: name, cost, kind, target and keywords. A card that has a
    /// [`CardSpec::script`] leaves its effects empty here.
    fn def(&self) -> CardDef;
    /// What the card does, once, for the card at upgrade level `up` (0 is the printed
    /// card, 1 the first upgrade; today nothing goes past 1, so `up > 0` means upgraded). Its
    /// numbers, base and upgraded, live here. Cards that do not write one list their
    /// effects in [`CardSpec::def`] and change them in [`CardSpec::upgrade`].
    fn script(&self, _up: u32, _s: &mut Script) {}
    /// Turn the printed card into its upgraded version. Each upgrade is a modest bump
    /// (a few points, one more stack, or a cheaper cost), never a rewrite. Status cards
    /// and curses are never upgraded, so they leave this alone.
    fn upgrade(&self, _def: &mut CardDef) {}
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
    // Curses: taken on in events; some enemies also add Doubt, Gnaw and Haze.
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
    Stem,
    Cap,
    SeedBed,
    SporeShot,
    MushJab,
    BarkTea,
    Mulch,
    GillVolley,
    Puffball,
    RainJar,
    Understory,
    CompostDart,
    RootStitch,
    CrookedStem,
    Sporeglass,
    RootCellar,
    Nightcap,
    Capstone,
    FairyRing,
    MushroomMilk,
    RotSling,
    HedgeOfGills,
    DeepRoots,
    NeedleRot,
    Pustule,
    MossShield,
    GiantParasol,
    BlackMorel,
    RingOfRot,
    LastSpore,
    BrambleVeil,
    BriarHide,
    BarbedWick,
    NettleCap,
    AcornSeedBed,
    // Gray cards: no character; found in shops, Ancient relics and events.
    BloodPrice,
    Temper,
    BorrowedHand,
    EtchingNeedle,
    HiredKnife,
    Censer,
    SecondBreath,
    LastStand,
    EchoChamber,
    StillWater,
    StolenHour,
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
    #[cfg(test)]
    ProbePin,
}

impl CardId {
    pub const ALL: [CardId; 110] = [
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
        CardId::Stem,
        CardId::Cap,
        CardId::SeedBed,
        CardId::SporeShot,
        CardId::MushJab,
        CardId::BarkTea,
        CardId::Mulch,
        CardId::GillVolley,
        CardId::Puffball,
        CardId::RainJar,
        CardId::Understory,
        CardId::CompostDart,
        CardId::RootStitch,
        CardId::CrookedStem,
        CardId::Sporeglass,
        CardId::RootCellar,
        CardId::Nightcap,
        CardId::Capstone,
        CardId::FairyRing,
        CardId::MushroomMilk,
        CardId::RotSling,
        CardId::HedgeOfGills,
        CardId::DeepRoots,
        CardId::NeedleRot,
        CardId::Pustule,
        CardId::MossShield,
        CardId::GiantParasol,
        CardId::BlackMorel,
        CardId::RingOfRot,
        CardId::LastSpore,
        CardId::BrambleVeil,
        CardId::BriarHide,
        CardId::BarbedWick,
        CardId::NettleCap,
        CardId::AcornSeedBed,
        CardId::BloodPrice,
        CardId::Temper,
        CardId::BorrowedHand,
        CardId::EtchingNeedle,
        CardId::HiredKnife,
        CardId::Censer,
        CardId::SecondBreath,
        CardId::LastStand,
        CardId::EchoChamber,
        CardId::StillWater,
        CardId::StolenHour,
    ];

    /// The gray cards: no character, never in [`CardId::REWARD_POOL`]. Found in shops,
    /// Ancient relics and events.
    pub const GRAY: [CardId; 11] = [
        CardId::BloodPrice,
        CardId::Temper,
        CardId::BorrowedHand,
        CardId::EtchingNeedle,
        CardId::HiredKnife,
        CardId::Censer,
        CardId::SecondBreath,
        CardId::LastStand,
        CardId::EchoChamber,
        CardId::StillWater,
        CardId::StolenHour,
    ];

    /// Cards that can appear as combat rewards and in shops: everything but
    /// the starters and cards that only exist by being created.
    pub const REWARD_POOL: [CardId; 77] = [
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
        CardId::BarkTea,
        CardId::Mulch,
        CardId::GillVolley,
        CardId::Puffball,
        CardId::RainJar,
        CardId::Understory,
        CardId::CompostDart,
        CardId::RootStitch,
        CardId::CrookedStem,
        CardId::Sporeglass,
        CardId::RootCellar,
        CardId::Nightcap,
        CardId::Capstone,
        CardId::FairyRing,
        CardId::MushroomMilk,
        CardId::RotSling,
        CardId::HedgeOfGills,
        CardId::DeepRoots,
        CardId::NeedleRot,
        CardId::Pustule,
        CardId::MossShield,
        CardId::GiantParasol,
        CardId::BlackMorel,
        CardId::RingOfRot,
        CardId::LastSpore,
        CardId::BrambleVeil,
        CardId::BriarHide,
        CardId::BarbedWick,
        CardId::NettleCap,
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
            CardId::Stem => &stem::Stem,
            CardId::Cap => &cap::Cap,
            CardId::SeedBed => &seed_bed::SeedBed,
            CardId::SporeShot => &spore_shot::SporeShot,
            CardId::MushJab => &mush_jab::MushJab,
            CardId::BarkTea => &bark_tea::BarkTea,
            CardId::Mulch => &mulch::Mulch,
            CardId::GillVolley => &gill_volley::GillVolley,
            CardId::Puffball => &puffball::Puffball,
            CardId::RainJar => &rain_jar::RainJar,
            CardId::Understory => &understory::Understory,
            CardId::CompostDart => &compost_dart::CompostDart,
            CardId::RootStitch => &root_stitch::RootStitch,
            CardId::CrookedStem => &crooked_stem::CrookedStem,
            CardId::Sporeglass => &sporeglass::Sporeglass,
            CardId::RootCellar => &root_cellar::RootCellar,
            CardId::Nightcap => &nightcap::Nightcap,
            CardId::Capstone => &capstone::Capstone,
            CardId::FairyRing => &fairy_ring::FairyRing,
            CardId::MushroomMilk => &mushroom_milk::MushroomMilk,
            CardId::RotSling => &rot_sling::RotSling,
            CardId::HedgeOfGills => &hedge_of_gills::HedgeOfGills,
            CardId::DeepRoots => &deep_roots::DeepRoots,
            CardId::NeedleRot => &needle_rot::NeedleRot,
            CardId::Pustule => &pustule::Pustule,
            CardId::MossShield => &moss_shield::MossShield,
            CardId::GiantParasol => &giant_parasol::GiantParasol,
            CardId::BlackMorel => &black_morel::BlackMorel,
            CardId::RingOfRot => &ring_of_rot::RingOfRot,
            CardId::LastSpore => &last_spore::LastSpore,
            CardId::BrambleVeil => &bramble_veil::BrambleVeil,
            CardId::BriarHide => &briar_hide::BriarHide,
            CardId::BarbedWick => &barbed_wick::BarbedWick,
            CardId::NettleCap => &nettle_cap::NettleCap,
            CardId::AcornSeedBed => &acorn_seed_bed::AcornSeedBed,
            CardId::BloodPrice => &blood_price::BloodPrice,
            CardId::Temper => &temper::Temper,
            CardId::BorrowedHand => &borrowed_hand::BorrowedHand,
            CardId::EtchingNeedle => &etching_needle::EtchingNeedle,
            CardId::HiredKnife => &hired_knife::HiredKnife,
            CardId::Censer => &censer::Censer,
            CardId::SecondBreath => &second_breath::SecondBreath,
            CardId::LastStand => &last_stand::LastStand,
            CardId::EchoChamber => &echo_chamber::EchoChamber,
            CardId::StillWater => &still_water::StillWater,
            CardId::StolenHour => &stolen_hour::StolenHour,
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
            #[cfg(test)]
            CardId::ProbePin => &probe::PIN,
        }
    }

    pub fn rarity(self) -> CardRarity {
        self.spec().rarity()
    }

    /// Whose card it is; `None` if every character can have it.
    pub fn character(self) -> Option<Character> {
        self.spec().character()
    }

    /// Whether this is a gray card (see [`CardId::GRAY`]).
    pub fn is_gray(self) -> bool {
        self.character().is_none() && Self::GRAY.contains(&self)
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
        let spec = self.spec();
        let mut d = spec.def();
        scripted(spec, 0, &mut d);
        d
    }

    /// The card after a rest-site upgrade. Junk can't be improved.
    pub fn upgraded_def(self) -> CardDef {
        let mut d = self.def();
        if matches!(d.kind, CardKind::StatusCard | CardKind::Curse) {
            return d;
        }
        d.upgraded = true;
        self.spec().upgrade(&mut d);
        scripted(self.spec(), 1, &mut d);
        d
    }

    pub fn def_for(self, upgraded: bool) -> CardDef {
        if upgraded {
            self.upgraded_def()
        } else {
            self.def()
        }
    }
}

/// `n` distinct gray cards, at random; fewer if there are fewer gray cards.
pub fn gray_choice(rng: &mut crate::seed::Rng, n: usize) -> Vec<CardId> {
    let mut all = CardId::GRAY.to_vec();
    rng.shuffle(&mut all);
    all.truncate(n);
    all
}

/// Fill in the effects from the card's script, if it has one.
fn scripted(spec: &dyn CardSpec, up: u32, d: &mut CardDef) {
    let mut script = Script::default();
    spec.script(up, &mut script);
    debug_assert!(
        up > 0 || script.is_empty() || d.effects.is_empty(),
        "{:?} lists effects in def() and in script()",
        spec.id()
    );
    if !script.is_empty() {
        d.effects = script.into_effects();
    }
}

/// A card as it sits in the deck: which card, whether it is upgraded, and whether a relic
/// (Heirloom Locket) made it Innate for the run.
#[derive(Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct CardRef {
    pub id: CardId,
    pub upgraded: bool,
    /// Always in the opening hand, whatever the card says. Saves from before it existed
    /// have none.
    #[serde(default)]
    pub innate: bool,
}

impl std::fmt::Debug for CardRef {
    /// Without `innate` unless it is set, so a plain card prints as it always did.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut s = f.debug_struct("CardRef");
        s.field("id", &self.id).field("upgraded", &self.upgraded);
        if self.innate {
            s.field("innate", &self.innate);
        }
        s.finish()
    }
}

impl CardRef {
    pub fn new(id: CardId) -> CardRef {
        CardRef {
            id,
            upgraded: false,
            innate: false,
        }
    }

    pub fn upgraded(id: CardId) -> CardRef {
        CardRef {
            id,
            upgraded: true,
            innate: false,
        }
    }

    /// The card as it plays: Innate if it is by nature or by a relic.
    pub fn def(self) -> CardDef {
        let mut def = self.id.def_for(self.upgraded);
        def.innate |= self.innate;
        def
    }

    /// Whether an upgrade would improve it: not if it already is, and never
    /// junk.
    pub fn upgradable(self) -> bool {
        !self.upgraded && !matches!(self.def().kind, CardKind::StatusCard | CardKind::Curse)
    }

    /// Whether the Heirloom Locket can make it Innate: not if it is already (by the card
    /// or by the flag), and never junk.
    pub fn can_be_made_innate(self) -> bool {
        let def = self.def();
        !def.innate && !matches!(def.kind, CardKind::StatusCard | CardKind::Curse)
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
            innate: false,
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
mod tests;
