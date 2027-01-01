//! The words a player reads: error messages, the combat log, enemy names, intent
//! sentences and the content of the hover popups. Plain strings, or [`Line`]s of
//! [`Tone`]d spans for a screen to color and wrap.

pub mod screens;
mod tooltip;

use crate::tone::Tone;
pub use tooltip::{
    card_tooltip, end_turn_tooltip, enemy_tooltip, energy_tooltip, incense_tooltip, keyworded,
    mush_tooltip, pile_tooltip, player_tooltip, relic_text, relic_tooltip,
};

use gloam_core::card::CardDef;
use gloam_core::combat::{ActionError, Combat};
use gloam_core::effect::{CustomIntent, Effect};
use gloam_core::enemy::{EnemyKind, EnemyMove};
use gloam_core::event::{Combatant, Event};
use gloam_core::run::{DebtPaid, RunError};
use gloam_core::status::Status;

/// A run of text in one tone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span {
    pub text: String,
    pub tone: Tone,
    pub bold: bool,
}

impl Span {
    pub fn new(text: impl Into<String>, tone: Tone) -> Span {
        Span {
            text: text.into(),
            tone,
            bold: false,
        }
    }

    pub fn bold(text: impl Into<String>, tone: Tone) -> Span {
        Span {
            text: text.into(),
            tone,
            bold: true,
        }
    }
}

/// A line of a popup. A line that is `wrap` is a paragraph: a screen breaks it into as many
/// rows as its width needs, at spaces. The others are kept as they are.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Line {
    pub spans: Vec<Span>,
    pub wrap: bool,
}

impl Line {
    /// An empty row.
    pub fn blank() -> Line {
        Line::default()
    }

    /// One row of `spans`, never broken.
    pub fn of(spans: Vec<Span>) -> Line {
        Line { spans, wrap: false }
    }

    /// One row of one span, never broken.
    pub fn one(text: impl Into<String>, tone: Tone, bold: bool) -> Line {
        Line::of(vec![Span {
            text: text.into(),
            tone,
            bold,
        }])
    }

    /// A paragraph of `spans`.
    pub fn paragraph(spans: Vec<Span>) -> Line {
        Line { spans, wrap: true }
    }

    /// The text of the line, without tones.
    pub fn text(&self) -> String {
        self.spans.iter().map(|s| s.text.as_str()).collect()
    }
}

/// The three piles of cards in a fight.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PileKind {
    Draw,
    Discard,
    Exhaust,
}

/// What the page says when the game panics, given the panic's own description.
pub fn panic_text(info: &str) -> String {
    format!("Gloam stopped: {info}")
}

/// The notice shown when saves cannot be opened at all: nothing will be kept.
pub fn unsaved_notice() -> &'static str {
    "Saves unavailable: this run will not be saved."
}

/// A floor of the map as the screens count it: from 1.
pub fn shown_floor(floor: usize) -> usize {
    floor + 1
}

/// What floats up from a claimed reward: the gold, the relic, the incense. A card flies to
/// the deck instead, and says nothing.
pub fn claim_float(kind: crate::event::ClaimKind) -> Option<String> {
    use crate::event::ClaimKind;
    match kind {
        ClaimKind::Gold(g) => Some(format!("+{g} gold")),
        ClaimKind::Relic => Some("New relic".to_string()),
        ClaimKind::Incense => Some("New incense".to_string()),
        ClaimKind::Card(_) => None,
    }
}

impl PileKind {
    /// What the pile is called over its tooltip.
    pub fn title(self) -> &'static str {
        match self {
            PileKind::Draw => "Draw pile",
            PileKind::Discard => "Discard pile",
            PileKind::Exhaust => "Exhaust pile",
        }
    }
}

/// The banner over a finished fight: its title, and a line under it.
pub fn fight_banner(
    won: bool,
    kind: gloam_core::rewards::RoomKind,
) -> (&'static str, &'static str) {
    use gloam_core::rewards::RoomKind;
    if !won {
        return ("DEFEATED", "The Mire claims another.");
    }
    (
        "VICTORY",
        match kind {
            RoomKind::Normal => "The way is clear.",
            RoomKind::Elite => "A great foe falls.",
            RoomKind::Boss => "The Mire loosens its grip.",
        },
    )
}

