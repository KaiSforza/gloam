//! Event rooms: the "?" nodes on the map. A short story with two or three
//! choices, each with a visible price and a visible prize: a gamble, a
//! shrine, a curse taken for a reward, an ambush.
//!
//! An [`EventOption`] is data: an optional [`Cost`], an optional chance, and a
//! list of [`Gain`]s. Its text is generated from that data, like a card's, so
//! what the button says is what happens. Choosing is [`Run::event_choose`]
//! (or [`Run::event_pick`] when the prize is a card from your deck).

use crate::ancient::{Cost, percent_of};
use crate::card::{CardId, CardRarity, CardRef};
use crate::history::{HistoryEntry, HistoryKind};
use crate::relic::{RelicId, roll_elite_relic};
use crate::rewards::RoomKind;
use crate::run::{Room, Run, RunError};
use crate::seed::{Rng, Stream, keys};

mod auction;
mod faceless_smith;
mod fog_peddler;
mod hungry_reeds;
mod knucklebone_hag;
mod lamp_in_the_reeds;
mod lost_and_found;
mod mirror_pool;
mod pale_tithe;
mod sleepers_bed;
mod strangers_ledger;
mod tinkers_cart;
mod wick_shrine;

/// Everything an event is: a short story with two or three choices. Each event is a unit
/// struct in its own file under `event_room/`; [`EventId::spec`] finds it.
///
/// To add one: write its file, add an [`EventId`] variant, and list it in
/// [`EventId::ALL`] and [`EventId::spec`].
pub trait EventSpec: Send + Sync {
    fn id(&self) -> EventId;
    fn name(&self) -> &'static str;
    /// The scene, before a choice is made.
    fn story(&self) -> &'static str;
    fn options(&self) -> Vec<EventOption>;
    /// How often it comes up, against the others.
    fn weight(&self) -> u32 {
        10
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum EventId {
    /// A gambler in the reeds: gold or blood on the throw of some bones.
    KnuckleboneHag,
    /// Drowned candles: improve or thin the deck, for a price.
    WickShrine,
    /// Still water: transform a card, or drink and heal.
    MirrorPool,
    /// A collector who pays well and leaves a curse in the deck.
    PaleTithe,
    /// A light in the reeds, and something holding it: an elite fight.
    LampInTheReeds,
    /// A peddler of grey vapor: Haze in the deck, for gold or an upgrade.
    FogPeddler,
    /// Something small and hungry: Gnaw in the deck, for gold or an upgrade.
    HungryReeds,
    /// A warm bed: a big heal, and Torpor in the deck.
    SleepersBed,
    /// A smith with no face: two relics and a Brand that never leaves. Very rare.
    FacelessSmith,
    /// A tinker with gray cards: buy a choice, or swap a card of yours.
    TinkersCart,
    /// A heap of what the water gave back: rummage for luck, or dig deep for a choice.
    LostAndFound,
    /// A ledger of debts: gray cards, and a curse in the margin.
    StrangersLedger,
    /// A bone gavel and a crate of unclaimed cards. Very rare.
    Auction,
}

/// A card from your deck an option works on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum PickKind {
    Upgrade,
    Remove,
    /// Replaced by a random card (never the same one).
    Transform,
}

/// What an option gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gain {
    Gold(i32),
    /// A random relic, as an elite would drop.
    Relic,
    Card(CardId),
    /// Heal this percentage of max HP.
    Heal(i32),
    /// Choose a card in your deck to work on.
    Pick(PickKind),
    /// The room becomes a fight, with that fight's rewards.
    Fight(RoomKind),
    /// Choose 1 of 3 gray cards, on the usual card reward screen.
    GrayChoice,
    /// This many distinct random gray cards go straight into the deck (only Rare ones if
    /// `rare_only`). Fewer if fewer exist.
    GrayRandom {
        count: u8,
        rare_only: bool,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EventOption {
    pub label: &'static str,
    pub cost: Option<Cost>,
    /// The gains only happen with this chance (in percent); the cost is paid
    /// either way.
    pub chance: Option<u32>,
    pub gains: Vec<Gain>,
}

/// The event room the player is standing in.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct EventRoom {
    pub id: EventId,
    /// What happened, once a choice is made. Then only leaving is left.
    pub result: Option<Vec<String>>,
}

fn opt(
    label: &'static str,
    cost: Option<Cost>,
    chance: Option<u32>,
    gains: Vec<Gain>,
) -> EventOption {
    EventOption {
        label,
        cost,
        chance,
        gains,
    }
}

/// The way out of an event: nothing happens.
fn walk_on() -> EventOption {
    opt("Walk on", None, None, Vec::new())
}

impl EventId {
    pub const ALL: [EventId; 13] = [
        EventId::KnuckleboneHag,
        EventId::WickShrine,
        EventId::MirrorPool,
        EventId::PaleTithe,
        EventId::LampInTheReeds,
        EventId::FogPeddler,
        EventId::HungryReeds,
        EventId::SleepersBed,
        EventId::FacelessSmith,
        EventId::TinkersCart,
        EventId::LostAndFound,
        EventId::StrangersLedger,
        EventId::Auction,
    ];

