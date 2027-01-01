//! Run-level state that persists between fights: HP, gold, deck, relics, the
//! ancient currently offering boons, the act map and where the player is on
//! it, and unclaimed rewards.
//!
//! Flow of an act: choose a boon from the ancient, then repeatedly
//! [`Run::enter_node`] and finish that room (fight: win; rest or shop: do
//! something, then [`Run::leave_room`]), until the boss is beaten and
//! [`Run::next_act`] is allowed. Rewards from a won fight stay claimable until
//! the player enters the next room (or act), which forfeits what is left.

use crate::ancient::{Ancient, Boon, Cost, Gain, percent_of};
use crate::card::{CardId, CardKind, CardRef, gray_choice};
use crate::character::Character;
use crate::combat::{Combat, Phase};
use crate::encounter::{EASY_FLOORS, EncounterId};
use crate::enemy::EnemyKind;
use crate::event_room::{EventId, EventRoom};
use crate::history::{HistoryEntry, HistoryKind};
use crate::incense::{IncenseId, SLOTS};
use crate::map::{Map, NodeId, NodeKind};
use crate::quick::{POOL_PICKS, SHOP_PICKS, roll_pool};
use crate::quick_shop::{OfferKind, QuickShop, VITALITY};
use crate::relic::{RelicId, roll_treasure_relic};
use crate::rewards::{
    CARD_CHOICES, CardOdds, Rewards, RoomKind, maybe_upgraded_at, roll_cards_boosted, roll_cards_of,
};
use crate::score::{
    BOSSES_TO_WIN, CLOSE_SHAVE_PERCENT, RunRecord, RunStats, SWIFT_TURNS, ScoreEntry, score_for,
};
use crate::seed::{Seed, Stream, keys};
use crate::shop::{Shop, ShopItem};
use crate::status::Status;

/// What a won fight's Debt cost, in gold. The three parts add up to the debt: nothing is
/// ever taken beyond them (no HP, no carrying over).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DebtPaid {
    /// Taken out of the gold the fight gave.
    pub from_reward: i32,
    /// Taken out of the purse (never below 0 gold).
    pub from_purse: i32,
    /// What neither could cover, and is forgiven.
    pub forgiven: i32,
}

impl DebtPaid {
    /// All the debt that was settled.
    pub fn total(&self) -> i32 {
        self.from_reward + self.from_purse + self.forgiven
    }
}

/// Share of max HP restored by resting, in percent.
pub const REST_HEAL_PERCENT: i32 = 35;
/// What a chest holds when there is no relic left to find.
const TREASURE_GOLD: i32 = 50;

/// How full the ancient leaves your health, in percent of max HP: 100 is fully healed.
/// Harder ascensions will lower it (80, 60); nothing does yet.
pub const ANCIENT_HEAL_PERCENT: i32 = 100;

/// The highest act a run can be in. [`Run::validate`] refuses a save past it: the act
/// feeds the numbers that key the fight, shop, event and reward streams (`act * 1000 + id`),
/// so an edited huge act would overflow them. It is not tied to how many Ancients there are
/// (`Ancient::for_act` wraps); raise it together with the number of acts.
pub const MAX_ACT: u32 = 3;

pub const STARTING_HP: i32 = 70;
pub const STARTING_GOLD: i32 = 99;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunError {
    /// Choose a boon from the ancient before fighting.
    BoonPending,
    NoBoonPending,
    /// Claim or leave the rewards before starting a fight directly.
    RewardsPending,
    /// That reward isn't there (never offered, or already claimed).
    NothingToClaim,
    BadChoice,
    RunOver,
    /// Beat the boss before moving to the next act.
    ActNotComplete,
    /// That node isn't reachable from where you are.
    NotAvailable,
    /// Finish the current room first.
    RoomPending,
    /// You are not in a room where that can be done.
    WrongRoom,
    NotEnoughGold,
    AlreadySold,
    /// That card has already been upgraded.
    AlreadyUpgraded,
    /// The Chalice of Rot stops all healing from rests.
    CannotHeal,
    /// An Eternal card can't be removed or transformed.
    Eternal,
    /// You can't take that option now (too dear, or nothing to use it on).
    Unavailable,
    /// That option works on a card from your deck: choose one.
    NeedsCard,
    /// The Heirloom Locket is waiting for a card to make Innate.
    InnatePending,
    /// All three incense slots are taken: discard one first.
    IncenseFull,
    /// There is no incense in that slot.
    NoIncense,
    /// Nothing to heal: using it now would waste it.
    AtFullHp,
    /// Confirm your picks from the card pool first.
    PoolPending,
    /// There is no card pool to pick from.
    NoPoolPending,
    /// You may take at most 3 cards from the pool.
    TooManyPicks,
    /// You are not in the Quick Play shop.
    NoQuickShop,
    /// That offer has already been taken.
    OfferTaken,
    /// You have taken all the offers you may.
    ShopFull,
}

/// Bounds [`Run::validate`] puts on numbers read from a save.
const LIMIT_HP: i32 = 1_000_000;
const LIMIT_GOLD: i32 = 10_000_000;
const LIMIT_COUNT: u32 = 1_000_000;
/// Floor and column of a map node (a real map is 15 by 7, with the boss above).
const LIMIT_MAP: usize = 64;

/// The room the player is currently in, until it is finished.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Room {
    Fight,
    Elite,
    Boss,
    Rest,
    Shop(Shop),
    /// Quick Play's free shop.
    QuickShop(QuickShop),
    Event(EventRoom),
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Run {
    pub seed: Seed,
    /// Who is playing: decides the starting deck and relic, the energy and the card pool.
    pub character: Character,
    pub hp: i32,
    pub max_hp: i32,
    pub gold: i32,
    pub deck: Vec<CardRef>,
    pub relics: Vec<RelicId>,
    /// The incense carried: up to [`SLOTS`], empty at the start.
    #[serde(default)]
    pub incense: [Option<IncenseId>; SLOTS],
    pub act: u32,
    /// Fights started so far; keys each fight's RNG streams.
    pub fights: u32,
    /// Seeded rolls made outside a fight so far (gray card offers, random upgrades); with
    /// `fights` it keys those rolls, so nothing shown to the player can change them.
    #[serde(default)]
    pub rolls: u32,
    pub dead: bool,
    pub ancient: Ancient,
    /// Boons on offer now. Empty once one is chosen.
    pub offers: Vec<Boon>,
    /// Unclaimed rewards from the last fight, if any.
    pub rewards: Option<Rewards>,
    pub map: Map,
    /// The last node entered; `None` at the start of an act.
    pub position: Option<NodeId>,
    /// Every node entered this act, in order.
    pub visited: Vec<NodeId>,
    pub room: Option<Room>,
    /// A rest site or shop that was walked out of. It can be walked back into
    /// until another room is entered (or the act ends).
    pub left_room: Option<Room>,
    /// The boss is beaten; the next act may begin.
    pub act_complete: bool,
    /// Cards removed at shops so far (raises the price).
    pub removals: u32,
    /// The events met so far this run (they don't repeat until all have been).
    pub events_seen: Vec<EventId>,
    /// What the run has done, for scoring.
    pub stats: RunStats,
    /// Everything that happened, in order.
    pub history: Vec<HistoryEntry>,
    /// Enough bosses have fallen: the run is won.
    pub won: bool,
    /// How the run is played. Saves from before modes existed are Normal.
    #[serde(default)]
    pub mode: RunMode,
    /// Quick Play: the cards on offer before the first stop. Empty once confirmed.
    #[serde(default)]
    pub quick_pool: Vec<CardId>,
    /// Cards still to be made Innate (Heirloom Locket): each waits for the player to pick
    /// one from the deck.
    #[serde(default)]
    pub innate_pending: u32,
    /// Cards upgraded outside a fight that a screen has not been told of yet. Transient:
    /// not saved, not part of the run's identity.
    #[serde(skip)]
    pub upgraded: Vec<Upgraded>,
    /// Every decision of the run, in order: see [`record`]. A save from before the log has
    /// none.
    #[serde(default)]
    pub log: Vec<LogEntry>,
    /// The log covers the whole run, so it can be replayed. Saves from before the log read
    /// as false.
    #[serde(default)]
    pub log_complete: bool,
    /// The rules the run STARTED under ([`crate::RULES_REV`]); a save from before the stamp
    /// reads 0 (unknown). It is kept through saves, so a run resumed by a later build is
    /// still stamped with the rules its log was begun under.
    #[serde(default)]
    pub rules_rev: u32,
    /// The build that started the run ([`crate::RULES_VERSION`]); a label.
    #[serde(default)]
    pub rules: String,
    /// A call that records itself is under way: the ones it makes are part of it.
    #[serde(skip)]
    in_call: bool,
    /// The group of the fight started from a room, until it is finished.
    #[serde(skip)]
    last_enc: Option<EncounterId>,
}

