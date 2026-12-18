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
use crate::card::CardRef;
use crate::character::Character;
use crate::combat::{Combat, Phase};
use crate::encounter::EncounterId;
use crate::enemy::EnemyKind;
use crate::event_room::{EventId, EventRoom};
use crate::history::{HistoryEntry, HistoryKind};
use crate::map::{Map, NodeId, NodeKind};
use crate::relic::RelicId;
use crate::rewards::{CARD_CHOICES, Rewards, RoomKind, maybe_upgraded, roll_cards, roll_cards_of};
use crate::score::{BOSSES_TO_WIN, RunRecord, RunStats, ScoreEntry, score};
use crate::seed::{Seed, Stream};
use crate::shop::Shop;

/// Share of max HP restored by resting, in percent.
pub const REST_HEAL_PERCENT: i32 = 30;

/// How full the ancient leaves your health, in percent of max HP: 100 is fully healed.
/// Harder ascensions will lower it (80, 60); nothing does yet.
pub const ANCIENT_HEAL_PERCENT: i32 = 100;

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
}

/// The room the player is currently in, until it is finished.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Room {
    Fight,
    Elite,
    Boss,
    Rest,
    Shop(Shop),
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
    pub act: u32,
    /// Fights started so far; keys each fight's RNG streams.
    pub fights: u32,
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
    /// The player chose to keep going after winning.
    pub endless: bool,
}

impl Run {
    /// A run as the Haunter.
    pub fn new(seed: Seed) -> Run {
        Run::with_character(seed, Character::Haunter)
    }

    pub fn with_character(seed: Seed, character: Character) -> Run {
        let mut run = Run {
            seed,
            character,
            hp: STARTING_HP,
            max_hp: STARTING_HP,
            gold: STARTING_GOLD,
            deck: character
                .starter_deck()
                .into_iter()
                .map(CardRef::from)
                .collect(),
            relics: vec![character.starter_relic()],
            act: 1,
            fights: 0,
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
            endless: false,
        };
        run.begin_act();
        run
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
        self.map = Map::generate(&mut self.seed.stream_n(Stream::Map, self.act));
        self.position = None;
        self.visited.clear();
        self.room = None;
        self.left_room = None;
        self.act_complete = false;
    }

    /// After winning, carry on past the last boss for a higher score.
    pub fn keep_going(&mut self) {
        if self.won {
            self.endless = true;
        }
    }

    /// The run has been won and the player hasn't chosen to go on: it is
    /// time to show the result.
    pub fn is_finished_victory(&self) -> bool {
        self.won && !self.endless && self.act_complete
    }

    /// The whole run as it stands, scored with `secs` seconds on the clock.
    pub fn record(&self, secs: u64) -> RunRecord {
        let score = score(&self.stats, self.won, self.hp, secs);
        RunRecord {
            entry: ScoreEntry {
                seed: self.seed.to_string(),
                won: self.won,
                score: score.total,
                secs,
                bosses: self.stats.bosses,
                rooms: self.stats.rooms,
            },
            score,
            stats: self.stats,
            endless: self.endless,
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
        }
    }

    /// Add an entry to the history, stamped with the act and floor.
    pub(crate) fn log(&mut self, mut entry: HistoryEntry) {
        entry.act = self.act;
        entry.floor = self
            .position
            .map_or(0, |p| self.map.node(p).floor as u32 + 1);
        self.history.push(entry);
    }