/// What a kind of room is, for the map's side panel. In Quick Play there is no gold, and the
/// shop is free.
pub fn room_blurb(kind: gloam_core::map::NodeKind, quick: bool) -> &'static str {
    use gloam_core::map::NodeKind;
    match kind {
        NodeKind::Fight if quick => "A fight against a group of enemies. Reward: a card.",
        NodeKind::Elite if quick => "A dangerous fight. Rewards: a card and a relic.",
        NodeKind::Shop if quick => "A free shop: take 3 offers, nothing costs anything.",
        NodeKind::Fight => "A fight against a group of enemies. Rewards: gold and a card.",
        NodeKind::Elite => "A dangerous fight. Rewards: gold, a card and a relic.",
        NodeKind::Rest => "A quiet place. Heal, or upgrade a card.",
        NodeKind::Shop => "Spend gold on cards, relics and card removal.",
        NodeKind::Event => {
            "Something unknown: a story with choices. A gamble, a bargain or a trap."
        }
        NodeKind::Treasure => "A chest. Inside is a common or uncommon relic.",
        NodeKind::Boss => "The guardian of this act.",
    }
}

pub fn run_error_text(e: RunError) -> &'static str {
    match e {
        RunError::BoonPending => "Choose a boon first.",
        RunError::InnatePending => "Choose a card for the Heirloom Locket first.",
        RunError::NoBoonPending => "There is nothing to choose.",
        RunError::RewardsPending => "Claim or leave your rewards first.",
        RunError::NothingToClaim => "That is already taken.",
        RunError::BadChoice => "No such choice.",
        RunError::RunOver => "The run is over.",
        RunError::ActNotComplete => "The boss still lives.",
        RunError::NotAvailable => "You can't reach that yet.",
        RunError::RoomPending => "Finish this room first.",
        RunError::WrongRoom => "Not here.",
        RunError::NotEnoughGold => "Not enough gold.",
        RunError::AlreadySold => "Already sold.",
        RunError::AlreadyUpgraded => "That card is already upgraded.",
        RunError::CannotHeal => "The Chalice of Rot forbids healing.",
        RunError::Eternal => "An Eternal card can't leave your deck.",
        RunError::Unavailable => "You can't do that right now.",
        RunError::NeedsCard => "Choose a card first.",
        RunError::IncenseFull => "Your incense is full: discard one first.",
        RunError::NoIncense => "There is no incense there.",
        RunError::AtFullHp => "You are at full HP: keep it for later.",
        RunError::PoolPending => "Choose your cards from the pool first.",
        RunError::NoPoolPending => "There is no card pool to pick from.",
        RunError::TooManyPicks => "You may take at most 3 cards.",
        RunError::NoQuickShop => "There is no shop here.",
        RunError::OfferTaken => "That offer is already taken.",
        RunError::ShopFull => "You have taken all three offers.",
    }
}

pub fn action_error_text(e: ActionError) -> &'static str {
    match e {
        ActionError::WrongPhase => "You can't do that right now.",
        ActionError::BadHandIndex => "No such card.",
        ActionError::NotEnoughEnergy => "Not enough energy.",
        ActionError::NeedsTarget => "Choose a target.",
        ActionError::BadTarget => "That target is gone.",
        ActionError::Unplayable => "That card can't be played.",
        ActionError::NoIncense => "There is no incense there.",
        ActionError::NoMush => "Mush has to be out for that.",
        ActionError::KeepFull => "Pin keeps no more cards than that: unmark one first.",
    }
}

/// The line over a card that a relic upgraded: "Smith's Anvil upgrades".
pub fn upgrade_credit(relic: gloam_core::relic::RelicId) -> String {
    format!("{} upgrades", relic.name())
}

/// "Mire Leech", or "Mire Leech B" when several of a kind are present.
pub fn enemy_label(combat: &Combat, index: usize) -> String {
    let kinds: Vec<EnemyKind> = combat.enemies.iter().map(|e| e.kind).collect();
    label_in(&kinds, index)
}

/// [`enemy_label`] for slots as they were at some moment: the kind in each.
pub fn label_in(kinds: &[EnemyKind], index: usize) -> String {
    let kind = kinds[index];
    let same: Vec<usize> = kinds
        .iter()
        .enumerate()
        .filter(|(_, k)| **k == kind)
        .map(|(i, _)| i)
        .collect();
    if same.len() > 1 {
        let n = same.iter().position(|&i| i == index).unwrap_or(0);
        format!("{} {}", kind.name(), (b'A' + n as u8) as char)
    } else {
        kind.name().to_string()
    }
}