/// A deck card that was upgraded outside a fight, for a screen to show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Upgraded {
    /// The card as it was before the upgrade.
    pub card: CardRef,
    /// Where it sits in the deck.
    pub deck_index: usize,
    /// The relic that did it, or `None` for a rest, an event, or a shop offer.
    pub by: Option<RelicId>,
}

/// The kind of run: the full three acts, or the short Quick Play route.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum RunMode {
    #[default]
    Normal,
    Quick,
}

impl Run {
    /// A run as the Haunter.
    pub fn new(seed: Seed) -> Run {
        Run::with_character(seed, Character::Haunter)
    }

    pub fn with_character(seed: Seed, character: Character) -> Run {
        Run::with_mode(seed, character, RunMode::Normal)
    }

    pub fn with_mode(seed: Seed, character: Character, mode: RunMode) -> Run {
        let hp = character.spec().starting_hp();
        let mut run = Run {
            seed,
            character,
            hp,
            max_hp: hp,
            gold: STARTING_GOLD,
            deck: character
                .starter_deck()
                .into_iter()
                .map(CardRef::from)
                .collect(),
            relics: vec![character.starter_relic()],
            incense: [None; SLOTS],
            act: 1,
            fights: 0,
            rolls: 0,
            dead: false,
            ancient: Ancient::for_act(1),
            offers: Vec::new(),
            rewards: None,
            map: Map::default(),
            position: None,
            visited: Vec::new(),
            room: None,
            left_room: None,
            act_complete: false,
            removals: 0,
            events_seen: Vec::new(),
            stats: RunStats::default(),
            history: Vec::new(),
            won: false,
            mode,
            quick_pool: Vec::new(),
            innate_pending: 0,
            upgraded: Vec::new(),
            log: Vec::new(),
            log_complete: true,
            rules_rev: crate::RULES_REV,
            rules: crate::RULES_VERSION.to_string(),
            in_call: false,
            last_enc: None,
        };
        run.begin_act();
        if mode == RunMode::Quick {
            let mut rng = seed.stream_n(Stream::Rewards, keys::QUICK_POOL);
            run.quick_pool = roll_pool(character, &mut rng);
        }
        run
    }

    /// Quick Play: the card pool is waiting for the player's picks.
    pub fn pool_pending(&self) -> bool {
        !self.quick_pool.is_empty()
    }

    /// Take the pool cards at `picks` (0 to [`POOL_PICKS`], no repeats) and close the pool.
    pub(crate) fn confirm_pool_raw(&mut self, picks: &[usize]) -> Result<(), RunError> {
        if !self.pool_pending() {
            return Err(RunError::NoPoolPending);
        }
        if picks.len() > POOL_PICKS {
            return Err(RunError::TooManyPicks);
        }
        let valid = picks
            .iter()
            .enumerate()
            .all(|(n, &i)| i < self.quick_pool.len() && !picks[..n].contains(&i));
        if !valid {
            return Err(RunError::BadChoice);
        }
        for &i in picks {
            let card = CardRef::from(self.quick_pool[i]);
            self.deck.push(card);
            self.log(
                HistoryEntry::new(HistoryKind::CardTaken, card.def().display_name())
                    .nums(card.upgraded as i64, 0),
            );
        }
        self.quick_pool.clear();
        Ok(())
    }

    /// Bosses that must fall to win the run.
    pub fn bosses_to_win(&self) -> u32 {
        BOSSES_TO_WIN
    }

    /// How full the ancient leaves your health, in percent of max HP.
    pub fn ancient_heal_percent(&self) -> i32 {
        ANCIENT_HEAL_PERCENT
    }

    /// Heal up to `percent` of max HP (rounded up). Never lowers your HP.
    pub(crate) fn heal_up_to_percent(&mut self, percent: i32) {
        let target = (self.max_hp * percent.clamp(0, 100) + 99) / 100;
        self.hp = self.hp.max(target.min(self.max_hp));
    }

    fn begin_act(&mut self) {
        // The ancient finds you rested, before it prices its bargains.
        self.heal_up_to_percent(self.ancient_heal_percent());
        self.ancient = Ancient::for_act(self.act);
        let mut rng = self.seed.stream_n(Stream::Events, self.act);
        self.offers = self.ancient.roll_offers(self, &mut rng);
        self.map = match self.mode {
            RunMode::Normal => Map::generate(&mut self.seed.stream_n(Stream::Map, self.act)),
            RunMode::Quick => Map::quick(),
        };
        self.position = None;
        self.visited.clear();
        self.room = None;
        self.left_room = None;
        self.act_complete = false;
    }

