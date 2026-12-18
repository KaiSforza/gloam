//! Event rooms: the "?" nodes on the map. A short story with two or three
//! choices, each with a visible price and a visible prize: a gamble, a
//! shrine, a curse taken for a reward, an ambush.
//!
//! An [`EventOption`] is data: an optional [`Cost`], an optional chance, and a
//! list of [`Gain`]s. Its text is generated from that data, like a card's, so
//! what the button says is what happens. Choosing is [`Run::event_choose`]
//! (or [`Run::event_pick`] when the prize is a card from your deck).

use crate::ancient::{Cost, percent_of};
use crate::card::{CardId, CardRef};
use crate::history::{HistoryEntry, HistoryKind};
use crate::relic::{RelicId, roll_elite_relic};
use crate::rewards::RoomKind;
use crate::run::{Room, Run, RunError};
use crate::seed::{Rng, Stream};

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

impl EventId {
    pub const ALL: [EventId; 9] = [
        EventId::KnuckleboneHag,
        EventId::WickShrine,
        EventId::MirrorPool,
        EventId::PaleTithe,
        EventId::LampInTheReeds,
        EventId::FogPeddler,
        EventId::HungryReeds,
        EventId::SleepersBed,
        EventId::FacelessSmith,
    ];

    pub fn name(self) -> &'static str {
        match self {
            EventId::KnuckleboneHag => "The Knucklebone Hag",
            EventId::WickShrine => "The Wick Shrine",
            EventId::MirrorPool => "The Mirror Pool",
            EventId::PaleTithe => "The Pale Tithe",
            EventId::LampInTheReeds => "A Lamp in the Reeds",
            EventId::FogPeddler => "The Fog Peddler",
            EventId::HungryReeds => "The Hungry Reeds",
            EventId::SleepersBed => "The Sleeper's Bed",
            EventId::FacelessSmith => "The Faceless Smith",
        }
    }

    pub fn story(self) -> &'static str {
        match self {
            EventId::KnuckleboneHag => {
                "A hunched woman sits on a stump in the reeds, rattling bones in a wooden \
                 bowl. \"One throw,\" she wheezes. \"Win, and the bog is generous. Lose, \
                 and it keeps what you put down.\""
            }
            EventId::WickShrine => {
                "A shrine of drowned candles, each wick a name. The wax is warm. It \
                 remembers every hand that has lit it, and asks something of the next."
            }
            EventId::MirrorPool => {
                "Still black water, and in it a version of you that never took the \
                 Mire's road. It does not look unhappy. It looks like it is waiting."
            }
            EventId::PaleTithe => {
                "A gaunt collector sits behind a table of small bones. \"The Mire gives,\" \
                 he says, not looking up. \"The Mire keeps a share. Pick which you carry.\""
            }
            EventId::LampInTheReeds => {
                "A lantern bobs above the black water, steady, patient. Whatever holds \
                 it up has not moved in a long time. It has noticed you."
            }
            EventId::FogPeddler => {
                "A stooped figure sells jars of grey vapor from a cart with no wheels. \
                 \"Breathe it in,\" he whispers, \"and the mind goes quiet. Only for a \
                 while.\""
            }
            EventId::HungryReeds => {
                "Pale reeds lean toward you without any wind. Something small and wet \
                 moves between the stalks. It is hungry, and it has picked you."
            }
            EventId::SleepersBed => {
                "A bed of dry moss in a hollow, warm and freshly made. The pillow still \
                 holds the shape of a head. Yours, perhaps. You are very tired."
            }
            EventId::FacelessSmith => {
                "A smith with a smooth, blank face works a forge that gives no heat. \
                 \"A mark is a thing you cannot put down,\" it says, in your own voice. \
                 \"I pay well for that.\""
            }
        }
    }

    pub fn options(self) -> Vec<EventOption> {
        use Gain as G;
        let walk_on = opt("Walk on", None, None, Vec::new());
        match self {
            EventId::KnuckleboneHag => vec![
                opt(
                    "Wager gold",
                    Some(Cost::Gold(40)),
                    Some(50),
                    vec![G::Gold(120)],
                ),
                opt(
                    "Wager blood",
                    Some(Cost::HpPercent(15)),
                    Some(40),
                    vec![G::Relic],
                ),
                walk_on,
            ],
            EventId::WickShrine => vec![
                opt(
                    "Light a wick",
                    Some(Cost::HpPercent(8)),
                    None,
                    vec![G::Pick(PickKind::Upgrade)],
                ),
                opt(
                    "Snuff a wick",
                    Some(Cost::Gold(50)),
                    None,
                    vec![G::Pick(PickKind::Remove)],
                ),
                walk_on,
            ],
            EventId::MirrorPool => vec![
                opt(
                    "Step through",
                    None,
                    None,
                    vec![G::Pick(PickKind::Transform)],
                ),
                opt("Drink", None, None, vec![G::Heal(25)]),
                walk_on,
            ],
            EventId::PaleTithe => vec![
                opt(
                    "Take the relic",
                    None,
                    None,
                    vec![G::Relic, G::Card(CardId::Doubt)],
                ),
                opt(
                    "Take the coin",
                    None,
                    None,
                    vec![G::Gold(150), G::Card(CardId::Ache)],
                ),
                walk_on,
            ],
            EventId::LampInTheReeds => vec![
                opt(
                    "Follow the light",
                    None,
                    None,
                    vec![G::Fight(RoomKind::Elite)],
                ),
                walk_on,
            ],
            EventId::FogPeddler => vec![
                opt(
                    "Carry his jars",
                    None,
                    None,
                    vec![G::Gold(100), G::Card(CardId::Haze), G::Card(CardId::Haze)],
                ),
                opt(
                    "Breathe a jar",
                    None,
                    None,
                    vec![G::Pick(PickKind::Upgrade), G::Card(CardId::Haze)],
                ),
                walk_on,
            ],
            EventId::HungryReeds => vec![
                opt(
                    "Let it taste you",
                    None,
                    None,
                    vec![G::Pick(PickKind::Upgrade), G::Card(CardId::Gnaw)],
                ),
                opt(
                    "Let it feed",
                    None,
                    None,
                    vec![G::Gold(200), G::Card(CardId::Gnaw)],
                ),
                walk_on,
            ],
            EventId::SleepersBed => vec![
                opt(
                    "Sleep deep",
                    None,
                    None,
                    vec![G::Heal(40), G::Card(CardId::Torpor)],
                ),
                opt("Close your eyes a moment", None, None, vec![G::Heal(15)]),
                walk_on,
            ],
            EventId::FacelessSmith => vec![
                opt(
                    "Take the brand",
                    None,
                    None,
                    vec![G::Relic, G::Relic, G::Card(CardId::Brand)],
                ),
                opt(
                    "Pay in blood instead",
                    Some(Cost::MaxHpPercent(10)),
                    None,
                    vec![G::Relic],
                ),
                walk_on,
            ],
        }
    }

    /// How often it comes up, against the others. The Smith is very rare.
    pub fn weight(self) -> u32 {
        match self {
            EventId::FacelessSmith => 2,
            _ => 10,
        }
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
            Gain::Heal(p) => format!("Heal {p}% of max HP ({}).", percent_of(run.max_hp, p)),
            Gain::Pick(PickKind::Upgrade) => "Upgrade a card.".to_string(),
            Gain::Pick(PickKind::Remove) => "Remove a card from your deck.".to_string(),
            Gain::Pick(PickKind::Transform) => "Transform a card into a random one.".to_string(),
            Gain::Fight(RoomKind::Elite) => "Fight an elite, with an elite's rewards.".to_string(),
            Gain::Fight(_) => "Fight, with the usual rewards.".to_string(),
        }
    }

    fn available(self, run: &Run) -> bool {
        match self {
            Gain::Relic => RelicId::OFFERABLE.iter().any(|r| !run.relics.contains(r)),
            Gain::Heal(_) => run.hp < run.max_hp,
            Gain::Pick(PickKind::Upgrade) => run.has_upgradable_card(),
            Gain::Pick(PickKind::Remove | PickKind::Transform) => {
                run.deck.iter().any(|c| c.removable())
            }
            Gain::Gold(_) | Gain::Card(_) | Gain::Fight(_) => true,
        }
    }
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
    pub fn event_choose(&mut self, option: usize) -> Result<(), RunError> {
        self.resolve_event(option, None)
    }

    /// Choose an option that works on the card at `deck_index`.
    pub fn event_pick(&mut self, option: usize, deck_index: usize) -> Result<(), RunError> {
        self.resolve_event(option, Some(deck_index))
    }

    /// Walk out of an event once it has played out.
    pub fn leave_event(&mut self) -> Result<(), RunError> {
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

        let mut rng = self
            .seed
            .stream_n(Stream::Events, 20_000 + self.act * 100 + self.stats.rooms);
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
                    Gain::Relic => match roll_elite_relic(&self.relics, &mut rng) {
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
                                self.deck[i].upgraded = true;
                                lines.push(format!("{name} is upgraded."));
                            }
                            PickKind::Remove => {
                                self.deck.remove(i);
                                lines.push(format!("{name} is gone from your deck."));
                            }
                            PickKind::Transform => {
                                let pool: Vec<CardId> = CardId::REWARD_POOL
                                    .into_iter()
                                    .filter(|c| *c != old.id)
                                    .collect();
                                let new = *rng.pick(&pool).expect("a reward pool");
                                self.deck[i] = CardRef::new(new);
                                lines.push(format!("{name} becomes {}.", new.def().display_name()));
                            }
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
mod tests {
    use super::*;
    use crate::map::NodeKind;

    /// A run standing in `id`'s room.
    fn at(id: EventId) -> Run {
        let mut r = Run::new("K7QM-X2PA".parse().unwrap());
        r.offers.clear();
        r.room = Some(Room::Event(EventRoom { id, result: None }));
        r
    }

    fn done(r: &Run) -> Vec<String> {
        r.event().and_then(|e| e.result.clone()).expect("a result")
    }

    #[test]
    fn every_event_has_a_way_out_and_text() {
        for id in EventId::ALL {
            assert!(!id.name().is_empty() && !id.story().is_empty());
            let options = id.options();
            assert!((2..=4).contains(&options.len()), "{id:?}");
            assert!(options.iter().any(|o| o.is_leaving()), "{id:?}");
            let r = at(id);
            for o in &options {
                assert!(!o.description(&r).is_empty(), "{id:?} {}", o.label);
            }
        }
    }

    #[test]
    fn rolling_avoids_events_already_seen() {
        let mut rng = crate::seed::Seed::from_bits(3).stream(Stream::Events);
        let seen: Vec<EventId> = EventId::ALL
            .into_iter()
            .filter(|e| *e != EventId::LampInTheReeds)
            .collect();
        for _ in 0..20 {
            assert_eq!(EventId::roll(&seen, &mut rng), EventId::LampInTheReeds);
        }
        // Having seen everything, any may come again.
        let _ = EventId::roll(&EventId::ALL, &mut rng);
    }

    #[test]
    fn leaving_ends_the_room_at_once() {
        let mut r = at(EventId::KnuckleboneHag);
        let walk = r
            .event_options()
            .iter()
            .position(|(o, _)| o.is_leaving())
            .unwrap();
        r.event_choose(walk).unwrap();
        assert!(r.room.is_none());
    }

    #[test]
    fn a_wager_costs_gold_and_either_pays_out_or_not() {
        let mut won = 0;
        for bits in 0..40 {
            let mut r = at(EventId::KnuckleboneHag);
            r.seed = crate::seed::Seed::from_bits(bits);
            r.gold = 100;
            r.event_choose(0).unwrap();
            let lines = done(&r);
            if r.gold == 100 - 40 + 120 {
                won += 1;
                assert!(lines.iter().any(|l| l.contains("120")), "{lines:?}");
            } else {
                assert_eq!(r.gold, 60, "the stake is lost");
            }
            // Only leaving is left.
            assert_eq!(r.event_choose(0), Err(RunError::WrongRoom));
            r.leave_event().unwrap();
            assert!(r.room.is_none());
        }
        assert!((8..=32).contains(&won), "about half win: {won}");
    }

    #[test]
    fn a_wager_you_cannot_afford_is_refused() {
        let mut r = at(EventId::KnuckleboneHag);
        r.gold = 39;
        assert!(!r.event_options()[0].1);
        assert_eq!(r.event_choose(0), Err(RunError::Unavailable));
        assert_eq!(r.gold, 39);
        assert!(r.event().unwrap().result.is_none(), "still choosing");
    }

    #[test]
    fn blood_is_paid_but_never_kills() {
        let mut r = at(EventId::KnuckleboneHag);
        r.hp = 70;
        r.event_choose(1).unwrap();
        assert_eq!(r.hp, 70 - 10, "15% of 70, rounded down");
        let mut r = at(EventId::KnuckleboneHag);
        r.hp = 10;
        assert!(!r.event_options()[1].1, "can't pay 10 HP at 10 HP");
    }

    #[test]
    fn the_shrine_upgrades_or_removes_a_chosen_card() {
        let mut r = at(EventId::WickShrine);
        assert_eq!(r.event_choose(0), Err(RunError::NeedsCard));
        assert_eq!(r.hp, 70, "nothing is paid until a card is chosen");
        r.event_pick(0, 0).unwrap();
        assert!(r.deck[0].upgraded);
        assert_eq!(r.hp, 70 - 5);
        assert!(done(&r).iter().any(|l| l.contains("upgraded")));

        let mut r = at(EventId::WickShrine);
        let before = r.deck.len();
        r.event_pick(1, 3).unwrap();
        assert_eq!((r.deck.len(), r.gold), (before - 1, 99 - 50));
    }

    #[test]
    fn an_upgraded_card_cannot_be_upgraded_again() {
        let mut r = at(EventId::WickShrine);
        r.deck[0].upgraded = true;
        assert_eq!(r.event_pick(0, 0), Err(RunError::AlreadyUpgraded));
        assert_eq!(r.hp, 70);
        assert_eq!(r.event_pick(0, 99), Err(RunError::BadChoice));
    }

    #[test]
    fn the_pool_transforms_a_card_into_a_different_one() {
        let mut r = at(EventId::MirrorPool);
        let old = r.deck[0].id;
        r.event_pick(0, 0).unwrap();
        let new = r.deck[0];
        assert_ne!(new.id, old);
        assert!(CardId::REWARD_POOL.contains(&new.id) && !new.upgraded);
        assert_eq!(r.deck.len(), 12);
    }

    #[test]
    fn drinking_heals_and_needs_something_to_heal() {
        let mut r = at(EventId::MirrorPool);
        assert!(!r.event_options()[1].1, "at full HP");
        r.hp = 20;
        r.event_choose(1).unwrap();
        assert_eq!(r.hp, 20 + 17, "25% of 70");
    }

    #[test]
    fn the_tithe_pays_and_leaves_a_curse() {
        let mut r = at(EventId::PaleTithe);
        r.event_choose(0).unwrap();
        assert_eq!(r.relics.len(), 2);
        assert_eq!(r.deck.last().unwrap().id, CardId::Doubt);

        let mut r = at(EventId::PaleTithe);
        r.event_choose(1).unwrap();
        assert_eq!(r.gold, 99 + 150);
        assert_eq!(r.deck.last().unwrap().id, CardId::Ache);
    }

    #[test]
    fn curses_cannot_be_upgraded_but_can_be_transformed_away() {
        let mut r = at(EventId::WickShrine);
        r.deck = vec![CardRef::new(CardId::Doubt)];
        assert!(!r.event_options()[0].1, "nothing to upgrade");
        let mut r = at(EventId::MirrorPool);
        r.deck = vec![CardRef::new(CardId::Ache)];
        r.event_pick(0, 0).unwrap();
        assert_ne!(r.deck[0].id, CardId::Ache);
    }

    #[test]
    fn the_new_events_pay_and_leave_their_curse() {
        let mut r = at(EventId::FogPeddler);
        r.event_choose(0).unwrap();
        assert_eq!(r.gold, 99 + 100);
        let hazes = r.deck.iter().filter(|c| c.id == CardId::Haze).count();
        assert_eq!(hazes, 2);

        let mut r = at(EventId::FogPeddler);
        r.event_pick(1, 0).unwrap();
        assert!(r.deck[0].upgraded);
        assert_eq!(r.deck.last().unwrap().id, CardId::Haze);

        let mut r = at(EventId::HungryReeds);
        r.event_choose(1).unwrap();
        assert_eq!(r.gold, 99 + 200);
        assert_eq!(r.deck.last().unwrap().id, CardId::Gnaw);

        let mut r = at(EventId::SleepersBed);
        r.hp = 20;
        r.event_choose(0).unwrap();
        assert_eq!(r.hp, 20 + 28, "40% of 70");
        assert_eq!(r.deck.last().unwrap().id, CardId::Torpor);
        let mut r = at(EventId::SleepersBed);
        r.hp = 20;
        r.event_choose(1).unwrap();
        assert_eq!(r.hp, 20 + 10);
        assert!(r.deck.iter().all(|c| c.id != CardId::Torpor));
    }

    #[test]
    fn the_smith_gives_two_relics_and_a_brand_that_never_leaves() {
        let mut r = at(EventId::FacelessSmith);
        r.event_choose(0).unwrap();
        assert_eq!(r.relics.len(), 3, "the starter and two more");
        assert_eq!(r.deck.last().unwrap().id, CardId::Brand);

        // Nothing can take it out: not a shrine, a pool, a rest site or a shop.
        r.deck = vec![CardRef::new(CardId::Brand), CardRef::new(CardId::Cut)];
        r.room = Some(Room::Event(EventRoom {
            id: EventId::WickShrine,
            result: None,
        }));
        assert!(r.event_options()[1].1, "the Cut can go");
        assert_eq!(r.event_pick(1, 0), Err(RunError::Eternal));
        r.room = Some(Room::Event(EventRoom {
            id: EventId::MirrorPool,
            result: None,
        }));
        assert_eq!(r.event_pick(0, 0), Err(RunError::Eternal));
        r.room = Some(Room::Rest);
        assert_eq!(r.rest_remove(0), Err(RunError::Eternal));
        assert_eq!(r.deck.len(), 2);
        // With only the Brand left, the options that need a card are grayed out.
        r.deck.truncate(1);
        r.room = Some(Room::Event(EventRoom {
            id: EventId::WickShrine,
            result: None,
        }));
        assert!(!r.event_options()[1].1, "nothing removable");

        let mut r = at(EventId::FacelessSmith);
        r.event_choose(1).unwrap();
        assert_eq!((r.max_hp, r.relics.len()), (63, 2));
        assert!(r.deck.iter().all(|c| c.id != CardId::Brand));
    }

    #[test]
    fn the_smith_is_rarer_than_the_rest() {
        let mut rng = crate::seed::Seed::from_bits(9).stream(Stream::Events);
        let smiths = (0..2000)
            .filter(|_| EventId::roll(&[], &mut rng) == EventId::FacelessSmith)
            .count();
        assert!((10..=100).contains(&smiths), "about 2.4%: {smiths}");
    }

    #[test]
    fn the_lamp_turns_the_room_into_an_elite_fight() {
        let mut r = at(EventId::LampInTheReeds);
        r.event_choose(0).unwrap();
        assert_eq!(r.room, Some(Room::Elite));
        let (combat, kind, _) = r.start_room_combat().unwrap();
        assert_eq!(kind, RoomKind::Elite);
        assert!(!combat.enemies.is_empty());
    }

    #[test]
    fn events_are_remembered_in_the_history() {
        let mut r = at(EventId::PaleTithe);
        r.event_choose(1).unwrap();
        let e = r.history.last().unwrap();
        assert_eq!(e.kind, HistoryKind::Event);
        assert_eq!(
            (e.name.as_str(), e.note.as_str()),
            ("The Pale Tithe", "Take the coin")
        );
    }

    #[test]
    fn entering_an_event_node_picks_an_event_that_blocks_the_map() {
        let mut r = Run::new("K7QM-X2PA".parse().unwrap());
        r.offers.clear();
        let start = r.map.start_nodes()[0];
        r.map.nodes[start].kind = NodeKind::Event;
        assert_eq!(r.enter_node(start), Ok(NodeKind::Event));
        assert!(r.event().is_some());
        assert_eq!(r.events_seen.len(), 1);
        assert!(r.available_nodes().is_empty(), "finish the event first");
    }
}