fn who(kinds: &[EnemyKind], c: Combatant) -> String {
    match c {
        Combatant::Player => "You".to_string(),
        Combatant::Enemy(i) => label_in(kinds, i),
    }
}

/// One line of log text for an event, or `None` if it isn't worth showing.
pub fn describe(kinds: &[EnemyKind], event: &Event) -> Option<String> {
    Some(match event {
        Event::TurnStarted { turn } => format!("-- Turn {turn} --"),
        Event::Shuffled => "The discard pile is shuffled into your draw pile.".to_string(),
        Event::CardPlayed { card, .. } => format!("You play {}.", card.def().display_name()),
        Event::CardDiscarded { card } => format!("You discard {}.", card.def().display_name()),
        Event::CardExhausted { card } => format!("{} is exhausted.", card.def().display_name()),
        Event::CardKept { card } => format!("You keep {}.", card.def().display_name()),
        Event::Damage {
            target,
            blocked,
            hp_loss,
            ..
        } => {
            let name = who(kinds, *target);
            let verb = if *target == Combatant::Player {
                "take"
            } else {
                "takes"
            };
            let name = if *target == Combatant::Player {
                "You".to_string()
            } else {
                name
            };
            if *blocked > 0 {
                format!("{name} {verb} {hp_loss} damage ({blocked} blocked).")
            } else {
                format!("{name} {verb} {hp_loss} damage.")
            }
        }
        Event::BlockGained { who: w, amount } => {
            let verb = if *w == Combatant::Player {
                "gain"
            } else {
                "gains"
            };
            format!("{} {verb} {amount} Block.", who(kinds, *w))
        }
        Event::StatusChanged {
            who: w,
            status,
            delta,
            total,
        } => {
            // Spore only goes down when an attack spends half of it.
            if *status == Status::Spore && *delta < 0 {
                return Some(format!(
                    "{}: {delta} Spore (the attack spent half of {}).",
                    who(kinds, *w),
                    total - delta
                ));
            }
            let sign = if *delta >= 0 { "+" } else { "" };
            format!("{}: {sign}{delta} {}.", who(kinds, *w), status.name())
        }
        Event::EnemyActed { enemy, mv } => {
            format!("{} uses {}.", label_in(kinds, *enemy), mv.name())
        }
        Event::EnemyDied { enemy } => format!("{} dies.", label_in(kinds, *enemy)),
        Event::EnemyFled { enemy } => format!("{} runs away.", label_in(kinds, *enemy)),
        Event::RelicTriggered { relic } => format!("{} glows.", relic.name()),
        Event::CardAdded { card, .. } => format!("{} is created.", card.def().display_name()),
        Event::PowerTriggered { status } => format!("{} stirs.", status.name()),
        Event::MushChanged { before, after } => match (before, after) {
            (None, Some(mush)) => format!("Mush sprouts at {}/{} HP.", mush.hp, mush.max_hp),
            (Some(_), None) => "Mush is gone.".into(),
            (Some(before), Some(after)) if after.max_hp > before.max_hp => {
                format!("Mush grows to {}/{} HP.", after.hp, after.max_hp)
            }
            (Some(before), Some(after)) if after.hp < before.hp => format!(
                "Mush takes {} damage ({}/{} HP left).",
                before.hp - after.hp,
                after.hp,
                after.max_hp
            ),
            (Some(before), Some(after)) if after.hp != before.hp => format!(
                "Mush heals {} ({}/{} HP).",
                after.hp - before.hp,
                after.hp,
                after.max_hp
            ),
            _ => return None,
        },
        Event::MushAttacked { enemy } => format!("Mush strikes {}.", label_in(kinds, *enemy)),
        Event::CardStolen { enemy, card } => format!(
            "{} steals {} from your draw pile.",
            label_in(kinds, *enemy),
            card.def().display_name()
        ),
        Event::CardReturned { card } => {
            format!(
                "{} is returned to your discard pile.",
                card.def().display_name()
            )
        }
        Event::EnemySpawned { kind, .. } => format!("A {} appears.", kind.name()),
        Event::PhaseChanged { enemy, phase } => {
            format!("{} enters phase {phase}!", label_in(kinds, *enemy))
        }
        Event::Enraged { enemy } => format!("{} flies into a rage!", label_in(kinds, *enemy)),
        Event::HandFull => format!(
            "Your hand is full ({} cards)...",
            gloam_core::combat::MAX_HAND
        ),
        Event::IncenseUsed { id, target, .. } => match target {
            Some(enemy) => format!("You throw {} at {}.", id.name(), label_in(kinds, *enemy)),
            None if id.reach().is_thrown() => format!("You throw {}.", id.name()),
            None => format!("You burn {}.", id.name()),
        },
        Event::IncenseDiscarded { id, .. } => format!("You discard {}.", id.name()),
        Event::Healed { amount } => format!("You heal {amount} HP."),
        Event::Misfire { what } => format!("Something misfires: {what}."),
        Event::Victory => "Victory!".to_string(),
        Event::Defeat => "You are defeated.".to_string(),
        Event::CardDrawn { .. } | Event::EnergyChanged { .. } | Event::EnemyIntent { .. } => {
            return None;
        }
    })
}