    /// Whether a run read back from a save (which may be damaged or edited by hand) can be
    /// played without indexing out of range: the map and where the player stands on it,
    /// the act, the health, and what is pending in the room. `Err` says what is wrong.
    pub fn validate(&self) -> Result<(), String> {
        let nodes = self.map.nodes.len();
        if nodes == 0 {
            return Err("the map has no rooms".into());
        }
        for (i, node) in self.map.nodes.iter().enumerate() {
            if let Some(n) = node.next.iter().find(|&&n| n >= nodes) {
                return Err(format!("room {i} leads to room {n}, but there are {nodes}"));
            }
        }
        if let Some(p) = self.position.filter(|&p| p >= nodes) {
            return Err(format!("position {p} is outside the map ({nodes} rooms)"));
        }
        if let Some(v) = self.visited.iter().find(|&&v| v >= nodes) {
            return Err(format!(
                "visited room {v} is outside the map ({nodes} rooms)"
            ));
        }
        if self.max_hp < 1 || !(0..=self.max_hp).contains(&self.hp) {
            return Err(format!("hp {} is outside 0..={}", self.hp, self.max_hp));
        }
        if !(1..=MAX_ACT).contains(&self.act) {
            return Err(format!("act {} is outside 1..={MAX_ACT}", self.act));
        }
        // Numbers: far above anything a played run reaches (a whole run ends with under a
        // thousand gold, a few hundred max HP and a few hundred fights), far below an
        // overflow of the arithmetic done on them.
        if self.max_hp > LIMIT_HP {
            return Err(format!("max hp {} is above {LIMIT_HP}", self.max_hp));
        }
        if !(0..=LIMIT_GOLD).contains(&self.gold) {
            return Err(format!("gold {} is outside 0..={LIMIT_GOLD}", self.gold));
        }
        for (name, n) in [
            ("fights", self.fights),
            ("rolls", self.rolls),
            ("removals", self.removals),
        ] {
            if n > LIMIT_COUNT {
                return Err(format!("{name} {n} is above {LIMIT_COUNT}"));
            }
        }
        if let Some((i, _)) = self
            .map
            .nodes
            .iter()
            .enumerate()
            .find(|(_, n)| n.floor > LIMIT_MAP || n.col > LIMIT_MAP)
        {
            return Err(format!("room {i} is placed outside the map grid"));
        }
        if Seed::from_bits(self.seed.bits()) != self.seed {
            return Err("the seed has more than 40 bits".into());
        }
        for room in [&self.room, &self.left_room].into_iter().flatten() {
            if let Room::Shop(shop) = room {
                let prices = shop
                    .cards
                    .iter()
                    .chain(&shop.gray)
                    .map(|i| i.price)
                    .chain(shop.relics.iter().map(|i| i.price))
                    .chain(shop.incense.iter().map(|i| i.price))
                    .chain([shop.removal_price]);
                if prices.into_iter().any(|p| !(0..=LIMIT_GOLD).contains(&p)) {
                    return Err("a shop price is outside 0..=the gold limit".into());
                }
            }
            if let Room::QuickShop(shop) = room
                && (shop.taken > shop.offers.len()
                    || shop.offers.iter().filter(|o| o.taken).count() > shop.taken)
            {
                return Err("the quick shop has taken more offers than it holds".into());
            }
        }
        Ok(())
    }

    /// The run has been won and the last boss is down: it is time to show
    /// the result.
    pub fn is_finished_victory(&self) -> bool {
        self.won && self.act_complete
    }

    /// The whole run as it stands, scored with `secs` seconds on the clock.
    pub fn record(&self, secs: u64) -> RunRecord {
        let score = score_for(&self.stats, self.won, self.hp, secs, self.bosses_to_win());
        RunRecord {
            entry: ScoreEntry {
                seed: self.seed.to_string(),
                won: self.won,
                score: score.total,
                secs,
                bosses: self.stats.bosses,
                rooms: self.stats.rooms,
                mode: self.mode,
            },
            score,
            stats: self.stats,
            act: self.act,
            hp: self.hp,
            max_hp: self.max_hp,
            gold: self.gold,
            deck: self
                .deck
                .iter()
                .map(|c| (format!("{:?}", c.id), c.def().display_name(), c.upgraded))
                .collect(),
            relics: self.relics.iter().map(|r| r.name().to_string()).collect(),
            history: self.history.clone(),
            mode: self.mode,
            character: self.character,
            log: self.log.clone(),
            replayable: self.log_complete,
            rules: self.rules.clone(),
            rules_rev: self.rules_rev,
        }
    }

    /// Add an entry to the history, stamped with the act and floor.
    pub(crate) fn log(&mut self, mut entry: HistoryEntry) {
        entry.act = self.act;
        entry.floor = self
            .position
            .and_then(|p| self.map.get(p))
            .map_or(0, |n| n.floor as u32 + 1);
        self.history.push(entry);
    }

    /// Move on to the next act and its ancient.
    pub(crate) fn next_act_raw(&mut self) -> Result<(), RunError> {
        if self.dead {
            return Err(RunError::RunOver);
        }
        if !self.offers.is_empty() {
            return Err(RunError::BoonPending);
        }
        if self.innate_pending > 0 {
            return Err(RunError::InnatePending);
        }
        if !self.act_complete {
            return Err(RunError::ActNotComplete);
        }
        // Moving on forfeits anything left unclaimed.
        self.rewards = None;
        self.act += 1;
        self.begin_act();
        Ok(())
    }

    // ---- map ------------------------------------------------------------

    /// Nodes the player may enter now. Empty while a boon or room is still
    /// pending, and once the boss is beaten. Unclaimed rewards don't block the
    /// map: the player may head on and forfeit them.
    pub fn available_nodes(&self) -> Vec<NodeId> {
        if self.dead || !self.offers.is_empty() || self.pool_pending() || self.room.is_some() {
            return Vec::new();
        }
        match self.position {
            None => self.map.start_nodes(),
            Some(p) => self.map.get(p).map_or_else(Vec::new, |n| n.next.clone()),
        }
    }

    /// The rooms on the way to `target` from where you stand (both ends included), or just
    /// `target` when it can't be reached from here.
    pub fn path_to(&self, target: NodeId) -> Vec<NodeId> {
        let map = &self.map;
        let mut ahead: Vec<NodeId> = self.available_nodes();
        ahead.extend(self.position);
        let mut i = 0;
        while i < ahead.len() {
            for &n in &map.node(ahead[i]).next {
                if !ahead.contains(&n) {
                    ahead.push(n);
                }
            }
            i += 1;
        }
        if !ahead.contains(&target) {
            return vec![target];
        }
        // Back from the target, keeping only rooms that are ahead of you.
        let mut path = vec![target];
        let mut i = 0;
        while i < path.len() {
            for (id, node) in map.nodes.iter().enumerate() {
                if node.next.contains(&path[i]) && ahead.contains(&id) && !path.contains(&id) {
                    path.push(id);
                }
            }
            i += 1;
        }
        path
    }