    /// The event itself.
    pub fn spec(self) -> &'static dyn EventSpec {
        match self {
            EventId::KnuckleboneHag => &knucklebone_hag::KnuckleboneHag,
            EventId::WickShrine => &wick_shrine::WickShrine,
            EventId::MirrorPool => &mirror_pool::MirrorPool,
            EventId::PaleTithe => &pale_tithe::PaleTithe,
            EventId::LampInTheReeds => &lamp_in_the_reeds::LampInTheReeds,
            EventId::FogPeddler => &fog_peddler::FogPeddler,
            EventId::HungryReeds => &hungry_reeds::HungryReeds,
            EventId::SleepersBed => &sleepers_bed::SleepersBed,
            EventId::FacelessSmith => &faceless_smith::FacelessSmith,
            EventId::TinkersCart => &tinkers_cart::TinkersCart,
            EventId::LostAndFound => &lost_and_found::LostAndFound,
            EventId::StrangersLedger => &strangers_ledger::StrangersLedger,
            EventId::Auction => &auction::Auction,
        }
    }

    pub fn name(self) -> &'static str {
        self.spec().name()
    }

    pub fn story(self) -> &'static str {
        self.spec().story()
    }

    pub fn options(self) -> Vec<EventOption> {
        self.spec().options()
    }

    /// How often it comes up, against the others. The Smith is very rare.
    pub fn weight(self) -> u32 {
        self.spec().weight()
    }

    /// An event the run hasn't met yet, or any of them once it has met all.
    pub fn roll(seen: &[EventId], rng: &mut Rng) -> EventId {
        let fresh: Vec<EventId> = EventId::ALL
            .into_iter()
            .filter(|e| !seen.contains(e))
            .collect();
        let pool = if fresh.is_empty() {
            EventId::ALL.to_vec()
        } else {
            fresh
        };
        let total: u32 = pool.iter().map(|e| e.weight()).sum();
        let mut at = rng.below(total);
        for e in &pool {
            if at < e.weight() {
                return *e;
            }
            at -= e.weight();
        }
        unreachable!("the roll is below the total")
    }
}

impl EventOption {
    /// Choosing it does nothing but move on.
    pub fn is_leaving(&self) -> bool {
        self.cost.is_none() && self.chance.is_none() && self.gains.is_empty()
    }

    /// Which kind of card from the deck it needs, if any.
    pub fn pick(&self) -> Option<PickKind> {
        self.gains.iter().find_map(|g| match g {
            Gain::Pick(k) => Some(*k),
            _ => None,
        })
    }

    /// What it costs and gives, with percentages worked out for `run`.
    pub fn description(&self, run: &Run) -> String {
        if self.is_leaving() {
            return "Nothing happens. Move on.".to_string();
        }
        let mut parts: Vec<String> = Vec::new();
        if let Some(cost) = self.cost {
            parts.push(cost.description(run));
        }
        let gains: Vec<String> = self.gains.iter().map(|g| g.description(run)).collect();
        let gains = gains.join(" ");
        parts.push(match self.chance {
            Some(p) => format!("{p}% chance: {gains}"),
            None => gains,
        });
        parts.join(" ")
    }

    /// Whether the run can take it now.
    pub fn available(&self, run: &Run) -> bool {
        self.cost.is_none_or(|c| c.affordable(run)) && self.gains.iter().all(|g| g.available(run))
    }
}