/// Amount at which a buff or debuff counts as strong.
const STRONG: i32 = 3;

pub fn strength_word(amount: i32) -> &'static str {
    if amount >= STRONG { "strong" } else { "weak" }
}

/// "Intends to deal 8 damage 2 times and apply a weak debuff." Damage is
/// already adjusted for the statuses in play.
pub fn intent_sentence(c: &Combat, i: usize, mv: EnemyMove) -> String {
    let mut parts: Vec<String> = Vec::new();
    for effect in mv.effects() {
        let part = match effect {
            Effect::Damage { .. } => match c.intent_shown(i, mv).attack {
                Some((d, 1)) => format!("deal {d} damage"),
                Some((d, n)) => format!("deal {d} damage {n} times"),
                None => continue,
            },
            Effect::Block(_) => "gain block".to_string(),
            Effect::Apply { amount, .. } => {
                format!("apply a {} debuff", strength_word(amount))
            }
            Effect::ApplySelf { amount, .. } => {
                format!("gain a {} buff", strength_word(amount))
            }
            Effect::ApplyAllies { amount, .. } => {
                format!("give its allies a {} buff", strength_word(amount))
            }
            Effect::AddToDiscard { .. } => "add junk cards to your deck".to_string(),
            Effect::Custom(custom, _) => match custom.intent {
                CustomIntent::Steal => "steal a card".to_string(),
                CustomIntent::Summon => "summon an ally".to_string(),
                CustomIntent::Nothing => continue,
            },
            _ => continue,
        };
        parts.push(part);
    }
    match parts.len() {
        0 => "Intends to do nothing.".to_string(),
        1 => format!("Intends to {}.", parts[0]),
        n => format!(
            "Intends to {} and {}.",
            parts[..n - 1].join(", "),
            parts[n - 1]
        ),
    }
}

/// What a status does at `n` stacks.
pub fn status_text(status: Status, n: i32) -> String {
    status.describe(n)
}

/// The combat log line when a fight is won with a Debt of `owed` gold.
pub fn debt_due_line(owed: i32) -> String {
    format!("The debt of {owed} gold comes due.")
}

/// What a won fight's Debt cost, for the spoils screen: where the gold came from, and
/// what was forgiven.
pub fn debt_paid_line(paid: &DebtPaid) -> String {
    let mut parts = Vec::new();
    if paid.from_reward > 0 {
        parts.push(format!("{} from the spoils", paid.from_reward));
    }
    if paid.from_purse > 0 {
        parts.push(format!("{} from your purse", paid.from_purse));
    }
    let mut line = format!("Debt paid: {}.", parts.join(", "));
    if parts.is_empty() {
        line = "Debt paid: nothing to take.".to_string();
    }
    if paid.forgiven > 0 {
        line.push_str(&format!(" {} forgiven.", paid.forgiven));
    }
    line
}

/// What the cost badge says: the label for an X or unplayable card, else the cost now.
pub fn badge_text(def: &CardDef, cost_now: Option<i32>) -> String {
    if def.unplayable || def.x_cost {
        def.cost_label()
    } else {
        cost_now.unwrap_or(def.cost).to_string()
    }
}

#[cfg(test)]
mod tests;