    /// Step onto a node. Fights are then started with [`Run::start_combat`].
    pub(crate) fn enter_node_raw(&mut self, id: NodeId) -> Result<NodeKind, RunError> {
        if self.dead {
            return Err(RunError::RunOver);
        }
        if !self.offers.is_empty() {
            return Err(RunError::BoonPending);
        }
        if self.innate_pending > 0 {
            return Err(RunError::InnatePending);
        }
        if self.pool_pending() {
            return Err(RunError::PoolPending);
        }
        if self.room.is_some() {
            return Err(RunError::RoomPending);
        }
        if !self.available_nodes().contains(&id) {
            return Err(RunError::NotAvailable);
        }
        // (Looked up before anything is written: on an error nothing changes.)
        let Some(kind) = self.map.get(id).map(|n| n.kind) else {
            return Err(RunError::NotAvailable);
        };
        // Heading on forfeits anything left unclaimed, and the way back.
        self.rewards = None;
        self.left_room = None;
        self.position = Some(id);
        self.visited.push(id);
        self.stats.rooms += 1;
        self.log(HistoryEntry::new(HistoryKind::Room, kind.name()));
        if kind == NodeKind::Treasure {
            // A chest has no room to stand in: what is in it is simply there to claim.
            let mut rng = self.seed.stream_n(
                Stream::Rewards,
                keys::TREASURE + self.act * keys::ACT_STRIDE + id as u32,
            );
            self.rewards = Some(
                match roll_treasure_relic(self.character, &self.relics, &mut rng) {
                    Some(relic) => Rewards {
                        relic: Some(relic),
                        ..Rewards::default()
                    },
                    // Nothing left to find: some gold instead.
                    None => Rewards {
                        gold: Some(TREASURE_GOLD),
                        ..Rewards::default()
                    },
                },
            );
            if self.mode == RunMode::Quick
                && let Some(r) = &mut self.rewards
            {
                // No gold in Quick Play: an empty chest has nothing to claim.
                r.gold = None;
                if r.is_empty() {
                    self.rewards = None;
                }
            }
            return Ok(kind);
        }
        self.room = Some(match kind {
            NodeKind::Treasure => return Ok(kind), // handled above
            NodeKind::Fight => Room::Fight,
            NodeKind::Elite => Room::Elite,
            NodeKind::Boss => Room::Boss,
            NodeKind::Rest => Room::Rest,
            NodeKind::Shop if self.mode == RunMode::Quick => {
                // Each act has its own offers: the route's node ids repeat every act.
                let mut rng = self.seed.stream_n(
                    Stream::Shop,
                    keys::QUICK_SHOP + self.act * keys::ACT_STRIDE + id as u32,
                );
                Room::QuickShop(QuickShop::roll(self, &mut rng))
            }
            NodeKind::Shop => {
                let mut rng = self
                    .seed
                    .stream_n(Stream::Shop, self.act * keys::ACT_STRIDE + id as u32);
                let lamp = self.relics.contains(&RelicId::HagglersLamp);
                let (gray_slots, gray_discount) = if lamp {
                    (
                        crate::relic::hagglers_lamp::GRAY_SLOTS,
                        crate::relic::hagglers_lamp::GRAY_DISCOUNT_PCT,
                    )
                } else {
                    (crate::shop::GRAY_SLOTS, 0)
                };
                Room::Shop(Shop::roll(
                    self.character,
                    &self.relics,
                    self.removals,
                    gray_slots,
                    gray_discount,
                    &mut rng,
                ))
            }
            NodeKind::Event => {
                let mut rng = self.seed.stream_n(
                    Stream::Events,
                    keys::EVENT_ROLL + self.act * keys::ACT_STRIDE + id as u32,
                );
                let event = EventId::roll(&self.events_seen, &mut rng);
                self.events_seen.push(event);
                Room::Event(EventRoom {
                    id: event,
                    result: None,
                })
            }
        });
        Ok(kind)
    }

    /// Walk out of a rest site or shop. Fight rooms end when the fight is won.
    /// The room is kept: [`Run::return_to_room`] goes back in until another
    /// room is entered.
    pub(crate) fn leave_room_raw(&mut self) -> Result<(), RunError> {
        match self.room {
            Some(Room::Rest) | Some(Room::Shop(_)) | Some(Room::QuickShop(_)) => {
                self.left_room = self.room.take();
                Ok(())
            }
            _ => Err(RunError::WrongRoom),
        }
    }

    /// Walk back into the rest site or shop that was just left, as it was.
    pub(crate) fn return_to_room_raw(&mut self) -> Result<(), RunError> {
        if self.dead {
            return Err(RunError::RunOver);
        }
        if !self.offers.is_empty() {
            return Err(RunError::BoonPending);
        }
        if self.innate_pending > 0 {
            return Err(RunError::InnatePending);
        }
        if self.room.is_some() {
            return Err(RunError::RoomPending);
        }
        self.room = Some(self.left_room.take().ok_or(RunError::WrongRoom)?);
        Ok(())
    }

    // ---- rest site ------------------------------------------------------

    /// Whether any relic forbids resting to heal.
    pub fn can_rest_heal(&self) -> bool {
        !self.relics.iter().any(|r| r.def().blocks_rest_heal())
    }

    /// Heal [`REST_HEAL_PERCENT`]% of max HP. Returns the HP actually healed.
    pub(crate) fn rest_heal_raw(&mut self) -> Result<i32, RunError> {
        if self.room != Some(Room::Rest) {
            return Err(RunError::WrongRoom);
        }
        if !self.can_rest_heal() {
            return Err(RunError::CannotHeal);
        }
        let heal = (self.max_hp * REST_HEAL_PERCENT / 100).max(1);
        let before = self.hp;
        self.hp = (self.hp + heal).min(self.max_hp);
        self.room = None;
        let healed = self.hp - before;
        self.log(HistoryEntry::new(HistoryKind::Rest, "Rest").nums(healed as i64, 0));
        for relic in self.relics.clone() {
            relic.def().on_rest(self);
        }
        Ok(healed)
    }

    /// The key part for the next outside-a-fight roll: `fights * FIGHT_STRIDE + rolls`,
    /// the roll count wrapping within a fight's stride. Counts the roll.
    fn next_roll_key(&mut self) -> u32 {
        let key = self.fights * keys::FIGHT_STRIDE + self.rolls % keys::FIGHT_STRIDE;
        self.rolls += 1;
        key
    }

    /// Upgrade up to `count` random cards in the deck (all of one `kind` if given),
    /// chosen the same way every time for the same run. Cards that can't be upgraded
    /// are skipped. Returns how many were upgraded. `by` is the relic doing it, if any.
    pub(crate) fn upgrade_random_cards(
        &mut self,
        kind: Option<CardKind>,
        count: usize,
        by: Option<RelicId>,
    ) -> usize {
        let mut rng = self
            .seed
            .stream_n(Stream::Rewards, keys::UPGRADE_RANDOM + self.next_roll_key());
        let mut options: Vec<usize> = self
            .deck
            .iter()
            .enumerate()
            .filter(|(_, c)| c.upgradable() && kind.is_none_or(|k| c.def().kind == k))
            .map(|(i, _)| i)
            .collect();
        rng.shuffle(&mut options);
        options.truncate(count);
        for &i in &options {
            self.upgrade_card(i, by);
            let name = self.deck[i].def().display_name();
            self.log(HistoryEntry::new(HistoryKind::CardUpgraded, name));
        }
        options.len()
    }

    /// Upgrade the deck card at `deck_index` and note it for a screen ([`Upgraded`]).
    /// The caller has checked the index and that the card can be upgraded.
    pub(crate) fn upgrade_card(&mut self, deck_index: usize, by: Option<RelicId>) {
        let card = self.deck[deck_index];
        self.deck[deck_index].upgraded = true;
        self.upgraded.push(Upgraded {
            card,
            deck_index,
            by,
        });
    }

    /// The cards upgraded outside a fight since the last call, in order, and forget them.
    pub fn take_upgraded(&mut self) -> Vec<Upgraded> {
        std::mem::take(&mut self.upgraded)
    }