impl Gain {
    fn description(self, run: &Run) -> String {
        match self {
            Gain::Gold(n) => format!("Gain {n} gold."),
            Gain::Relic => "Gain a random relic.".to_string(),
            Gain::Card(c) => format!("Add {} to your deck.", c.def().name),
            Gain::Heal(p) => format!("Heal for {}.", percent_of(run.max_hp, p)),
            Gain::Pick(PickKind::Upgrade) => "Upgrade a card.".to_string(),
            Gain::Pick(PickKind::Remove) => "Remove a card from your deck.".to_string(),
            Gain::Pick(PickKind::Transform) => "Transform a card into a random one.".to_string(),
            Gain::Fight(RoomKind::Elite) => "Fight an elite, with an elite's rewards.".to_string(),
            Gain::Fight(_) => "Fight, with the usual rewards.".to_string(),
            Gain::GrayChoice => "Choose 1 of 3 gray cards.".to_string(),
            Gain::GrayRandom { count, rare_only } => {
                let kind = if rare_only { "rare gray" } else { "gray" };
                match count {
                    1 => format!("Gain 1 random {kind} card."),
                    n => format!("Gain {n} random {kind} cards."),
                }
            }
        }
    }

    fn available(self, run: &Run) -> bool {
        match self {
            Gain::Relic => RelicId::offerable_for(run.character)
                .iter()
                .any(|r| !run.relics.contains(r)),
            Gain::Heal(_) => run.hp < run.max_hp,
            Gain::Pick(PickKind::Upgrade) => run.has_upgradable_card(),
            Gain::Pick(PickKind::Remove | PickKind::Transform) => {
                run.deck.iter().any(|c| c.removable())
            }
            Gain::GrayChoice => run.rewards.is_none() && !CardId::GRAY.is_empty(),
            Gain::GrayRandom { rare_only, .. } => CardId::GRAY
                .iter()
                .any(|c| !rare_only || c.rarity() == CardRarity::Rare),
            Gain::Gold(_) | Gain::Card(_) | Gain::Fight(_) => true,
        }
    }
}

/// `count` distinct random gray cards (only Rare ones if `rare_only`); fewer if fewer exist.
fn gray_random(rng: &mut Rng, count: u8, rare_only: bool) -> Vec<CardId> {
    let mut pool: Vec<CardId> = CardId::GRAY
        .into_iter()
        .filter(|c| !rare_only || c.rarity() == CardRarity::Rare)
        .collect();
    rng.shuffle(&mut pool);
    pool.truncate(count as usize);
    pool
}

impl Run {
    /// The event room the player is in.
    pub fn event(&self) -> Option<&EventRoom> {
        match &self.room {
            Some(Room::Event(e)) => Some(e),
            _ => None,
        }
    }

    /// The options of the event here, with whether each can be taken.
    pub fn event_options(&self) -> Vec<(EventOption, bool)> {
        let Some(e) = self.event() else {
            return Vec::new();
        };
        e.id.options()
            .into_iter()
            .map(|o| {
                let ok = o.available(self);
                (o, ok)
            })
            .collect()
    }

    /// Choose an option that needs nothing from the deck.
    pub(crate) fn event_choose_raw(&mut self, option: usize) -> Result<(), RunError> {
        self.resolve_event(option, None)
    }

    /// Choose an option that works on the card at `deck_index`.
    pub(crate) fn event_pick_raw(
        &mut self,
        option: usize,
        deck_index: usize,
    ) -> Result<(), RunError> {
        self.resolve_event(option, Some(deck_index))
    }

    /// Walk out of an event once it has played out.
    pub(crate) fn leave_event_raw(&mut self) -> Result<(), RunError> {
        match &self.room {
            Some(Room::Event(e)) if e.result.is_some() => {
                self.room = None;
                Ok(())
            }
            _ => Err(RunError::WrongRoom),
        }
    }