    /// Move on to the next act and its ancient.
    pub fn next_act(&mut self) -> Result<(), RunError> {
        if self.dead {
            return Err(RunError::RunOver);
        }
        if !self.offers.is_empty() {
            return Err(RunError::BoonPending);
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
        if self.dead || !self.offers.is_empty() || self.room.is_some() {
            return Vec::new();
        }
        match self.position {
            None => self.map.start_nodes(),
            Some(p) => self.map.node(p).next.clone(),
        }
    }

    /// Step onto a node. Fights are then started with [`Run::start_combat`].
    pub fn enter_node(&mut self, id: NodeId) -> Result<NodeKind, RunError> {
        if self.dead {
            return Err(RunError::RunOver);
        }
        if !self.offers.is_empty() {
            return Err(RunError::BoonPending);
        }
        if self.room.is_some() {
            return Err(RunError::RoomPending);
        }
        if !self.available_nodes().contains(&id) {
            return Err(RunError::NotAvailable);
        }
        // Heading on forfeits anything left unclaimed, and the way back.
        self.rewards = None;
        self.left_room = None;
        let kind = self.map.node(id).kind;
        self.position = Some(id);
        self.visited.push(id);
        self.stats.rooms += 1;
        self.log(HistoryEntry::new(HistoryKind::Room, kind.name()));
        self.room = Some(match kind {
            NodeKind::Fight => Room::Fight,
            NodeKind::Elite => Room::Elite,
            NodeKind::Boss => Room::Boss,
            NodeKind::Rest => Room::Rest,
            NodeKind::Shop => {
                let mut rng = self
                    .seed
                    .stream_n(Stream::Shop, self.act * 1000 + id as u32);
                Room::Shop(Shop::roll(
                    self.character,
                    &self.relics,
                    self.removals,
                    &mut rng,
                ))
            }
            NodeKind::Event => {
                let mut rng = self
                    .seed
                    .stream_n(Stream::Events, 10_000 + self.act * 1000 + id as u32);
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
    pub fn leave_room(&mut self) -> Result<(), RunError> {
        match self.room {
            Some(Room::Rest) | Some(Room::Shop(_)) => {
                self.left_room = self.room.take();
                Ok(())
            }
            _ => Err(RunError::WrongRoom),
        }
    }

    /// Walk back into the rest site or shop that was just left, as it was.
    pub fn return_to_room(&mut self) -> Result<(), RunError> {
        if self.dead {
            return Err(RunError::RunOver);
        }
        if !self.offers.is_empty() {
            return Err(RunError::BoonPending);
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
    pub fn rest_heal(&mut self) -> Result<i32, RunError> {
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
        Ok(healed)
    }

    /// Instead of healing, remove the card at `deck_index` from the deck.
    pub fn rest_remove(&mut self, deck_index: usize) -> Result<CardRef, RunError> {
        if self.room != Some(Room::Rest) {
            return Err(RunError::WrongRoom);
        }
        let card = self.deck.get(deck_index).ok_or(RunError::BadChoice)?;
        if !card.removable() {
            return Err(RunError::Eternal);
        }
        self.room = None;
        let card = self.deck.remove(deck_index);
        self.log(
            HistoryEntry::new(HistoryKind::CardRemoved, card.def().display_name()).note("rest"),
        );
        Ok(card)
    }

    /// Instead of healing, upgrade the card at `deck_index`. Each card can be
    /// upgraded once.
    pub fn rest_upgrade(&mut self, deck_index: usize) -> Result<CardRef, RunError> {
        if self.room != Some(Room::Rest) {
            return Err(RunError::WrongRoom);
        }
        let card = self.deck.get_mut(deck_index).ok_or(RunError::BadChoice)?;
        if !card.upgradable() {
            return Err(RunError::AlreadyUpgraded);
        }
        card.upgraded = true;
        let upgraded = *card;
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

    pub fn buy_card(&mut self, index: usize) -> Result<(), RunError> {
        let gold = self.gold;
        let item = self
            .shop_mut()?
            .cards
            .get_mut(index)
            .ok_or(RunError::BadChoice)?;
        if item.sold {
            return Err(RunError::AlreadySold);
        }
        if item.price > gold {
            return Err(RunError::NotEnoughGold);
        }
        item.sold = true;
        let (card, price) = (item.item, item.price);
        self.gold -= price;
        self.stats.spent += price as u32;
        self.deck.push(card);
        self.log(
            HistoryEntry::new(HistoryKind::CardBought, card.def().display_name())
                .nums(price as i64, card.upgraded as i64),
        );
        Ok(())
    }

    pub fn buy_relic(&mut self, index: usize) -> Result<(), RunError> {
        let gold = self.gold;
        let item = self
            .shop_mut()?
            .relics
            .get_mut(index)
            .ok_or(RunError::BadChoice)?;
        if item.sold {
            return Err(RunError::AlreadySold);
        }
        if item.price > gold {
            return Err(RunError::NotEnoughGold);
        }
        item.sold = true;
        let (relic, price) = (item.item, item.price);
        self.gold -= price;
        self.stats.spent += price as u32;
        self.gain_relic(relic);
        self.log(HistoryEntry::new(HistoryKind::RelicBought, relic.name()).nums(price as i64, 0));
        Ok(())
    }

    /// Pay to remove the card at `deck_index`. Once per shop; the price rises
    /// each time it is bought during the run.
    pub fn buy_removal(&mut self, deck_index: usize) -> Result<CardRef, RunError> {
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
        let card = self.deck.remove(deck_index);
        self.log(
            HistoryEntry::new(HistoryKind::CardRemoved, card.def().display_name())
                .nums(price as i64, 0)
                .note("shop"),
        );
        Ok(card)
    }

    // ---- ancients -------------------------------------------------------

    pub fn choose_boon(&mut self, index: usize) -> Result<(), RunError> {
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
                let mut rng = self.seed.stream_n(Stream::Events, 100 + self.act);
                let cards = match rarity {
                    Some(r) => roll_cards_of(r, self.character, CARD_CHOICES, &mut rng),
                    None => roll_cards(RoomKind::Normal, self.character, CARD_CHOICES, &mut rng),
                };
                self.rewards = Some(Rewards {
                    gold: None,
                    cards: Some(maybe_upgraded(cards, &mut rng)),
                    relic: None,
                    boss_relics: None,
                });
            }
        }
    }

    pub(crate) fn gain_max_hp(&mut self, n: i32) {
        self.max_hp += n;
        self.hp += n;
    }

    pub(crate) fn lose_max_hp(&mut self, n: i32) {
        self.max_hp -= n;
        self.hp = self.hp.min(self.max_hp);
    }

    pub fn gain_relic(&mut self, relic: RelicId) {
        if self.relics.contains(&relic) {
            return;
        }
        self.relics.push(relic);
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
        if self.rewards.is_some() {
            return Err(RunError::RewardsPending);
        }
        let combat = Combat::with_base_energy(
            self.seed,
            self.fights,
            &self.deck,
            self.hp,
            self.max_hp,
            enemies,
            &self.relics,
            self.character.base_energy(),
        );
        self.fights += 1;
        Ok(combat)
    }

    /// Start the fight for the room the player is in: picks the enemy group
    /// from the `Encounters` stream. Returns the combat, the reward table to
    /// use when it ends, and which group was picked.
    pub fn start_room_combat(&mut self) -> Result<(Combat, RoomKind, EncounterId), RunError> {
        let mut rng = self.seed.stream_n(Stream::Encounters, 10_000 + self.fights);
        let (kind, encounter) = match self.room {
            Some(Room::Fight) => (
                RoomKind::Normal,
                EncounterId::roll_normal(self.ancient, &mut rng),
            ),
            Some(Room::Elite) => (
                RoomKind::Elite,
                EncounterId::roll_elite(self.ancient, &mut rng),
            ),
            Some(Room::Boss) => (
                RoomKind::Boss,
                EncounterId::roll_boss(self.ancient, &mut rng),
            ),
            _ => return Err(RunError::WrongRoom),
        };
        let combat = self.start_combat(encounter.enemies())?;
        Ok((combat, kind, encounter))
    }

    /// Carry the result of a finished fight back into the run. A win rolls
    /// rewards for a room of `kind`; a loss ends the run.
    pub fn finish_combat(&mut self, combat: &Combat, kind: RoomKind) {
        // Kills count even if you then fall.
        self.stats.enemies += combat.kills;
        let hp_before = self.hp;
        match combat.phase {
            Phase::Won => {
                match kind {
                    RoomKind::Normal => {}
                    RoomKind::Elite => self.stats.elites += 1,
                    RoomKind::Boss => {
                        self.stats.bosses += 1;
                        if self.stats.bosses >= BOSSES_TO_WIN {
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
                self.rewards = Some(Rewards::roll(kind, self.character, &self.relics, &mut rng));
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
            _ => return,
        }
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
    }

    // ---- rewards --------------------------------------------------------

    pub fn claim_gold(&mut self) -> Result<(), RunError> {
        let r = self.rewards.as_mut().ok_or(RunError::NothingToClaim)?;
        let gold = r.gold.take().ok_or(RunError::NothingToClaim)?;
        self.gold += gold;
        self.log(HistoryEntry::new(HistoryKind::Gold, "Gold").nums(gold as i64, 0));
        self.tidy_rewards();
        Ok(())
    }

    /// Take the card at `index` from the card choices.
    pub fn claim_card(&mut self, index: usize) -> Result<(), RunError> {
        let r = self.rewards.as_mut().ok_or(RunError::NothingToClaim)?;
        let choices = r.cards.as_ref().ok_or(RunError::NothingToClaim)?;
        let card = *choices.get(index).ok_or(RunError::BadChoice)?;
        r.cards = None;
        self.deck.push(card);
        self.log(
            HistoryEntry::new(HistoryKind::CardTaken, card.def().display_name())
                .nums(card.upgraded as i64, 0),
        );
        self.tidy_rewards();
        Ok(())
    }

    pub fn skip_cards(&mut self) -> Result<(), RunError> {
        let r = self.rewards.as_mut().ok_or(RunError::NothingToClaim)?;
        r.cards.take().ok_or(RunError::NothingToClaim)?;
        self.log(HistoryEntry::new(HistoryKind::CardSkipped, ""));
        self.tidy_rewards();
        Ok(())
    }

    /// Take boss relic `index`; the other choices are lost.
    pub fn claim_boss_relic(&mut self, index: usize) -> Result<(), RunError> {
        let r = self.rewards.as_mut().ok_or(RunError::NothingToClaim)?;
        let choices = r.boss_relics.as_ref().ok_or(RunError::NothingToClaim)?;
        let relic = *choices.get(index).ok_or(RunError::BadChoice)?;
        r.boss_relics = None;
        self.gain_relic(relic);
        self.log(HistoryEntry::new(HistoryKind::RelicTaken, relic.name()));
        self.tidy_rewards();
        Ok(())
    }

    pub fn claim_relic(&mut self) -> Result<(), RunError> {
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
    pub fn leave_rewards(&mut self) {
        self.rewards = None;
    }

    fn tidy_rewards(&mut self) {
        if self.rewards.as_ref().is_some_and(Rewards::is_empty) {
            self.rewards = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::card::CardId;
    use crate::combat::Action;

    fn seed(n: u64) -> Seed {
        Seed::from_bits(n)
    }

    fn run() -> Run {
        Run::new("K7QM-X2PA".parse().unwrap())
    }

    /// A run past its ancient, ready to fight.
    fn ready() -> Run {
        let mut r = run();
        r.offers.clear();
        r
    }

    fn offer_of(run: &mut Run, boon: Boon) {
        run.offers = vec![boon];
    }

    fn won_fight(r: &mut Run, kind: RoomKind) {
        let mut c = r.start_combat(&[EnemyKind::MireLeech]).unwrap();
        c.phase = Phase::Won;
        r.finish_combat(&c, kind);
    }

    // ---- characters ------------------------------------------------------------

    #[test]
    fn a_keeper_run_starts_with_his_deck_relic_and_energy() {
        let mut r = Run::with_character(seed(1), Character::Keeper);
        r.offers.clear();
        let ids: Vec<CardId> = r.deck.iter().map(|c| c.id).collect();
        assert_eq!(ids, Character::Keeper.starter_deck());
        assert_eq!(r.relics, vec![RelicId::KeepersLantern]);
        let c = r.start_combat(&[EnemyKind::MireLeech]).unwrap();
        assert_eq!((c.base_energy, c.player.energy), (2, 2));
    }

    #[test]
    fn the_haunter_run_is_unchanged() {
        let r = Run::new(seed(1));
        assert_eq!(r.character, Character::Haunter);
        assert_eq!(r.relics, vec![RelicId::PaleWick]);
    }

    #[test]
    fn a_keeper_is_never_offered_the_haunters_cards() {
        for n in 0..40 {
            let r = Run::with_character(seed(n), Character::Keeper);
            for boon in &r.offers {
                if let Gain::GainCard(c) = boon.gain {
                    assert_ne!(c.character(), Some(Character::Haunter));
                }
            }
        }
        let rewards = Rewards::roll(
            RoomKind::Normal,
            Character::Keeper,
            &[],
            &mut Seed::from_bits(3).stream(Stream::Rewards),
        );
        let cards = rewards.cards.unwrap();
        assert!(
            cards
                .iter()
                .all(|c| c.id.character() == Some(Character::Keeper))
        );
        let shop = Shop::roll(
            Character::Keeper,
            &[],
            0,
            &mut Seed::from_bits(3).stream(Stream::Rewards),
        );
        assert_eq!(shop.cards.len(), 5);
        assert!(
            shop.cards
                .iter()
                .all(|c| c.item.id.character() == Some(Character::Keeper))
        );
    }

    #[test]
    fn new_run_starts_with_pale_wick_and_starter_deck() {
        let r = run();
        assert_eq!(r.relics, vec![RelicId::PaleWick]);
        assert_eq!(r.deck.len(), 12);
        assert_eq!((r.hp, r.max_hp), (STARTING_HP, STARTING_HP));
        assert_eq!(r.gold, STARTING_GOLD);
        assert_eq!(r.act, 1);
        assert!(r.rewards.is_none());
    }

    #[test]
    fn ancients_follow_the_acts_in_a_fixed_order() {
        let mut r = run();
        let mut seen = vec![r.ancient];
        for _ in 0..2 {
            r.offers.clear();
            r.act_complete = true;
            r.next_act().unwrap();
            seen.push(r.ancient);
        }
        assert_eq!(seen, Ancient::ALL.to_vec());
        let first = Ancient::ALL[0];
        r.offers.clear();
        r.act_complete = true;
        r.next_act().unwrap();
        assert_eq!(r.ancient, first);
    }

    #[test]
    fn choosing_clears_offers_and_cannot_repeat() {
        let mut r = run();
        r.choose_boon(0).unwrap();
        assert!(r.offers.is_empty());
        assert_eq!(r.choose_boon(0), Err(RunError::NoBoonPending));
    }

    #[test]
    fn bad_choice_is_rejected_and_keeps_offers() {
        let mut r = run();
        let n = r.offers.len();
        assert_eq!(n, 3);
        assert_eq!(r.choose_boon(9), Err(RunError::BadChoice));
        assert_eq!(r.offers.len(), n);
    }

    #[test]
    fn cannot_fight_or_advance_until_a_boon_is_chosen() {
        let mut r = run();
        assert!(matches!(
            r.start_combat(&[EnemyKind::MireLeech]),
            Err(RunError::BoonPending)
        ));
        assert_eq!(r.next_act(), Err(RunError::BoonPending));
        // A gift that doesn't open a card choice.
        offer_of(&mut r, Boon::gift(Gain::Gold(50)));
        r.choose_boon(0).unwrap();
        assert!(r.start_combat(&[EnemyKind::MireLeech]).is_ok());
    }

    #[test]
    fn relic_boon_adds_relic() {
        let mut r = run();
        offer_of(&mut r, Boon::gift(Gain::Relic(RelicId::AdderFang)));
        r.choose_boon(0).unwrap();
        assert!(r.relics.contains(&RelicId::AdderFang));
    }

    #[test]
    fn heartwood_raises_max_hp_on_pickup() {
        let mut r = run();
        offer_of(&mut r, Boon::gift(Gain::Relic(RelicId::Heartwood)));
        r.choose_boon(0).unwrap();
        assert_eq!((r.hp, r.max_hp), (STARTING_HP + 7, STARTING_HP + 7));
    }

    #[test]
    fn a_relic_for_hp_costs_a_percentage_of_current_hp_only() {
        let mut r = run();
        offer_of(
            &mut r,
            Boon::bargain(Gain::Relic(RelicId::RustedSpur), Cost::HpPercent(15)),
        );
        r.choose_boon(0).unwrap();
        assert!(r.relics.contains(&RelicId::RustedSpur));
        assert_eq!(r.hp, STARTING_HP - 10);
        assert_eq!(r.max_hp, STARTING_HP, "max HP is untouched");
    }

    #[test]
    fn the_hp_cost_scales_with_max_hp_and_never_kills() {
        let mut r = run();
        r.max_hp = 200;
        r.hp = 200;
        offer_of(&mut r, Boon::bargain(Gain::Gold(1), Cost::HpPercent(15)));
        r.choose_boon(0).unwrap();
        assert_eq!(r.hp, 170, "15% of 200");

        // Even a forced cost leaves one HP.
        r.hp = 5;
        offer_of(&mut r, Boon::bargain(Gain::Gold(1), Cost::HpPercent(15)));
        r.choose_boon(0).unwrap();
        assert_eq!(r.hp, 1);
    }

    #[test]
    fn max_hp_costs_lower_both_max_and_current_hp() {
        let mut r = run();
        offer_of(
            &mut r,
            Boon::bargain(Gain::Gold(160), Cost::MaxHpPercent(10)),
        );
        r.choose_boon(0).unwrap();
        assert_eq!(r.gold, STARTING_GOLD + 160);
        assert_eq!((r.hp, r.max_hp), (STARTING_HP - 7, STARTING_HP - 7));
    }

    #[test]
    fn a_gold_cost_is_paid() {
        let mut r = run();
        offer_of(
            &mut r,
            Boon::bargain(Gain::GainCard(CardId::Gale), Cost::Gold(75)),
        );
        r.choose_boon(0).unwrap();
        assert_eq!(r.gold, STARTING_GOLD - 75);
        assert!(r.deck.contains(&CardRef::new(CardId::Gale)));
    }

    #[test]
    fn a_card_choice_opens_as_rewards() {
        let mut r = run();
        offer_of(&mut r, Boon::gift(Gain::CardChoice(None)));
        let deck = r.deck.len();
        r.choose_boon(0).unwrap();
        assert!(r.offers.is_empty());
        let rw = r.rewards.clone().expect("a card choice is on offer");
        assert_eq!((rw.gold, rw.relic), (None, None));
        let cards = rw.cards.expect("cards");
        assert_eq!(cards.len(), CARD_CHOICES);
        assert!(cards.iter().all(|c| CardId::REWARD_POOL.contains(&c.id)));
        // It is claimed like any card reward.
        r.claim_card(1).unwrap();
        assert_eq!(r.deck.len(), deck + 1);
        assert_eq!(*r.deck.last().unwrap(), cards[1]);
        assert!(r.rewards.is_none());
    }

    #[test]
    fn a_rare_card_choice_offers_only_rares_and_still_costs_gold() {
        use crate::card::CardRarity;
        let mut r = run();
        offer_of(
            &mut r,
            Boon::bargain(Gain::CardChoice(Some(CardRarity::Rare)), Cost::Gold(75)),
        );
        r.choose_boon(0).unwrap();
        assert_eq!(r.gold, STARTING_GOLD - 75);
        let cards = r.rewards.unwrap().cards.unwrap();
        assert_eq!(cards.len(), 3);
        assert!(
            cards.iter().all(|c| c.id.rarity() == CardRarity::Rare),
            "{cards:?}"
        );
    }

    #[test]
    fn the_card_choice_is_the_same_for_the_same_seed() {
        let pick = || {
            let mut r = run();
            offer_of(&mut r, Boon::gift(Gain::CardChoice(None)));
            r.choose_boon(0).unwrap();
            r.rewards.unwrap().cards.unwrap()
        };
        assert_eq!(pick(), pick());
    }

    #[test]
    fn card_choice_rewards_can_be_left_and_come_back() {
        let mut r = run();
        offer_of(&mut r, Boon::gift(Gain::CardChoice(None)));
        r.choose_boon(0).unwrap();
        // Heading on forfeits it, like any reward.
        let node = r.available_nodes()[0];
        r.enter_node(node).unwrap();
        assert!(r.rewards.is_none());
    }

    #[test]
    fn gold_and_max_hp_percent_gifts() {
        let mut r = run();
        offer_of(&mut r, Boon::gift(Gain::Gold(50)));
        r.choose_boon(0).unwrap();
        assert_eq!(r.gold, STARTING_GOLD + 50);

        offer_of(&mut r, Boon::gift(Gain::MaxHpPercent(10)));
        r.choose_boon(0).unwrap();
        assert_eq!((r.hp, r.max_hp), (STARTING_HP + 7, STARTING_HP + 7));
    }

    #[test]
    fn finishing_an_act_heals_you_fully_before_the_ancient() {
        let mut r = run();
        r.offers.clear();
        r.act_complete = true;
        r.hp = 10;
        r.next_act().unwrap();
        assert_eq!(r.hp, r.max_hp);
        assert!(!r.offers.is_empty());
    }

    #[test]
    fn the_chalice_of_rot_does_not_stop_the_act_heal() {
        let mut r = run();
        r.offers.clear();
        r.act_complete = true;
        r.relics.push(RelicId::ChaliceOfRot);
        r.hp = 10;
        r.next_act().unwrap();
        assert_eq!(r.hp, r.max_hp);
    }

    #[test]
    fn the_ancient_heals_you_when_you_arrive() {
        let mut r = Run::new(seed(1));
        r.offers.clear();
        r.hp = 10;
        r.act_complete = true;
        r.next_act().unwrap();
        assert_eq!(r.hp, r.max_hp, "healed to full by default");
        assert_eq!(r.ancient_heal_percent(), 100);
    }

    #[test]
    fn healing_up_to_a_percent_rounds_up_and_never_lowers_hp() {
        let mut r = Run::new(seed(1));
        r.max_hp = 70;
        r.hp = 10;
        r.heal_up_to_percent(60);
        assert_eq!(r.hp, 42);
        r.heal_up_to_percent(80);
        assert_eq!(r.hp, 56);
        r.heal_up_to_percent(60);
        assert_eq!(r.hp, 56, "a lower mark doesn't hurt");
        r.heal_up_to_percent(100);
        assert_eq!(r.hp, 70);
        r.hp = 3;
        r.heal_up_to_percent(1);
        assert_eq!(r.hp, 3);
    }

    #[test]
    fn heal_and_deck_gifts() {
        let mut r = run();
        r.hp = 10;
        offer_of(&mut r, Boon::gift(Gain::HealFull));
        r.choose_boon(0).unwrap();
        assert_eq!(r.hp, r.max_hp);

        offer_of(
            &mut r,
            Boon::gift(Gain::RemoveCards {
                card: CardId::Cut,
                count: 2,
            }),
        );
        r.choose_boon(0).unwrap();
        assert_eq!(r.deck.iter().filter(|c| c.id == CardId::Cut).count(), 3);

        offer_of(&mut r, Boon::gift(Gain::GainCard(CardId::Gale)));
        r.choose_boon(0).unwrap();
        assert!(r.deck.contains(&CardRef::new(CardId::Gale)));
        assert_eq!(r.deck.len(), 11);
    }

    #[test]
    fn every_boon_in_every_pool_can_be_taken_without_panicking() {
        use crate::ancient::Tier;
        for a in Ancient::ALL {
            for tier in [Tier::Gift, Tier::Bargain] {
                for mut boon in a.pool(tier) {
                    if boon.gain == Gain::RandomRelic {
                        boon.gain = Gain::Relic(RelicId::MarrowBead);
                    }
                    let mut r = run();
                    r.hp = r.max_hp - 5;
                    offer_of(&mut r, boon);
                    r.choose_boon(0).unwrap();
                    assert!(r.hp >= 1 && r.max_hp >= 10 && r.gold >= 0, "{boon:?}");
                }
            }
        }
    }

    fn fight_with(relics: &[RelicId]) -> Combat {
        let mut r = ready();
        for &x in relics {
            r.gain_relic(x);
        }
        r.start_combat(&[EnemyKind::MireLeech]).unwrap()
    }

    #[test]
    fn pale_wick_draws_extra_on_first_turn_only() {
        let mut c = fight_with(&[]);
        assert_eq!(c.hand.len(), 7);
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.hand.len(), 5);
    }

    #[test]
    fn rusted_spur_gives_strength_at_combat_start() {
        let c = fight_with(&[RelicId::RustedSpur]);
        assert_eq!(c.player.statuses.get(crate::status::Status::Strength), 1);
    }

    #[test]
    fn mourning_veil_gives_block_every_turn() {
        let mut c = fight_with(&[RelicId::MourningVeil]);
        assert_eq!(c.player.block, 2);
        c.enemies[0].intent = crate::enemy::EnemyMove::LeechBite;
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.player.block, 2);
    }

    #[test]
    fn adder_fang_adds_a_poison() {
        let mut c = fight_with(&[RelicId::AdderFang]);
        c.hand = vec![crate::card::Card {
            uid: 900,
            id: CardId::VenomKiss,
            upgraded: false,
        }];
        c.apply(Action::PlayCard {
            hand_index: 0,
            target: Some(0),
        })
        .unwrap();
        assert_eq!(c.enemies[0].statuses.get(crate::status::Status::Poison), 6);
    }

    #[test]
    fn the_newer_relics_do_their_one_thing() {
        // Tin Candle: Block on the first turn only.
        let mut c = fight_with(&[RelicId::TinCandle]);
        assert_eq!(c.player.block, 8);
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.player.block, 0, "not on turn 2");

        // Opening Spark: one more Energy on turn 1 only.
        let c = fight_with(&[RelicId::OpeningSpark]);
        assert_eq!(c.player.energy, 4);
        let mut c = c;
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.player.energy, 3);

        // Wayfarer's Whistle: a sixth card.
        let plain = fight_with(&[]).hand.len();
        let c = fight_with(&[RelicId::WayfarersWhistle]);
        assert_eq!(c.hand.len(), plain + 1);

        // Grave Salt: Block when an enemy dies.
        let mut c = fight_with(&[RelicId::GraveSalt]);
        c.enemies[0].hp = 1;
        c.hand = vec![crate::card::Card {
            uid: 900,
            id: CardId::Cut,
            upgraded: false,
        }];
        c.apply(Action::PlayCard {
            hand_index: 0,
            target: Some(0),
        })
        .unwrap();
        assert_eq!(c.player.block, 4);
    }

    #[test]
    fn gilded_tooth_and_tithe_chest_pay_out_on_pickup() {
        let mut r = ready();
        let gold = r.gold;
        r.gain_relic(RelicId::GildedTooth);
        assert_eq!(r.gold, gold + 80);
        let (gold, max) = (r.gold, r.max_hp);
        r.gain_relic(RelicId::TitheChest);
        assert_eq!(r.gold, gold + 250);
        assert_eq!(r.max_hp, max - 10);
    }

    #[test]
    fn marrow_bead_heals_after_a_win_not_past_max() {
        let mut r = ready();
        r.gain_relic(RelicId::MarrowBead);
        let mut c = r.start_combat(&[EnemyKind::MireLeech]).unwrap();
        c.player.hp = 50;
        c.phase = Phase::Won;
        r.finish_combat(&c, RoomKind::Normal);
        assert_eq!(r.hp, 54);
        c.player.hp = 69;
        r.finish_combat(&c, RoomKind::Normal);
        assert_eq!(r.hp, 70);
    }

    #[test]
    fn losing_ends_the_run_with_no_rewards() {
        let mut r = ready();
        let mut c = r.start_combat(&[EnemyKind::MireLeech]).unwrap();
        c.phase = Phase::Lost;
        r.finish_combat(&c, RoomKind::Normal);
        assert!(r.dead);
        assert!(r.rewards.is_none());
        assert!(matches!(
            r.start_combat(&[EnemyKind::MireLeech]),
            Err(RunError::RunOver)
        ));
    }

    #[test]
    fn each_fight_uses_a_new_rng_sequence() {
        let mut r = ready();
        let a = r.start_combat(&[EnemyKind::MireLeech]).unwrap();
        let b = r.start_combat(&[EnemyKind::MireLeech]).unwrap();
        assert_ne!(a.hand, b.hand);
        assert_eq!(r.fights, 2);
    }

    #[test]
    fn same_seed_same_run() {
        let mut a = run();
        let mut b = run();
        a.choose_boon(0).unwrap();
        b.choose_boon(0).unwrap();
        assert_eq!(a.relics, b.relics);
        assert_eq!(a.deck, b.deck);
        assert_eq!((a.hp, a.max_hp, a.gold), (b.hp, b.max_hp, b.gold));
        let ca = a.start_combat(&[EnemyKind::RotHound]).unwrap();
        let cb = b.start_combat(&[EnemyKind::RotHound]).unwrap();
        assert_eq!(ca.hand, cb.hand);
    }

    // ---- rewards --------------------------------------------------------

    #[test]
    fn winning_a_normal_fight_offers_gold_and_cards_only() {
        let mut r = ready();
        won_fight(&mut r, RoomKind::Normal);
        let rw = r.rewards.as_ref().unwrap();
        assert!(rw.gold.is_some());
        assert_eq!(rw.cards.as_ref().unwrap().len(), 3);
        assert_eq!(rw.relic, None);
    }

    #[test]
    fn winning_an_elite_also_offers_a_relic() {
        let mut r = ready();
        won_fight(&mut r, RoomKind::Elite);
        let rw = r.rewards.as_ref().unwrap();
        assert!(rw.relic.is_some());
        assert!(!r.relics.contains(&rw.relic.unwrap()));
    }

    #[test]
    fn rewards_are_deterministic_per_seed_and_fight() {
        let mut a = ready();
        let mut b = ready();
        won_fight(&mut a, RoomKind::Elite);
        won_fight(&mut b, RoomKind::Elite);
        assert_eq!(a.rewards, b.rewards);
    }

    #[test]
    fn different_fights_roll_different_rewards() {
        let mut r = ready();
        let mut seen = std::collections::HashSet::new();
        for _ in 0..12 {
            won_fight(&mut r, RoomKind::Normal);
            let rw = r.rewards.take().unwrap();
            seen.insert((rw.gold, rw.cards));
        }
        assert!(seen.len() > 1);
    }

    #[test]
    fn claiming_gold_and_a_card() {
        let mut r = ready();
        won_fight(&mut r, RoomKind::Normal);
        let gold = r.rewards.as_ref().unwrap().gold.unwrap();
        let card = r.rewards.as_ref().unwrap().cards.as_ref().unwrap()[1];

        r.claim_gold().unwrap();
        assert_eq!(r.gold, STARTING_GOLD + gold);
        assert_eq!(r.claim_gold(), Err(RunError::NothingToClaim));

        r.claim_card(1).unwrap();
        assert_eq!(r.deck.len(), 13);
        assert_eq!(*r.deck.last().unwrap(), card);
        // Everything claimed: the reward screen is done.
        assert!(r.rewards.is_none());
    }

    #[test]
    fn only_one_card_can_be_taken() {
        let mut r = ready();
        won_fight(&mut r, RoomKind::Normal);
        r.claim_card(0).unwrap();
        assert_eq!(r.claim_card(1), Err(RunError::NothingToClaim));
        assert_eq!(r.deck.len(), 13);
    }

    #[test]
    fn bad_card_index_keeps_choices() {
        let mut r = ready();
        won_fight(&mut r, RoomKind::Normal);
        assert_eq!(r.claim_card(3), Err(RunError::BadChoice));
        assert!(r.rewards.as_ref().unwrap().cards.is_some());
    }

    #[test]
    fn skipping_cards_leaves_the_deck_alone() {
        let mut r = ready();
        won_fight(&mut r, RoomKind::Normal);
        r.skip_cards().unwrap();
        assert_eq!(r.deck.len(), 12);
        assert!(r.rewards.as_ref().unwrap().gold.is_some());
        assert_eq!(r.skip_cards(), Err(RunError::NothingToClaim));
    }

    #[test]
    fn claiming_the_elite_relic() {
        let mut r = ready();
        won_fight(&mut r, RoomKind::Elite);
        let relic = r.rewards.as_ref().unwrap().relic.unwrap();
        r.claim_relic().unwrap();
        assert!(r.relics.contains(&relic));
        assert_eq!(r.claim_relic(), Err(RunError::NothingToClaim));
    }

    #[test]
    fn normal_fights_have_no_relic_to_claim() {
        let mut r = ready();
        won_fight(&mut r, RoomKind::Normal);
        assert_eq!(r.claim_relic(), Err(RunError::NothingToClaim));
    }

    #[test]
    fn claim_without_rewards_fails() {
        let mut r = ready();
        assert_eq!(r.claim_gold(), Err(RunError::NothingToClaim));
        assert_eq!(r.claim_card(0), Err(RunError::NothingToClaim));
        assert_eq!(r.skip_cards(), Err(RunError::NothingToClaim));
        assert_eq!(r.claim_relic(), Err(RunError::NothingToClaim));
    }

    #[test]
    fn cannot_fight_with_unclaimed_rewards_until_you_leave() {
        let mut r = ready();
        won_fight(&mut r, RoomKind::Normal);
        assert!(matches!(
            r.start_combat(&[EnemyKind::MireLeech]),
            Err(RunError::RewardsPending)
        ));
        r.leave_rewards();
        assert!(r.start_combat(&[EnemyKind::MireLeech]).is_ok());
    }

    #[test]
    fn leaving_forfeits_the_rest() {
        let mut r = ready();
        won_fight(&mut r, RoomKind::Normal);
        r.leave_rewards();
        assert_eq!(r.gold, STARTING_GOLD);
        assert_eq!(r.deck.len(), 12);
    }

    // ---- map, rooms, rest, shop ----------------------------------------

    /// A ready run standing just below a node of `kind`, and that node.
    fn run_before(kind: NodeKind) -> (Run, NodeId) {
        for n in 0..500u64 {
            let mut r = Run::new(seed(n));
            r.offers.clear();
            let Some(t) = r.map.nodes.iter().position(|x| x.kind == kind) else {
                continue;
            };
            let Some(p) = r.map.nodes.iter().position(|x| x.next.contains(&t)) else {
                continue;
            };
            r.position = Some(p);
            return (r, t);
        }
        panic!("no map with a {kind:?} node");
    }

    #[test]
    fn map_nodes_unavailable_until_the_boon_is_chosen() {
        let mut r = run();
        assert!(r.available_nodes().is_empty());
        assert_eq!(r.enter_node(0), Err(RunError::BoonPending));
        r.choose_boon(0).unwrap();
        assert_eq!(r.available_nodes(), r.map.start_nodes());
    }

    #[test]
    fn entering_a_node_opens_its_room() {
        let mut r = ready();
        let start = r.map.start_nodes()[0];
        assert_eq!(r.enter_node(start), Ok(NodeKind::Fight));
        assert_eq!(r.position, Some(start));
        assert_eq!(r.room, Some(Room::Fight));
        assert!(r.available_nodes().is_empty());
        let other = r.map.start_nodes()[1];
        assert_eq!(r.enter_node(other), Err(RunError::RoomPending));
    }

    #[test]
    fn cannot_skip_ahead_on_the_map() {
        let mut r = ready();
        let far = r.map.floor_nodes(3)[0];
        assert_eq!(r.enter_node(far), Err(RunError::NotAvailable));
        assert_eq!(r.position, None);
    }

    fn win_at(r: &mut Run, node: NodeId, kind: RoomKind) {
        r.enter_node(node).unwrap();
        let mut c = r.start_combat(&[EnemyKind::MireLeech]).unwrap();
        c.phase = Phase::Won;
        r.finish_combat(&c, kind);
    }

    #[test]
    fn winning_ends_the_fight_room_and_opens_the_map_but_keeps_rewards() {
        let mut r = ready();
        let start = r.map.start_nodes()[0];
        win_at(&mut r, start, RoomKind::Normal);
        assert_eq!(r.room, None);
        assert!(r.rewards.is_some());
        assert_eq!(r.available_nodes(), r.map.node(start).next);
    }

    #[test]
    fn rewards_can_still_be_claimed_after_skipping_ahead_on_the_map_screen() {
        // "Skipping" is only a UI view change: nothing is forfeited until the
        // next room is entered, so claiming still works afterwards.
        let mut r = ready();
        let start = r.map.start_nodes()[0];
        win_at(&mut r, start, RoomKind::Normal);
        let _ = r.available_nodes();
        r.claim_gold().unwrap();
        r.claim_card(0).unwrap();
        assert!(r.rewards.is_none());
        assert_eq!(r.deck.len(), 13);
    }

    #[test]
    fn entering_the_next_room_forfeits_unclaimed_rewards() {
        let mut r = ready();
        let start = r.map.start_nodes()[0];
        win_at(&mut r, start, RoomKind::Normal);
        let next = r.map.node(start).next[0];
        r.enter_node(next).unwrap();
        assert!(r.rewards.is_none());
        assert_eq!(r.gold, STARTING_GOLD);
        assert_eq!(r.claim_gold(), Err(RunError::NothingToClaim));
    }

    #[test]
    fn a_bad_move_does_not_forfeit_rewards() {
        let mut r = ready();
        let start = r.map.start_nodes()[0];
        win_at(&mut r, start, RoomKind::Normal);
        let far = r.map.floor_nodes(5)[0];
        assert_eq!(r.enter_node(far), Err(RunError::NotAvailable));
        assert!(r.rewards.is_some());
    }

    #[test]
    fn leaving_rewards_forfeits_them_and_keeps_the_map_open() {
        let mut r = ready();
        let start = r.map.start_nodes()[0];
        win_at(&mut r, start, RoomKind::Normal);
        r.leave_rewards();
        assert_eq!(r.room, None);
        assert!(r.rewards.is_none());
        assert!(!r.available_nodes().is_empty());
    }

    #[test]
    fn a_dead_run_has_nowhere_to_go() {
        let mut r = ready();
        r.dead = true;
        assert!(r.available_nodes().is_empty());
        assert_eq!(r.enter_node(0), Err(RunError::RunOver));
    }

    #[test]
    fn resting_heals_a_share_of_max_hp() {
        let (mut r, rest) = run_before(NodeKind::Rest);
        assert_eq!(r.enter_node(rest), Ok(NodeKind::Rest));
        r.hp = 30;
        assert_eq!(r.rest_heal(), Ok(21)); // 30% of 70
        assert_eq!(r.hp, 51);
        assert_eq!(r.room, None);
    }

    #[test]
    fn resting_never_overheals() {
        let (mut r, rest) = run_before(NodeKind::Rest);
        r.enter_node(rest).unwrap();
        r.hp = 65;
        assert_eq!(r.rest_heal(), Ok(5));
        assert_eq!(r.hp, r.max_hp);
    }

    #[test]
    fn resting_can_remove_a_card_instead() {
        let (mut r, rest) = run_before(NodeKind::Rest);
        r.enter_node(rest).unwrap();
        let first = r.deck[0];
        assert_eq!(r.rest_remove(99), Err(RunError::BadChoice));
        assert!(r.room.is_some(), "a bad choice keeps the room");
        assert_eq!(r.rest_remove(0), Ok(first));
        assert_eq!(r.deck.len(), 11);
        assert_eq!(r.room, None);
    }

    #[test]
    fn resting_can_upgrade_a_card_instead() {
        let (mut r, rest) = run_before(NodeKind::Rest);
        r.enter_node(rest).unwrap();
        r.hp = 30;
        let card = r.deck[3];
        assert!(!card.upgraded);
        assert_eq!(r.rest_upgrade(99), Err(RunError::BadChoice));
        assert!(r.room.is_some(), "a bad choice keeps the room");
        assert_eq!(r.rest_upgrade(3), Ok(CardRef::upgraded(card.id)));
        assert!(r.deck[3].upgraded);
        assert_eq!(r.deck.len(), 12, "nothing added or removed");
        assert_eq!(r.hp, 30, "upgrading is instead of resting");
        assert_eq!(r.room, None);
        assert_eq!(r.deck.iter().filter(|c| c.upgraded).count(), 1);
    }

    #[test]
    fn a_card_can_only_be_upgraded_once() {
        let (mut r, rest) = run_before(NodeKind::Rest);
        r.enter_node(rest).unwrap();
        r.deck[0].upgraded = true;
        assert_eq!(r.rest_upgrade(0), Err(RunError::AlreadyUpgraded));
        assert!(r.room.is_some(), "the room is kept");
        assert!(r.has_upgradable_card());
        r.deck.iter_mut().for_each(|c| c.upgraded = true);
        assert!(!r.has_upgradable_card());
    }

    #[test]
    fn upgraded_cards_fight_as_upgraded() {
        let mut r = ready();
        let sting = r.deck.iter().position(|c| c.id == CardId::Sting).unwrap();
        r.deck[sting].upgraded = true;
        let mut c = r.start_combat(&[EnemyKind::MireLeech]).unwrap();
        let upgraded_in_play: Vec<_> = c
            .hand
            .iter()
            .chain(&c.draw)
            .filter(|x| x.upgraded)
            .collect();
        assert_eq!(upgraded_in_play.len(), 1);
        assert_eq!(upgraded_in_play[0].id, CardId::Sting);

        // Play it: 4 damage and 2 Weak.
        c.hand = vec![*upgraded_in_play[0]];
        let hp = c.enemies[0].hp;
        c.apply(Action::PlayCard {
            hand_index: 0,
            target: Some(0),
        })
        .unwrap();
        assert_eq!(c.enemies[0].hp, hp - 4);
        assert_eq!(c.enemies[0].statuses.get(crate::status::Status::Weak), 2);
    }

    #[test]
    fn removing_a_card_prefers_a_plain_copy_over_an_upgraded_one() {
        let mut r = run();
        r.deck
            .iter_mut()
            .filter(|c| c.id == CardId::Cut)
            .take(1)
            .for_each(|c| c.upgraded = true);
        // The upgraded Cut comes first in the deck.
        offer_of(
            &mut r,
            Boon::gift(Gain::RemoveCards {
                card: CardId::Cut,
                count: 1,
            }),
        );
        r.choose_boon(0).unwrap();
        assert_eq!(r.deck.iter().filter(|c| c.id == CardId::Cut).count(), 4);
        assert_eq!(
            r.deck
                .iter()
                .filter(|c| c.id == CardId::Cut && c.upgraded)
                .count(),
            1
        );
    }

    #[test]
    fn rest_actions_need_a_rest_site() {
        let mut r = ready();
        assert_eq!(r.rest_heal(), Err(RunError::WrongRoom));
        assert_eq!(r.rest_remove(0), Err(RunError::WrongRoom));
        assert_eq!(r.rest_upgrade(0), Err(RunError::WrongRoom));
        let start = r.map.start_nodes()[0];
        r.enter_node(start).unwrap();
        assert_eq!(r.rest_heal(), Err(RunError::WrongRoom));
    }

    #[test]
    fn you_can_walk_out_of_rest_sites_and_shops_but_not_fights() {
        let (mut r, rest) = run_before(NodeKind::Rest);
        r.enter_node(rest).unwrap();
        assert_eq!(r.leave_room(), Ok(()));
        assert_eq!(r.room, None);

        let (mut r, shop) = run_before(NodeKind::Shop);
        r.enter_node(shop).unwrap();
        assert_eq!(r.leave_room(), Ok(()));

        let mut r = ready();
        let start = r.map.start_nodes()[0];
        r.enter_node(start).unwrap();
        assert_eq!(r.leave_room(), Err(RunError::WrongRoom));
        assert_eq!(ready().leave_room(), Err(RunError::WrongRoom));
    }

    fn in_shop() -> Run {
        let (mut r, shop) = run_before(NodeKind::Shop);
        assert_eq!(r.enter_node(shop), Ok(NodeKind::Shop));
        assert!(matches!(r.room, Some(Room::Shop(_))));
        r
    }

    fn shop(r: &Run) -> &Shop {
        match &r.room {
            Some(Room::Shop(s)) => s,
            other => panic!("not in a shop: {other:?}"),
        }
    }

    #[test]
    fn buying_a_card() {
        let mut r = in_shop();
        let first = shop(&r).cards[0];
        let second_price = shop(&r).cards[1].price;
        r.buy_card(0).unwrap();
        assert_eq!(r.gold, STARTING_GOLD - first.price);
        assert_eq!(*r.deck.last().unwrap(), first.item);
        assert!(shop(&r).cards[0].sold);
        assert_eq!(r.buy_card(0), Err(RunError::AlreadySold));
        // Too poor for the next one.
        r.gold = second_price - 1;
        assert_eq!(r.buy_card(1), Err(RunError::NotEnoughGold));
        assert_eq!(r.gold, second_price - 1);
        assert_eq!(r.buy_card(99), Err(RunError::BadChoice));
        assert_eq!(r.deck.len(), 13);
    }

    #[test]
    fn buying_a_relic() {
        let mut r = in_shop();
        r.gold = 1000;
        let item = shop(&r).relics[0];
        r.buy_relic(0).unwrap();
        assert!(r.relics.contains(&item.item));
        assert_eq!(r.gold, 1000 - item.price);
        assert_eq!(r.buy_relic(0), Err(RunError::AlreadySold));
        assert_eq!(r.buy_relic(9), Err(RunError::BadChoice));
    }

    #[test]
    fn relics_can_be_too_expensive() {
        let mut r = in_shop();
        r.gold = 10;
        assert_eq!(r.buy_relic(0), Err(RunError::NotEnoughGold));
        assert_eq!(r.gold, 10);
        assert!(!r.relics.contains(&shop(&r).relics[0].item));
    }

    #[test]
    fn buying_a_removal() {
        let mut r = in_shop();
        r.gold = 1000;
        let first = r.deck[0];
        assert_eq!(r.buy_removal(99), Err(RunError::BadChoice));
        assert_eq!(r.buy_removal(0), Ok(first));
        assert_eq!(r.gold, 1000 - 75);
        assert_eq!(r.deck.len(), 11);
        assert_eq!(r.removals, 1);
        assert_eq!(r.buy_removal(0), Err(RunError::AlreadySold));
    }

    #[test]
    fn a_shop_left_can_be_walked_back_into_as_it_was() {
        let mut r = in_shop();
        r.gold = 1000;
        r.buy_card(0).unwrap();
        let stock = shop(&r).clone();
        r.leave_room().unwrap();
        assert_eq!(r.room, None);
        assert!(r.left_room.is_some());
        r.return_to_room().unwrap();
        assert_eq!(*shop(&r), stock, "bought cards stay bought");
        assert_eq!(r.left_room, None);
        assert_eq!(r.return_to_room(), Err(RunError::RoomPending));
    }

    #[test]
    fn a_rest_site_left_unused_can_be_walked_back_into() {
        let (mut r, rest) = run_before(NodeKind::Rest);
        r.enter_node(rest).unwrap();
        r.leave_room().unwrap();
        r.return_to_room().unwrap();
        assert_eq!(r.room, Some(Room::Rest));
        // Using it ends it for good.
        r.hp = 10;
        r.rest_heal().unwrap();
        assert_eq!(r.return_to_room(), Err(RunError::WrongRoom));
    }

    #[test]
    fn entering_another_room_closes_the_way_back() {
        let (mut r, shop_node) = run_before(NodeKind::Shop);
        r.enter_node(shop_node).unwrap();
        r.leave_room().unwrap();
        let next = r.available_nodes()[0];
        r.enter_node(next).unwrap();
        assert_eq!(r.left_room, None);
        assert_eq!(r.return_to_room(), Err(RunError::RoomPending));
    }

    #[test]
    fn there_is_nothing_to_return_to_without_leaving_something() {
        assert_eq!(ready().return_to_room(), Err(RunError::WrongRoom));
    }

    #[test]
    fn everything_bought_in_shops_is_counted_as_spent() {
        let mut r = in_shop();
        r.gold = 1000;
        assert_eq!(r.stats.spent, 0);
        let (card, relic, removal) = (
            shop(&r).cards[0].price,
            shop(&r).relics[0].price,
            shop(&r).removal_price,
        );
        r.buy_card(0).unwrap();
        r.buy_relic(0).unwrap();
        r.buy_removal(0).unwrap();
        assert_eq!(r.stats.spent as i32, card + relic + removal);
        // A purchase that fails costs nothing.
        r.gold = 0;
        let _ = r.buy_card(1);
        assert_eq!(r.stats.spent as i32, card + relic + removal);
    }

    #[test]
    fn removal_needs_the_gold_and_gets_pricier() {
        let mut r = in_shop();
        r.gold = 74;
        assert_eq!(r.buy_removal(0), Err(RunError::NotEnoughGold));
        assert_eq!(r.deck.len(), 12);
        r.removals = 2;
        r.leave_room().unwrap();
        // A later shop charges more.
        let (mut r2, shop2) = run_before(NodeKind::Shop);
        r2.removals = 2;
        r2.enter_node(shop2).unwrap();
        assert_eq!(shop(&r2).removal_price, 125);
    }

    #[test]
    fn shop_actions_need_a_shop() {
        let mut r = ready();
        assert_eq!(r.buy_card(0), Err(RunError::WrongRoom));
        assert_eq!(r.buy_relic(0), Err(RunError::WrongRoom));
        assert_eq!(r.buy_removal(0), Err(RunError::WrongRoom));
    }

    #[test]
    fn shops_are_the_same_for_the_same_seed() {
        assert_eq!(shop(&in_shop()), shop(&in_shop()));
    }

    #[test]
    fn beating_the_boss_completes_the_act() {
        let (mut r, boss) = run_before(NodeKind::Boss);
        assert_eq!(r.next_act(), Err(RunError::ActNotComplete));
        assert_eq!(r.enter_node(boss), Ok(NodeKind::Boss));
        let mut c = r.start_combat(&[EnemyKind::MireLeech]).unwrap();
        c.phase = Phase::Won;
        r.finish_combat(&c, RoomKind::Elite);
        // The act is complete as soon as the boss falls, rewards or not.
        assert!(r.act_complete);
        assert_eq!(r.room, None);
        assert!(r.rewards.is_some());
        assert!(r.available_nodes().is_empty());

        let old_map = r.map.clone();
        r.next_act().unwrap();
        assert!(r.rewards.is_none(), "moving on forfeits what is left");
        assert_eq!(r.act, 2);
        assert_eq!(r.position, None);
        assert!(!r.act_complete);
        assert_ne!(r.map, old_map);
    }

    #[test]
    fn visited_nodes_are_tracked_per_act() {
        let mut r = ready();
        let start = r.map.start_nodes()[0];
        r.enter_node(start).unwrap();
        assert_eq!(r.visited, vec![start]);
        r.act_complete = true;
        r.room = None;
        r.next_act().unwrap();
        assert!(r.visited.is_empty());
    }

    #[test]
    fn room_combat_picks_the_group_for_the_room() {
        let mut r = ready();
        let start = r.map.start_nodes()[0];
        r.enter_node(start).unwrap();
        let (c, kind, enc) = r.start_room_combat().unwrap();
        assert_eq!(kind, RoomKind::Normal);
        assert!(EncounterId::normals(r.ancient).contains(&enc));
        assert_eq!(c.enemies.len(), enc.enemies().len());

        let (mut r, elite) = run_before(NodeKind::Elite);
        r.enter_node(elite).unwrap();
        let (_, kind, enc) = r.start_room_combat().unwrap();
        assert_eq!(kind, RoomKind::Elite);
        assert!(EncounterId::elites(r.ancient).contains(&enc));

        let (mut r, boss) = run_before(NodeKind::Boss);
        r.enter_node(boss).unwrap();
        let (_, _, enc) = r.start_room_combat().unwrap();
        assert!(EncounterId::bosses(r.ancient).contains(&enc));
    }

    #[test]
    fn each_act_fights_its_own_enemies() {
        let mut r = ready();
        for act in 1..=3 {
            assert_eq!(r.act, act);
            assert_eq!(r.ancient, Ancient::for_act(act));
            r.offers.clear();
            r.room = Some(Room::Boss);
            let (_, _, enc) = r.start_room_combat().unwrap();
            assert_eq!(enc.ancient(), r.ancient);
            assert!(EncounterId::bosses(Ancient::for_act(act)).contains(&enc));
            r.offers.clear();
            r.act_complete = true;
            r.rewards = None;
            r.next_act().unwrap();
        }
    }

    #[test]
    fn room_combat_needs_a_fight_room_and_is_deterministic() {
        let mut r = ready();
        assert!(matches!(r.start_room_combat(), Err(RunError::WrongRoom)));
        let (mut r, rest) = run_before(NodeKind::Rest);
        r.enter_node(rest).unwrap();
        assert!(matches!(r.start_room_combat(), Err(RunError::WrongRoom)));

        let go = || {
            let mut r = ready();
            let start = r.map.start_nodes()[0];
            r.enter_node(start).unwrap();
            let (c, _, enc) = r.start_room_combat().unwrap();
            (enc, c.hand)
        };
        assert_eq!(go(), go());
    }

    #[test]
    fn the_same_seed_gives_the_same_maps() {
        let mut a = run();
        let mut b = run();
        assert_eq!(a.map, b.map);
        for r in [&mut a, &mut b] {
            r.offers.clear();
            r.act_complete = true;
            r.next_act().unwrap();
        }
        assert_eq!(a.map, b.map);
    }

    // ---- ending the run -------------------------------------------------

    fn finish_won(r: &mut Run, kind: RoomKind, kills: u32) {
        let mut c = Combat::new(r.seed, 0, &r.deck, r.hp, r.max_hp, &[EnemyKind::MireLeech]);
        c.phase = Phase::Won;
        c.kills = kills;
        r.room = Some(match kind {
            RoomKind::Normal => Room::Fight,
            RoomKind::Elite => Room::Elite,
            RoomKind::Boss => Room::Boss,
        });
        r.finish_combat(&c, kind);
    }

    #[test]
    fn the_run_counts_rooms_kills_elites_and_bosses() {
        let mut r = ready();
        let start = r.map.start_nodes()[0];
        r.enter_node(start).unwrap();
        assert_eq!(r.stats.rooms, 1);
        finish_won(&mut r, RoomKind::Normal, 2);
        finish_won(&mut r, RoomKind::Elite, 1);
        finish_won(&mut r, RoomKind::Boss, 3);
        assert_eq!(
            r.stats,
            RunStats {
                rooms: 1,
                enemies: 6,
                elites: 1,
                bosses: 1,
                spent: 0
            }
        );
        assert!(!r.won, "one boss is not enough");
    }

    #[test]
    fn kills_count_even_when_the_fight_is_lost() {
        let mut r = ready();
        let mut c = Combat::new(r.seed, 0, &r.deck, r.hp, r.max_hp, &[EnemyKind::MireLeech]);
        c.phase = Phase::Lost;
        c.kills = 2;
        r.finish_combat(&c, RoomKind::Normal);
        assert!(r.dead);
        assert_eq!(r.stats.enemies, 2);
    }

    #[test]
    fn the_third_boss_wins_the_run_and_you_can_keep_going() {
        let mut r = ready();
        for _ in 0..2 {
            finish_won(&mut r, RoomKind::Boss, 0);
            assert!(!r.won && !r.is_finished_victory());
        }
        finish_won(&mut r, RoomKind::Boss, 0);
        assert!(r.won && r.act_complete);
        assert!(r.is_finished_victory());
        r.keep_going();
        assert!(r.endless && !r.is_finished_victory());
        // Still a normal act-complete screen: onward works.
        r.rewards = None;
        r.next_act().unwrap();
    }

    #[test]
    fn keeping_going_does_nothing_before_winning() {
        let mut r = ready();
        r.keep_going();
        assert!(!r.endless);
    }

    // ---- history --------------------------------------------------------

    fn kinds(r: &Run) -> Vec<HistoryKind> {
        r.history.iter().map(|e| e.kind).collect()
    }

    #[test]
    fn rooms_and_fights_are_logged_with_their_numbers() {
        let mut r = ready();
        let start = r.map.start_nodes()[0];
        r.enter_node(start).unwrap();
        let (mut c, kind, _) = r.start_room_combat().unwrap();
        c.phase = Phase::Won;
        c.kills = 2;
        c.player.hp = 55;
        let hp_before = r.hp;
        r.finish_combat(&c, kind);
        assert_eq!(kinds(&r), vec![HistoryKind::Room, HistoryKind::Fight]);
        let room = &r.history[0];
        assert_eq!((room.act, room.floor, room.name.as_str()), (1, 1, "Fight"));
        let fight = &r.history[1];
        assert_eq!(fight.note, "won");
        assert_eq!((fight.n1, fight.n2, fight.n4), (hp_before as i64, 55, 2));
        assert!(!fight.name.is_empty());
    }

    #[test]
    fn dying_is_logged_as_a_lost_fight() {
        let mut r = ready();
        let (mut c, kind, _) = {
            let start = r.map.start_nodes()[0];
            r.enter_node(start).unwrap();
            r.start_room_combat().unwrap()
        };
        c.phase = Phase::Lost;
        r.finish_combat(&c, kind);
        let fight = r.history.last().unwrap();
        assert_eq!(
            (fight.kind, fight.note.as_str(), fight.n2),
            (HistoryKind::Fight, "lost", 0)
        );
    }

    #[test]
    fn everything_taken_or_bought_is_logged() {
        let mut r = ready();
        r.rewards = Some(Rewards {
            gold: Some(20),
            cards: Some(vec![
                CardRef::upgraded(CardId::Cut),
                CardRef::new(CardId::Sting),
            ]),
            relic: Some(RelicId::QuietBell),
            boss_relics: None,
        });
        r.claim_gold().unwrap();
        r.claim_card(0).unwrap();
        r.claim_relic().unwrap();
        let got: Vec<(HistoryKind, String, i64)> = r
            .history
            .iter()
            .map(|e| (e.kind, e.name.clone(), e.n1))
            .collect();
        assert_eq!(got[0], (HistoryKind::Gold, "Gold".to_string(), 20));
        assert_eq!(got[1], (HistoryKind::CardTaken, "Cut+".to_string(), 1));
        assert_eq!(got[2].0, HistoryKind::RelicTaken);
        assert_eq!(got[2].1, "Quiet Bell");

        let mut r = ready();
        r.rewards = Some(Rewards {
            gold: None,
            cards: Some(vec![CardRef::new(CardId::Cut)]),
            relic: None,
            boss_relics: None,
        });
        r.skip_cards().unwrap();
        assert_eq!(kinds(&r), vec![HistoryKind::CardSkipped]);
    }

    #[test]
    fn shops_and_rest_sites_are_logged() {
        let (mut r, rest) = run_before(NodeKind::Rest);
        r.enter_node(rest).unwrap();
        r.rest_upgrade(0).unwrap();
        assert_eq!(
            kinds(&r),
            vec![HistoryKind::Room, HistoryKind::CardUpgraded]
        );

        let (mut r, rest) = run_before(NodeKind::Rest);
        r.enter_node(rest).unwrap();
        r.hp = 10;
        r.rest_heal().unwrap();
        let rested = r.history.last().unwrap();
        assert_eq!((rested.kind, rested.n1 > 0), (HistoryKind::Rest, true));

        let (mut r, shop) = run_before(NodeKind::Shop);
        r.enter_node(shop).unwrap();
        r.gold = 999;
        r.buy_card(0).unwrap();
        r.buy_relic(0).unwrap();
        r.buy_removal(0).unwrap();
        assert_eq!(
            kinds(&r),
            vec![
                HistoryKind::Room,
                HistoryKind::CardBought,
                HistoryKind::RelicBought,
                HistoryKind::CardRemoved
            ]
        );
        let bought = &r.history[1];
        assert!(bought.n1 >= 50, "the price is logged");
        assert_eq!(r.history[3].note, "shop");
    }

    #[test]
    fn the_record_has_the_score_deck_relics_and_history() {
        let mut r = ready();
        let start = r.map.start_nodes()[0];
        r.enter_node(start).unwrap();
        let rec = r.record(125);
        assert_eq!(rec.entry.secs, 125);
        assert_eq!(rec.entry.score, rec.score.total);
        assert_eq!(rec.entry.seed, r.seed.to_string());
        assert_eq!(rec.deck.len(), r.deck.len());
        assert_eq!(rec.relics, vec!["Pale Wick"]);
        assert_eq!(rec.history, r.history);
        assert_eq!(rec.score.total, 10, "one room, nothing else");
    }

    // ---- boss relics ----------------------------------------------------

    #[test]
    fn beating_the_boss_offers_three_boss_relics_and_rare_cards() {
        use crate::card::CardRarity;
        let mut r = ready();
        r.room = Some(Room::Boss);
        let (c, kind, _) = {
            let mut c = r.start_room_combat().unwrap();
            c.1 = RoomKind::Boss;
            c
        };
        assert_eq!(kind, RoomKind::Boss, "the boss uses its own rewards");
        let mut done = c.clone();
        done.phase = Phase::Won;
        r.finish_combat(&done, RoomKind::Boss);
        let rw = r.rewards.clone().unwrap();
        let (lo, hi) = RoomKind::Boss.gold_range();
        assert!((lo..=hi).contains(&rw.gold.unwrap()));
        assert_eq!(rw.relic, None, "boss relics are a separate choice");
        let relics = rw.boss_relics.unwrap();
        assert_eq!(relics.len(), 3);
        assert!(relics.iter().all(|x| RelicId::BOSS.contains(x)));
        let cards = rw.cards.unwrap();
        assert!(
            cards.iter().all(|c| c.id.rarity() == CardRarity::Rare),
            "{cards:?}"
        );
        assert!(r.act_complete);
    }

    #[test]
    fn the_boss_room_rolls_boss_rewards() {
        let mut r = ready();
        r.room = Some(Room::Boss);
        let (_, kind, enc) = r.start_room_combat().unwrap();
        assert_eq!(kind, RoomKind::Boss);
        assert!(EncounterId::bosses(r.ancient).contains(&enc));
    }

    #[test]
    fn taking_a_boss_relic_gives_it_and_forfeits_the_others() {
        let mut r = ready();
        r.rewards = Some(Rewards {
            gold: None,
            cards: None,
            relic: None,
            boss_relics: Some(vec![
                RelicId::ObsidianCrown,
                RelicId::ChaliceOfRot,
                RelicId::OverfullSatchel,
            ]),
        });
        assert_eq!(r.claim_boss_relic(7), Err(RunError::BadChoice));
        r.claim_boss_relic(1).unwrap();
        assert!(r.relics.contains(&RelicId::ChaliceOfRot));
        assert!(!r.relics.contains(&RelicId::ObsidianCrown));
        assert!(r.rewards.is_none(), "nothing left to claim");
        assert_eq!(r.claim_boss_relic(0), Err(RunError::NothingToClaim));
    }

    #[test]
    fn the_bloodied_banner_costs_max_hp_on_pickup() {
        let mut r = ready();
        r.gain_relic(RelicId::BloodiedBanner);
        assert_eq!((r.hp, r.max_hp), (STARTING_HP - 12, STARTING_HP - 12));
        // Owning it twice never happens, but a tiny max HP is never zeroed.
        let mut r = ready();
        r.max_hp = 5;
        r.hp = 5;
        r.gain_relic(RelicId::BloodiedBanner);
        assert_eq!(r.max_hp, 1);
    }

    #[test]
    fn the_chalice_stops_rest_site_healing_only() {
        let mut r = ready();
        r.gain_relic(RelicId::ChaliceOfRot);
        r.gain_relic(RelicId::MarrowBead);
        r.hp = 30;
        won_fight(&mut r, RoomKind::Normal);
        assert_eq!(r.hp, 34, "Marrow Bead still works under the Chalice");

        let (mut r2, rest) = run_before(NodeKind::Rest);
        r2.gain_relic(RelicId::ChaliceOfRot);
        r2.enter_node(rest).unwrap();
        r2.hp = 30;
        assert_eq!(r2.rest_heal(), Err(RunError::CannotHeal));
        assert!(r2.room.is_some(), "you can still do something else here");
        assert!(r2.rest_upgrade(0).is_ok());

        // An ancient's full heal still works.
        let mut r3 = run();
        r3.gain_relic(RelicId::ChaliceOfRot);
        r3.hp = 10;
        offer_of(&mut r3, Boon::gift(Gain::HealFull));
        r3.choose_boon(0).unwrap();
        assert_eq!(r3.hp, r3.max_hp);
    }

    #[test]
    fn marrow_bead_still_heals_without_the_chalice() {
        let mut r = ready();
        r.gain_relic(RelicId::MarrowBead);
        r.hp = 30;
        won_fight(&mut r, RoomKind::Normal);
        assert_eq!(r.hp, 34);
    }

    #[test]
    fn boss_relics_are_never_dropped_sold_or_offered_by_ancients() {
        for n in 0..60 {
            let r = Run::new(seed(n));
            for b in &r.offers {
                if let Gain::Relic(x) = b.gain {
                    assert!(!RelicId::BOSS.contains(&x), "seed {n}");
                }
            }
        }
        assert!(
            RelicId::BOSS
                .iter()
                .all(|r| !RelicId::OFFERABLE.contains(r))
        );
    }
}