    /// Instead of healing, upgrade the card at `deck_index`. Each card can be
    /// upgraded once.
    pub(crate) fn rest_upgrade_raw(&mut self, deck_index: usize) -> Result<CardRef, RunError> {
        if self.room != Some(Room::Rest) {
            return Err(RunError::WrongRoom);
        }
        let card = self.deck.get(deck_index).ok_or(RunError::BadChoice)?;
        if !card.upgradable() {
            return Err(RunError::AlreadyUpgraded);
        }
        self.upgrade_card(deck_index, None);
        let upgraded = self.deck[deck_index];
        self.room = None;
        self.log(HistoryEntry::new(
            HistoryKind::CardUpgraded,
            upgraded.def().display_name(),
        ));
        Ok(upgraded)
    }

    /// Whether the deck has any card left to upgrade.
    pub fn has_upgradable_card(&self) -> bool {
        self.deck.iter().any(|c| c.upgradable())
    }

    // ---- shop -----------------------------------------------------------

    fn shop_mut(&mut self) -> Result<&mut Shop, RunError> {
        match &mut self.room {
            Some(Room::Shop(s)) => Ok(s),
            _ => Err(RunError::WrongRoom),
        }
    }

    /// The part every shelf purchase shares: the index, sold and price checks, then the
    /// gold and `spent` update. `veto` is an error that stops the buy after the price is
    /// known to be affordable. Returns what was bought and what it cost.
    fn take_shop_item<T: Copy>(
        &mut self,
        shelf: fn(&mut Shop) -> &mut Vec<ShopItem<T>>,
        index: usize,
        veto: Option<RunError>,
    ) -> Result<(T, i32), RunError> {
        let gold = self.gold;
        let item = shelf(self.shop_mut()?)
            .get_mut(index)
            .ok_or(RunError::BadChoice)?;
        if item.sold {
            return Err(RunError::AlreadySold);
        }
        if item.price > gold {
            return Err(RunError::NotEnoughGold);
        }
        if let Some(err) = veto {
            return Err(err);
        }
        item.sold = true;
        let (bought, price) = (item.item, item.price);
        self.gold -= price;
        self.stats.spent += price as u32;
        Ok((bought, price))
    }

    pub(crate) fn buy_card_raw(&mut self, index: usize) -> Result<(), RunError> {
        let (card, price) = self.take_shop_item(|s| &mut s.cards, index, None)?;
        self.deck.push(card);
        self.log(
            HistoryEntry::new(HistoryKind::CardBought, card.def().display_name())
                .nums(price as i64, card.upgraded as i64),
        );
        Ok(())
    }

    pub(crate) fn buy_relic_raw(&mut self, index: usize) -> Result<(), RunError> {
        let (relic, price) = self.take_shop_item(|s| &mut s.relics, index, None)?;
        self.gain_relic(relic);
        self.log(HistoryEntry::new(HistoryKind::RelicBought, relic.name()).nums(price as i64, 0));
        Ok(())
    }

    /// Buy the gray card at `index`.
    pub(crate) fn buy_gray_raw(&mut self, index: usize) -> Result<(), RunError> {
        let (card, price) = self.take_shop_item(|s| &mut s.gray, index, None)?;
        self.deck.push(card);
        self.log(
            HistoryEntry::new(HistoryKind::CardBought, card.def().display_name())
                .nums(price as i64, card.upgraded as i64),
        );
        Ok(())
    }

    /// Buy the incense at `index`. It needs a free slot: discard one first if all are full.
    pub(crate) fn buy_incense_raw(&mut self, index: usize) -> Result<(), RunError> {
        let veto = (!self.incense_has_room()).then_some(RunError::IncenseFull);
        let (id, price) = self.take_shop_item(|s| &mut s.incense, index, veto)?;
        self.gain_incense(id)?;
        self.log(HistoryEntry::new(HistoryKind::IncenseBought, id.name()).nums(price as i64, 0));
        Ok(())
    }

    /// Pay to remove the card at `deck_index`. Once per shop; the price rises
    /// each time it is bought during the run.
    pub(crate) fn buy_removal_raw(&mut self, deck_index: usize) -> Result<CardRef, RunError> {
        let gold = self.gold;
        let target = self.deck.get(deck_index).copied();
        let shop = self.shop_mut()?;
        if shop.removal_used {
            return Err(RunError::AlreadySold);
        }
        let target = target.ok_or(RunError::BadChoice)?;
        if !target.removable() {
            return Err(RunError::Eternal);
        }
        if shop.removal_price > gold {
            return Err(RunError::NotEnoughGold);
        }
        shop.removal_used = true;
        let price = shop.removal_price;
        self.gold -= price;
        self.stats.spent += price as u32;
        self.removals += 1;
        self.stats.pruned += 1;
        let card = self.deck.remove(deck_index);
        self.log(
            HistoryEntry::new(HistoryKind::CardRemoved, card.def().display_name())
                .nums(price as i64, 0)
                .note("shop"),
        );
        Ok(card)
    }

    // ---- quick play shop --------------------------------------------------

    /// Take the free offer at `index`. Offers that work on a card of your deck
    /// (a picked upgrade, a removal) need `deck_index`. A refused offer is not spent.
    /// A rare-card choice opens as rewards and counts as taken at once.
    pub(crate) fn take_offer_raw(
        &mut self,
        index: usize,
        deck_index: Option<usize>,
    ) -> Result<(), RunError> {
        let Some(Room::QuickShop(shop)) = &self.room else {
            return Err(RunError::NoQuickShop);
        };
        let offer = shop.offers.get(index).ok_or(RunError::BadChoice)?.clone();
        if offer.taken {
            return Err(RunError::OfferTaken);
        }
        if shop.taken >= SHOP_PICKS {
            return Err(RunError::ShopFull);
        }
        match offer.kind {
            OfferKind::Relic => {
                let relic = offer.relic.ok_or(RunError::Unavailable)?;
                self.gain_relic(relic);
                self.log(HistoryEntry::new(HistoryKind::RelicTaken, relic.name()));
            }
            OfferKind::RareCards => {
                self.rewards = Some(Rewards {
                    cards: Some(offer.cards).filter(|c| !c.is_empty()),
                    ..Rewards::default()
                });
            }
            OfferKind::TwoCards => {
                for card in offer.cards {
                    self.deck.push(card);
                    self.log(
                        HistoryEntry::new(HistoryKind::CardTaken, card.def().display_name())
                            .nums(card.upgraded as i64, 0),
                    );
                }
            }
            OfferKind::RandomUpgrade => {
                // Refused before the roll is taken: a refused offer is not logged, so it
                // must not move `rolls`, or a replay of the log keys later rolls differently.
                if !self.has_upgradable_card() || self.upgrade_random_cards(None, 1, None) == 0 {
                    return Err(RunError::Unavailable);
                }
            }
            OfferKind::PickUpgrade => {
                let i = deck_index.ok_or(RunError::NeedsCard)?;
                let card = self.deck.get(i).ok_or(RunError::BadChoice)?;
                if !card.upgradable() {
                    return Err(RunError::AlreadyUpgraded);
                }
                self.upgrade_card(i, None);
                let name = self.deck[i].def().display_name();
                self.log(HistoryEntry::new(HistoryKind::CardUpgraded, name));
            }
            OfferKind::Removal => {
                let i = deck_index.ok_or(RunError::NeedsCard)?;
                let card = self.deck.get(i).ok_or(RunError::BadChoice)?;
                if !card.removable() {
                    return Err(RunError::Eternal);
                }
                let card = self.deck.remove(i);
                self.stats.pruned += 1;
                self.log(
                    HistoryEntry::new(HistoryKind::CardRemoved, card.def().display_name())
                        .nums(0, 0)
                        .note("quick shop"),
                );
            }
            OfferKind::Incense => {
                let id = offer.incense.ok_or(RunError::Unavailable)?;
                self.gain_incense(id)?;
                self.log(HistoryEntry::new(HistoryKind::IncenseTaken, id.name()));
            }
            OfferKind::Heal => self.hp = self.max_hp,
            OfferKind::Vitality => self.gain_max_hp(VITALITY),
        }
        if let Some(Room::QuickShop(shop)) = &mut self.room {
            shop.offers[index].taken = true;
            shop.taken += 1;
        }
        Ok(())
    }