    fn resolve_event(&mut self, index: usize, pick: Option<usize>) -> Result<(), RunError> {
        let id = match self.event() {
            Some(e) if e.result.is_none() => e.id,
            _ => return Err(RunError::WrongRoom),
        };
        let option = id
            .options()
            .into_iter()
            .nth(index)
            .ok_or(RunError::BadChoice)?;
        if !option.available(self) {
            return Err(RunError::Unavailable);
        }
        let kind = option.pick();
        let deck_index = match (kind, pick) {
            (Some(_), None) => return Err(RunError::NeedsCard),
            (Some(PickKind::Upgrade), Some(i)) => {
                let card = self.deck.get(i).ok_or(RunError::BadChoice)?;
                if !card.upgradable() {
                    return Err(RunError::AlreadyUpgraded);
                }
                Some(i)
            }
            (Some(PickKind::Transform | PickKind::Remove), Some(i)) => {
                let card = self.deck.get(i).ok_or(RunError::BadChoice)?;
                if !card.removable() {
                    return Err(RunError::Eternal);
                }
                Some(i)
            }
            (None, _) => None,
        };

        if option.is_leaving() {
            self.log(HistoryEntry::new(HistoryKind::Event, id.name()).note(option.label));
            self.room = None;
            return Ok(());
        }

        // Pay first; the price is due whether or not the bones fall your way.
        let mut lines: Vec<String> = Vec::new();
        if let Some(cost) = option.cost {
            let n = cost.amount(self);
            match cost {
                Cost::Gold(_) => self.gold = (self.gold - n).max(0),
                Cost::HpPercent(_) => self.hp = (self.hp - n).max(1),
                Cost::MaxHpPercent(_) => self.lose_max_hp(n),
            }
            lines.push(cost.description(self).replace("Lose", "You lose"));
        }

        let mut rng = self.seed.stream_n(
            Stream::Events,
            keys::EVENT_OPTION + self.act * keys::EVENT_ACT_STRIDE + self.stats.rooms,
        );
        let mut note = option.label.to_string();
        if option.chance.is_some_and(|p| !rng.chance(p)) {
            lines.push("Fortune turns its back. Nothing comes of it.".to_string());
            note.push_str(" (lost)");
        } else {
            for gain in &option.gains {
                match *gain {
                    Gain::Gold(n) => {
                        self.gold += n;
                        lines.push(format!("You gain {n} gold."));
                    }
                    Gain::Relic => match roll_elite_relic(self.character, &self.relics, &mut rng) {
                        Some(r) => {
                            self.gain_relic(r);
                            lines.push(format!("You gain {}.", r.name()));
                        }
                        None => lines.push("There is nothing left to give you.".to_string()),
                    },
                    Gain::Card(c) => {
                        self.deck.push(CardRef::new(c));
                        lines.push(format!("{} joins your deck.", c.def().display_name()));
                    }
                    Gain::Heal(p) => {
                        let before = self.hp;
                        self.hp = (self.hp + percent_of(self.max_hp, p)).min(self.max_hp);
                        lines.push(format!("You heal {} HP.", self.hp - before));
                    }
                    Gain::Pick(kind) => {
                        let i = deck_index.expect("checked above");
                        let old = self.deck[i];
                        let name = old.def().display_name();
                        match kind {
                            PickKind::Upgrade => {
                                self.upgrade_card(i, None);
                                lines.push(format!("{name} is upgraded."));
                            }
                            PickKind::Remove => {
                                self.deck.remove(i);
                                self.stats.pruned += 1;
                                lines.push(format!("{name} is gone from your deck."));
                            }
                            PickKind::Transform => {
                                let pool: Vec<CardId> = CardId::reward_pool_for(self.character)
                                    .into_iter()
                                    .filter(|c| *c != old.id)
                                    .collect();
                                let new = *rng.pick(&pool).expect("a reward pool");
                                self.deck[i] = CardRef::new(new);
                                lines.push(format!("{name} becomes {}.", new.def().display_name()));
                            }
                        }
                    }
                    Gain::GrayChoice => {
                        if self.offer_gray_choice() {
                            lines.push("Choose 1 of 3 gray cards.".to_string());
                        } else {
                            lines.push("There is nothing left to give you.".to_string());
                        }
                    }
                    Gain::GrayRandom { count, rare_only } => {
                        for c in gray_random(&mut rng, count, rare_only) {
                            self.deck.push(CardRef::new(c));
                            lines.push(format!("{} joins your deck.", c.def().display_name()));
                        }
                    }
                    Gain::Fight(kind) => {
                        self.log(
                            HistoryEntry::new(HistoryKind::Event, id.name()).note(option.label),
                        );
                        self.room = Some(match kind {
                            RoomKind::Normal => Room::Fight,
                            RoomKind::Elite => Room::Elite,
                            RoomKind::Boss => Room::Boss,
                        });
                        return Ok(());
                    }
                }
            }
        }
        self.log(HistoryEntry::new(HistoryKind::Event, id.name()).note(note));
        self.room = Some(Room::Event(EventRoom {
            id,
            result: Some(lines),
        }));
        Ok(())
    }
}

#[cfg(test)]
mod tests;