    // ---- ancients -------------------------------------------------------

    pub(crate) fn choose_boon_raw(&mut self, index: usize) -> Result<(), RunError> {
        if self.offers.is_empty() {
            return Err(RunError::NoBoonPending);
        }
        let boon = *self.offers.get(index).ok_or(RunError::BadChoice)?;
        self.offers.clear();
        let ancient = self.ancient.name();
        self.log(HistoryEntry::new(HistoryKind::Boon, boon.name()).note(ancient));
        self.apply_boon(boon);
        Ok(())
    }

    /// Pay the cost, then take the gain. A card choice opens as rewards.
    fn apply_boon(&mut self, boon: Boon) {
        if let Some(cost) = boon.cost {
            let n = cost.amount(self);
            match cost {
                Cost::Gold(_) => self.gold = (self.gold - n).max(0),
                Cost::HpPercent(_) => self.hp = (self.hp - n).max(1),
                Cost::MaxHpPercent(_) => self.lose_max_hp(n),
            }
        }
        match boon.gain {
            Gain::Relic(r) => self.gain_relic(r),
            // Offers always resolve this; a stray one gives nothing.
            Gain::RandomRelic => {}
            Gain::Gold(n) => self.gold += n,
            Gain::MaxHpPercent(p) => self.gain_max_hp(percent_of(self.max_hp, p)),
            Gain::HealFull => self.hp = self.max_hp,
            Gain::RemoveCards { card, count } => {
                for _ in 0..count {
                    // Plain copies go first; upgraded ones are kept if possible.
                    let at = self
                        .deck
                        .iter()
                        .position(|c| c.id == card && !c.upgraded)
                        .or_else(|| self.deck.iter().position(|c| c.id == card));
                    if let Some(i) = at {
                        self.deck.remove(i);
                    }
                }
            }
            Gain::GainCard(c) => self.deck.push(CardRef::new(c)),
            Gain::CardChoice(rarity) => {
                let mut rng = self
                    .seed
                    .stream_n(Stream::Events, keys::EVENT_CARD_CHOICE + self.act);
                let odds = CardOdds::for_relics(&self.relics);
                let cards = match rarity {
                    Some(r) => roll_cards_of(r, self.character, CARD_CHOICES, &mut rng),
                    None => roll_cards_boosted(
                        RoomKind::Normal,
                        self.character,
                        CARD_CHOICES,
                        odds.rare_boost,
                        &mut rng,
                    ),
                };
                self.rewards = Some(Rewards {
                    cards: Some(maybe_upgraded_at(cards, odds.upgraded_percent, &mut rng)),
                    ..Rewards::default()
                });
            }
        }
    }

    /// Offer a pick of [`CARD_CHOICES`] distinct gray cards as a cards-only reward, the way
    /// a card choice from an ancient arrives. Does nothing and returns `false` if rewards
    /// are already waiting or there is no gray card to offer.
    pub fn offer_gray_choice(&mut self) -> bool {
        if self.rewards.is_some() {
            return false;
        }
        self.queue_gray_choice()
    }

    /// Add a pick of CARD_CHOICES distinct gray cards to the rewards: on its own if
    /// nothing waits, otherwise behind the card choices already there. False if there is
    /// no gray card to offer.
    pub(crate) fn queue_gray_choice(&mut self) -> bool {
        // The fight and the roll count key it, so two offers in a run differ.
        let mut rng = self
            .seed
            .stream_n(Stream::Rewards, keys::GRAY_CHOICE + self.next_roll_key());
        let cards: Vec<CardRef> = gray_choice(&mut rng, CARD_CHOICES)
            .into_iter()
            .map(CardRef::new)
            .collect();
        if cards.is_empty() {
            return false;
        }
        let rewards = self.rewards.get_or_insert_with(Rewards::default);
        rewards.push_card_choice(cards);
        true
    }

    /// Make the deck card at `deck_index` Innate for the rest of the run, using up one of
    /// the picks Heirloom Locket gave.
    pub(crate) fn choose_innate_raw(&mut self, deck_index: usize) -> Result<(), RunError> {
        if self.innate_pending == 0 {
            return Err(RunError::NothingToClaim);
        }
        let card = self.deck.get_mut(deck_index).ok_or(RunError::BadChoice)?;
        if !card.can_be_made_innate() {
            return Err(RunError::BadChoice);
        }
        card.innate = true;
        self.innate_pending -= 1;
        Ok(())
    }

    pub(crate) fn gain_max_hp(&mut self, n: i32) {
        self.max_hp += n;
        self.hp += n;
    }

    pub(crate) fn lose_max_hp(&mut self, n: i32) {
        self.max_hp -= n;
        self.hp = self.hp.min(self.max_hp);
    }

    /// Whether there is a free incense slot.
    pub fn incense_has_room(&self) -> bool {
        self.incense.iter().any(Option::is_none)
    }

    /// Put an incense in the first free slot, and say which. `IncenseFull` if all are taken.
    pub fn gain_incense(&mut self, id: IncenseId) -> Result<usize, RunError> {
        let slot = self
            .incense
            .iter()
            .position(Option::is_none)
            .ok_or(RunError::IncenseFull)?;
        self.incense[slot] = Some(id);
        Ok(slot)
    }

    /// Throw away the incense in `slot` unused, between fights: on the map, in a shop, over
    /// the rewards. (In a fight it is a combat action, so the fight's own state stays right.)
    pub(crate) fn discard_incense_raw(&mut self, slot: usize) -> Result<IncenseId, RunError> {
        let id = self
            .incense
            .get_mut(slot)
            .and_then(Option::take)
            .ok_or(RunError::NoIncense)?;
        self.log(HistoryEntry::new(HistoryKind::IncenseDiscarded, id.name()));
        Ok(id)
    }

    /// Burn the incense in `slot` outside a fight, if it can be ([`IncenseId::usable_out_of_combat`])
    /// and would do something now. It is gone from the slot, as it is when burned in a fight.
    pub(crate) fn use_incense_raw(&mut self, slot: usize) -> Result<IncenseId, RunError> {
        let id = self
            .incense
            .get(slot)
            .copied()
            .flatten()
            .ok_or(RunError::NoIncense)?;
        if !id.usable_out_of_combat() {
            return Err(RunError::Unavailable);
        }
        if !id.def().helps_out_of_combat(self) {
            return Err(RunError::AtFullHp);
        }
        self.incense[slot] = None;
        self.stats.incense_used += 1;
        id.def().take_effect_in_run(self);
        Ok(id)
    }

    pub fn gain_relic(&mut self, relic: RelicId) {
        if self.relics.contains(&relic) {
            return;
        }
        self.relics.push(relic);
        self.stats.relics_found += 1;
        if let Some(crate::relic::Drawback::MaxHp(loss)) = relic.def().drawback() {
            self.lose_max_hp(loss.min(self.max_hp - 1));
        }
        relic.def().on_pickup(self);
    }

    // ---- combat ---------------------------------------------------------

    pub fn start_combat(&mut self, enemies: &[EnemyKind]) -> Result<Combat, RunError> {
        if self.dead {
            return Err(RunError::RunOver);
        }
        if !self.offers.is_empty() {
            return Err(RunError::BoonPending);
        }
        if self.innate_pending > 0 {
            return Err(RunError::InnatePending);
        }
        if self.rewards.is_some() {
            return Err(RunError::RewardsPending);
        }
        let mut combat = Combat::with_character(
            self.seed,
            self.fights,
            &self.deck,
            self.hp,
            self.max_hp,
            enemies,
            &self.relics,
            self.character,
        );
        combat.incense = self.incense;
        self.fights += 1;
        Ok(combat)
    }

    /// Start the fight for the room the player is in: picks the enemy group
    /// from the `Encounters` stream. Returns the combat, the reward table to
    /// use when it ends, and which group was picked.
    pub fn start_room_combat(&mut self) -> Result<(Combat, RoomKind, EncounterId), RunError> {
        let mut rng = self
            .seed
            .stream_n(Stream::Encounters, keys::ROOM_FIGHT + self.fights);
        let floor = self
            .position
            .and_then(|p| self.map.get(p))
            .map_or(usize::MAX, |n| n.floor);
        let (ancient, easy) = (self.ancient, floor < EASY_FLOORS);
        let (kind, encounter) = match self.room {
            Some(Room::Fight) => {
                let group = if easy {
                    EncounterId::roll_easy(ancient, &mut rng)
                } else {
                    EncounterId::roll_normal(ancient, &mut rng)
                };
                (RoomKind::Normal, group)
            }
            Some(Room::Elite) => (RoomKind::Elite, EncounterId::roll_elite(ancient, &mut rng)),
            Some(Room::Boss) => (RoomKind::Boss, self.act_boss()),
            _ => return Err(RunError::WrongRoom),
        };
        let combat = self.start_combat(encounter.enemies())?;
        self.last_enc = Some(encounter);
        Ok((combat, kind, encounter))
    }

    /// The boss that ends this act. It is fixed by the seed and the act, so the map can
    /// show it from the first step.
    pub fn act_boss(&self) -> EncounterId {
        let mut rng = self
            .seed
            .stream_n(Stream::Encounters, keys::ACT_BOSS + self.act);
        EncounterId::roll_boss(self.ancient, &mut rng)
    }

    /// Count what a won fight earns bonuses for: coming out unhurt, winning fast, winning
    /// barely.
    fn note_fight_won(&mut self, kind: RoomKind, hp_before: i32, combat: &Combat) {
        let hp = combat.player.hp;
        if hp >= hp_before {
            match kind {
                RoomKind::Normal => self.stats.clean_fights += 1,
                RoomKind::Elite => self.stats.clean_elites += 1,
                RoomKind::Boss => self.stats.clean_bosses += 1,
            }
        } else if hp > 0 && hp * 100 <= self.max_hp * CLOSE_SHAVE_PERCENT {
            self.stats.close_shaves += 1;
        }
        if combat.turn <= SWIFT_TURNS {
            self.stats.swift_wins += 1;
        }
    }

    /// Pay what the fight's Debt status owes: first out of the fight's gold reward, then
    /// out of the purse (never below 0); the rest is forgiven. Nothing is owed in Quick
    /// Play, where gold is not used. `None` when there was no debt to settle.
    fn settle_debt(&mut self, combat: &Combat, rewards: &mut Rewards) -> Option<DebtPaid> {
        let owed = combat.player.statuses.get(Status::Debt);
        if owed <= 0 || self.mode == RunMode::Quick {
            return None;
        }
        let reward = rewards.gold.unwrap_or(0).max(0);
        let from_reward = owed.min(reward);
        rewards.gold = Some(reward - from_reward).filter(|&g| g > 0);
        let from_purse = (owed - from_reward).min(self.gold.max(0));
        self.gold -= from_purse;
        Some(DebtPaid {
            from_reward,
            from_purse,
            forgiven: owed - from_reward - from_purse,
        })
    }

    /// Carry the result of a finished fight back into the run. A win rolls
    /// rewards for a room of `kind`; a loss ends the run. Returns what was paid of a Debt,
    /// if the fight ended with one.
    pub fn finish_combat(&mut self, combat: &Combat, kind: RoomKind) -> Option<DebtPaid> {
        let mut debt = None;
        // Kills count even if you then fall.
        self.stats.enemies += combat.kills;
        // What was burned, thrown or discarded stays gone.
        let carried = self.incense.iter().flatten().count();
        self.incense = combat.incense;
        let kept = self.incense.iter().flatten().count();
        self.stats.incense_used += carried.saturating_sub(kept) as u32;
        let (best_damage, best_cards) = (combat.best_turn_damage, combat.best_turn_cards);
        self.stats.best_turn_damage = self.stats.best_turn_damage.max(best_damage.max(0) as u32);
        self.stats.best_turn_cards = self.stats.best_turn_cards.max(best_cards);
        let hp_before = self.hp;
        match combat.phase {
            Phase::Won => {
                self.note_fight_won(kind, hp_before, combat);
                match kind {
                    RoomKind::Normal => {}
                    RoomKind::Elite => self.stats.elites += 1,
                    RoomKind::Boss => {
                        self.stats.bosses += 1;
                        if self.stats.bosses >= self.bosses_to_win() {
                            self.won = true;
                        }
                    }
                }
                self.hp = combat.player.hp;
                for relic in self.relics.clone() {
                    relic.def().on_combat_won(self);
                }
                // Rewards use the stream of the fight just finished.
                let fight = self.fights.saturating_sub(1);
                let mut rng = self.seed.stream_n(Stream::Rewards, fight);
                let mut rewards = Rewards::roll(kind, self.character, &self.relics, &mut rng);
                if self.mode == RunMode::Quick {
                    // Gold is not given or used in Quick Play.
                    rewards.gold = None;
                } else if combat.gold_gained > 0 {
                    // Gold earned in the fight joins the fight's own gold on the screen.
                    rewards.gold = Some(rewards.gold.unwrap_or(0) + combat.gold_gained);
                }
                debt = self.settle_debt(combat, &mut rewards);
                // Wide Loom: every so often a second card choice follows the first.
                let every = self
                    .relics
                    .iter()
                    .map(|r| r.def().extra_card_reward_every())
                    .filter(|&n| n > 0)
                    .min();
                if let Some(n) = every
                    && (fight + 1).is_multiple_of(n)
                    && rewards.cards.is_some()
                {
                    let mut rng = self
                        .seed
                        .stream_n(Stream::Rewards, keys::EXTRA_CARD_CHOICE + fight);
                    let odds = CardOdds::for_relics(&self.relics);
                    let pool = roll_cards_boosted(
                        kind,
                        self.character,
                        CARD_CHOICES,
                        odds.rare_boost,
                        &mut rng,
                    );
                    rewards.extra_cards =
                        Some(maybe_upgraded_at(pool, odds.upgraded_percent, &mut rng))
                            .filter(|p| !p.is_empty());
                }
                self.rewards = Some(rewards);
                if kind == RoomKind::Elite {
                    for relic in self.relics.clone() {
                        relic.def().on_elite_won(self);
                    }
                }
                // The run is won with the last boss, and (for now) there is nothing
                // past it to spend rewards on.
                if self.won {
                    self.rewards = None;
                }
                // The fight is over; the room is done even if rewards remain.
                if self.room == Some(Room::Boss) {
                    self.act_complete = true;
                }
                if matches!(
                    self.room,
                    Some(Room::Fight) | Some(Room::Elite) | Some(Room::Boss)
                ) {
                    self.room = None;
                }
            }
            Phase::Lost => {
                self.hp = 0;
                self.dead = true;
            }
            _ => return None,
        }
        let enc = self.last_enc.take();
        // A fight that was not begun from a room can't be played back.
        self.log_complete &= enc.is_some();
        self.log.push(LogEntry::Fight {
            k: kind,
            e: enc,
            a: combat.actions.clone(),
            t: combat.turn,
        });
        let names: Vec<&str> = combat.opened_with.iter().map(|k| k.name()).collect();
        let mut entry = HistoryEntry::new(HistoryKind::Fight, names.join(", "))
            .nums(hp_before as i64, self.hp as i64)
            .note(if combat.phase == Phase::Won {
                "won"
            } else {
                "lost"
            });
        entry.n3 = combat.turn as i64;
        entry.n4 = combat.kills as i64;
        self.log(entry);
        debt
    }

    // ---- rewards --------------------------------------------------------

    pub(crate) fn claim_gold_raw(&mut self) -> Result<(), RunError> {
        let r = self.rewards.as_mut().ok_or(RunError::NothingToClaim)?;
        let gold = r.gold.take().ok_or(RunError::NothingToClaim)?;
        self.gold += gold;
        self.log(HistoryEntry::new(HistoryKind::Gold, "Gold").nums(gold as i64, 0));
        self.tidy_rewards();
        Ok(())
    }

    /// Take the card at `index` from the card choices.
    pub(crate) fn claim_card_raw(&mut self, index: usize) -> Result<(), RunError> {
        let r = self.rewards.as_mut().ok_or(RunError::NothingToClaim)?;
        let choices = r.cards.as_ref().ok_or(RunError::NothingToClaim)?;
        let card = *choices.get(index).ok_or(RunError::BadChoice)?;
        r.next_card_choice();
        self.deck.push(card);
        self.log(
            HistoryEntry::new(HistoryKind::CardTaken, card.def().display_name())
                .nums(card.upgraded as i64, 0),
        );
        self.tidy_rewards();
        Ok(())
    }

    pub(crate) fn skip_cards_raw(&mut self) -> Result<(), RunError> {
        let r = self.rewards.as_mut().ok_or(RunError::NothingToClaim)?;
        if r.cards.is_none() {
            return Err(RunError::NothingToClaim);
        }
        r.next_card_choice();
        self.log(HistoryEntry::new(HistoryKind::CardSkipped, ""));
        self.tidy_rewards();
        Ok(())
    }

    /// The gold a relic (Thrifty Scribe) gives for taking no card from a card choice.
    pub fn gold_for_skipping_cards(&self) -> i32 {
        self.relics
            .iter()
            .map(|r| r.def().gold_for_skipped_card_reward())
            .sum()
    }

    /// Take the gold a relic offers instead of a card from the card choice.
    pub(crate) fn claim_gold_instead_of_card_raw(&mut self) -> Result<(), RunError> {
        let gold = self.gold_for_skipping_cards();
        let r = self.rewards.as_mut().ok_or(RunError::NothingToClaim)?;
        if r.cards.is_none() {
            return Err(RunError::NothingToClaim);
        }
        if gold <= 0 {
            return Err(RunError::BadChoice);
        }
        r.next_card_choice();
        self.gold += gold;
        self.log(HistoryEntry::new(HistoryKind::Gold, "Gold").nums(gold as i64, 0));
        self.tidy_rewards();
        Ok(())
    }

    /// Take the incense a fight dropped. It needs a free slot: with all of them taken, the
    /// reward stays where it is until you have discarded one.
    pub(crate) fn claim_incense_raw(&mut self) -> Result<(), RunError> {
        let r = self.rewards.as_ref().ok_or(RunError::NothingToClaim)?;
        let id = r.incense.ok_or(RunError::NothingToClaim)?;
        self.gain_incense(id)?;
        if let Some(r) = self.rewards.as_mut() {
            r.incense = None;
        }
        self.log(HistoryEntry::new(HistoryKind::IncenseTaken, id.name()));
        self.tidy_rewards();
        Ok(())
    }

    pub(crate) fn claim_relic_raw(&mut self) -> Result<(), RunError> {
        let r = self.rewards.as_mut().ok_or(RunError::NothingToClaim)?;
        let relic = r.relic.take().ok_or(RunError::NothingToClaim)?;
        self.gain_relic(relic);
        self.log(HistoryEntry::new(HistoryKind::RelicTaken, relic.name()));
        self.tidy_rewards();
        Ok(())
    }

    /// Give up whatever is left. This also happens by itself when the player
    /// enters the next room or starts the next act; until then unclaimed
    /// rewards stay available.
    pub(crate) fn leave_rewards_raw(&mut self) {
        self.rewards = None;
    }

    fn tidy_rewards(&mut self) {
        if self.rewards.as_ref().is_some_and(Rewards::is_empty) {
            self.rewards = None;
        }
    }
}

mod log_codec;
pub use log_codec::{
    CodecError, decode as decode_log, encode as encode_log, from_text as log_from_text,
    pack as pack_log, to_text as log_to_text, unpack as unpack_log,
};
mod record;
pub use record::{Act, LogEntry, LogSummary, ReplayError, Replayer, summarize};

#[cfg(test)]
mod codec_tests;
#[cfg(test)]
mod debt_tests;
#[cfg(test)]
mod incense_tests;
#[cfg(test)]
mod relic_tests;
#[cfg(test)]
mod replay_tests;
#[cfg(test)]
mod score_tests;
#[cfg(test)]
mod tests;
