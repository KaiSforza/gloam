//! The run's log: every decision the player made, in order, with the context needed to
//! check a replay (the card played, the encounter met). [`Run::replay`] plays a log back
//! from the seed through the same rules entry points and must land on the same run.
//!
//! The log is part of [`Run`], so every front end keeps it. A fight is one entry holding
//! its actions (a fight in progress is not saved, so it is never half in the log). An
//! entry is added where the rules accept the action, never where the screen asks for it.
//! Names are short because a long run has a couple of thousand entries.

use super::*;
use crate::combat::Action;
use std::collections::HashMap;

/// One thing done in a fight, with the card or incense it was done with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Act {
    /// Hand index, the card there, the target enemy.
    #[serde(rename = "p")]
    Play(usize, CardId, Option<usize>),
    /// Hand index and card of a discard the game asked for.
    #[serde(rename = "d")]
    Discard(usize, CardId),
    /// Slot and incense burned, or thrown at the target enemy.
    #[serde(rename = "u")]
    Burn(usize, IncenseId, Option<usize>),
    /// Slot and incense thrown away unused.
    #[serde(rename = "x")]
    DropIncense(usize, IncenseId),
    /// Which of the three cards an incense offered.
    #[serde(rename = "o")]
    Offered(usize),
    /// Hand index and card picked while the game asked for one.
    #[serde(rename = "k")]
    PickCard(usize, CardId),
    /// Slot and incense picked while the game asked for one.
    #[serde(rename = "i")]
    PickIncense(usize, IncenseId),
    #[serde(rename = "e")]
    EndTurn,
    /// Hand index and card marked to keep (or unmarked) while Pin asks.
    #[serde(rename = "m")]
    Keep(usize, CardId),
    /// The kept cards are settled and the turn goes on.
    #[serde(rename = "n")]
    KeepDone,
}

impl Act {
    /// What `action` is, before it is done (the hand and the slots are read now). `None` for
    /// an action that points at nothing.
    pub(crate) fn of(combat: &Combat, action: Action) -> Option<Act> {
        let card = |i: usize| combat.hand.get(i).map(|c| c.id);
        let incense = |s: usize| combat.incense.get(s).copied().flatten();
        Some(match action {
            Action::PlayCard { hand_index, target } => {
                Act::Play(hand_index, card(hand_index)?, target)
            }
            Action::Discard { hand_index } => Act::Discard(hand_index, card(hand_index)?),
            Action::UseIncense { slot, target } => Act::Burn(slot, incense(slot)?, target),
            Action::DiscardIncense { slot } => Act::DropIncense(slot, incense(slot)?),
            Action::ChooseCard { index } => Act::Offered(index),
            Action::PickCard(i) => Act::PickCard(i, card(i)?),
            Action::PickIncense(s) => Act::PickIncense(s, incense(s)?),
            Action::Keep { hand_index } => Act::Keep(hand_index, card(hand_index)?),
            Action::KeepDone => Act::KeepDone,
            Action::EndTurn => Act::EndTurn,
        })
    }

    /// The action to do, once the card or incense it names is confirmed to be there.
    pub(crate) fn action(self, combat: &Combat) -> Result<Action, String> {
        let card = |i: usize, want: CardId| match combat.hand.get(i) {
            Some(c) if c.id == want => Ok(i),
            Some(c) => Err(format!("hand {i} holds {:?}, the log has {want:?}", c.id)),
            None => Err(format!("hand {i} is empty, the log has {want:?}")),
        };
        let incense = |s: usize, want: IncenseId| match combat.incense.get(s).copied().flatten() {
            Some(id) if id == want => Ok(s),
            other => Err(format!("slot {s} holds {other:?}, the log has {want:?}")),
        };
        Ok(match self {
            Act::Play(h, c, target) => Action::PlayCard {
                hand_index: card(h, c)?,
                target,
            },
            Act::Discard(h, c) => Action::Discard {
                hand_index: card(h, c)?,
            },
            Act::Burn(s, id, target) => Action::UseIncense {
                slot: incense(s, id)?,
                target,
            },
            Act::DropIncense(s, id) => Action::DiscardIncense {
                slot: incense(s, id)?,
            },
            Act::Offered(index) => Action::ChooseCard { index },
            Act::PickCard(h, c) => Action::PickCard(card(h, c)?),
            Act::PickIncense(s, id) => Action::PickIncense(incense(s, id)?),
            Act::Keep(h, c) => Action::Keep {
                hand_index: card(h, c)?,
            },
            Act::KeepDone => Action::KeepDone,
            Act::EndTurn => Action::EndTurn,
        })
    }
}

/// One decision of the run.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum LogEntry {
    /// Quick Play: the pool cards taken.
    #[serde(rename = "pool")]
    Pool(Vec<usize>),
    /// The ancient's boon, by index.
    #[serde(rename = "boon")]
    Boon(usize),
    #[serde(rename = "act")]
    NextAct,
    /// A map node entered.
    #[serde(rename = "node")]
    Node(NodeId),
    #[serde(rename = "out")]
    LeaveRoom,
    #[serde(rename = "back")]
    ReturnToRoom,
    #[serde(rename = "heal")]
    RestHeal,
    /// Rest: the deck card upgraded.
    #[serde(rename = "up")]
    RestUpgrade(usize, CardId),
    #[serde(rename = "bc")]
    BuyCard(usize),
    #[serde(rename = "br")]
    BuyRelic(usize),
    #[serde(rename = "bg")]
    BuyGray(usize),
    #[serde(rename = "bi")]
    BuyIncense(usize),
    /// Shop: the deck card removed.
    #[serde(rename = "rm")]
    Remove(usize, CardId),
    /// Quick Play's shop: the offer taken, and the deck card it works on.
    #[serde(rename = "offer")]
    Offer(usize, Option<usize>),
    /// Heirloom Locket: the card made Innate.
    #[serde(rename = "inn")]
    Innate(usize, CardId),
    /// Incense thrown away outside a fight.
    #[serde(rename = "di")]
    DropIncense(usize),
    /// Incense burned outside a fight.
    #[serde(rename = "ui")]
    BurnIncense(usize),
    /// An event option that needs nothing from the deck.
    #[serde(rename = "ev")]
    Event(usize),
    /// An event option and the deck card it works on.
    #[serde(rename = "evp")]
    EventPick(usize, usize, CardId),
    #[serde(rename = "evx")]
    LeaveEvent,
    #[serde(rename = "gold")]
    TakeGold,
    /// The card taken from a choice, by index.
    #[serde(rename = "card")]
    TakeCard(usize),
    #[serde(rename = "skip")]
    SkipCards,
    /// The gold a relic gives for taking no card.
    #[serde(rename = "swap")]
    GoldInsteadOfCard,
    #[serde(rename = "inc")]
    TakeIncense,
    #[serde(rename = "rel")]
    TakeRelic,
    #[serde(rename = "lv")]
    LeaveRewards,
    /// A fight: the room kind, the group met, what was done and the turns it lasted.
    #[serde(rename = "fight")]
    Fight {
        k: RoomKind,
        e: Option<EncounterId>,
        a: Vec<Act>,
        t: u32,
    },
}

/// What a replay stopped on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReplayError {
    /// The entry of the log (counting from 0) that was not legal.
    pub index: usize,
    pub message: String,
}

impl std::fmt::Display for ReplayError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "log entry {}: {}", self.index, self.message)
    }
}

impl std::error::Error for ReplayError {}

/// A log played back step by step, for a viewer or for [`Run::replay`].
pub struct Replayer<'a> {
    pub run: Run,
    log: &'a [LogEntry],
    next: usize,
}

impl<'a> Replayer<'a> {
    pub fn new(seed: Seed, character: Character, mode: RunMode, log: &'a [LogEntry]) -> Self {
        Replayer {
            run: Run::with_mode(seed, character, mode),
            log,
            next: 0,
        }
    }

    /// How many entries have been played.
    pub fn position(&self) -> usize {
        self.next
    }

    /// The run once every entry has been played (call it after [`Replayer::step`] gave
    /// `Ok(None)`); this is what [`Run::replay`] returns. `run` itself, read before this,
    /// differs in one case: a fight is logged only when it ends, so a log that stops at a
    /// fight's node leaves that fight unlogged, though the played run had already started it
    /// (counting it in `fights`). So it is started here and the combat dropped: the run then
    /// matches the one that was played, and what a session holds after Continue. A fight
    /// opens from a node, or from an event option (Lamp in the Reeds); both end the log on
    /// `Node`, `Event` or `EventPick`, and `start_room_combat` refuses (writing nothing) when
    /// the room is not a fight room.
    pub fn finish(mut self) -> Run {
        if matches!(
            self.log.last(),
            Some(LogEntry::Node(_) | LogEntry::Event(_) | LogEntry::EventPick(..))
        ) {
            let _ = self.run.start_room_combat();
        }
        self.run
    }

    /// Play the next entry. `Ok(None)` at the end of the log.
    pub fn step(&mut self) -> Result<Option<&'a LogEntry>, ReplayError> {
        let Some(entry) = self.log.get(self.next) else {
            return Ok(None);
        };
        let fail = |message: String| ReplayError {
            index: self.next,
            message,
        };
        let r = &mut self.run;
        let done = match entry {
            LogEntry::Pool(p) => r.confirm_pool(p).map_err(|e| format!("{e:?}")),
            LogEntry::Boon(i) => r.choose_boon(*i).map_err(|e| format!("{e:?}")),
            LogEntry::NextAct => r.next_act().map_err(|e| format!("{e:?}")),
            LogEntry::Node(n) => r.enter_node(*n).map(|_| ()).map_err(|e| format!("{e:?}")),
            LogEntry::LeaveRoom => r.leave_room().map_err(|e| format!("{e:?}")),
            LogEntry::ReturnToRoom => r.return_to_room().map_err(|e| format!("{e:?}")),
            LogEntry::RestHeal => r.rest_heal().map(|_| ()).map_err(|e| format!("{e:?}")),
            LogEntry::RestUpgrade(i, c) => check_card(r, *i, *c)
                .and_then(|_| r.rest_upgrade(*i).map(|_| ()).map_err(|e| format!("{e:?}"))),
            LogEntry::BuyCard(i) => r.buy_card(*i).map_err(|e| format!("{e:?}")),
            LogEntry::BuyRelic(i) => r.buy_relic(*i).map_err(|e| format!("{e:?}")),
            LogEntry::BuyGray(i) => r.buy_gray(*i).map_err(|e| format!("{e:?}")),
            LogEntry::BuyIncense(i) => r.buy_incense(*i).map_err(|e| format!("{e:?}")),
            LogEntry::Remove(i, c) => check_card(r, *i, *c)
                .and_then(|_| r.buy_removal(*i).map(|_| ()).map_err(|e| format!("{e:?}"))),
            LogEntry::Offer(i, d) => r.take_offer(*i, *d).map_err(|e| format!("{e:?}")),
            LogEntry::Innate(i, c) => check_card(r, *i, *c)
                .and_then(|_| r.choose_innate(*i).map_err(|e| format!("{e:?}"))),
            LogEntry::DropIncense(s) => r
                .discard_incense(*s)
                .map(|_| ())
                .map_err(|e| format!("{e:?}")),
            LogEntry::BurnIncense(s) => r.use_incense(*s).map(|_| ()).map_err(|e| format!("{e:?}")),
            LogEntry::Event(o) => r.event_choose(*o).map_err(|e| format!("{e:?}")),
            LogEntry::EventPick(o, i, c) => check_card(r, *i, *c)
                .and_then(|_| r.event_pick(*o, *i).map_err(|e| format!("{e:?}"))),
            LogEntry::LeaveEvent => r.leave_event().map_err(|e| format!("{e:?}")),
            LogEntry::TakeGold => r.claim_gold().map_err(|e| format!("{e:?}")),
            LogEntry::TakeCard(i) => r.claim_card(*i).map_err(|e| format!("{e:?}")),
            LogEntry::SkipCards => r.skip_cards().map_err(|e| format!("{e:?}")),
            LogEntry::GoldInsteadOfCard => {
                r.claim_gold_instead_of_card().map_err(|e| format!("{e:?}"))
            }
            LogEntry::TakeIncense => r.claim_incense().map_err(|e| format!("{e:?}")),
            LogEntry::TakeRelic => r.claim_relic().map_err(|e| format!("{e:?}")),
            LogEntry::LeaveRewards => {
                if r.rewards.is_none() {
                    Err("there are no rewards to leave".to_string())
                } else {
                    r.leave_rewards();
                    Ok(())
                }
            }
            LogEntry::Fight { k, e, a, t } => replay_fight(r, *k, *e, a, *t),
        };
        done.map_err(fail)?;
        self.next += 1;
        Ok(Some(entry))
    }
}

fn check_card(run: &Run, index: usize, want: CardId) -> Result<(), String> {
    match run.deck.get(index) {
        Some(c) if c.id == want => Ok(()),
        Some(c) => Err(format!(
            "deck {index} holds {:?}, the log has {want:?}",
            c.id
        )),
        None => Err(format!("deck {index} is empty, the log has {want:?}")),
    }
}

fn replay_fight(
    run: &mut Run,
    kind: RoomKind,
    enc: Option<EncounterId>,
    acts: &[Act],
    turns: u32,
) -> Result<(), String> {
    let (mut combat, got_kind, got_enc) = run.start_room_combat().map_err(|e| format!("{e:?}"))?;
    if got_kind != kind || enc.is_some_and(|e| e != got_enc) {
        return Err(format!(
            "the room is {got_kind:?} {got_enc:?}, the log has {kind:?} {enc:?}"
        ));
    }
    for (n, act) in acts.iter().enumerate() {
        let action = act
            .action(&combat)
            .map_err(|e| format!("action {n}: {e}"))?;
        combat
            .apply(action)
            .map_err(|e| format!("action {n} {act:?}: {e:?}"))?;
    }
    if !matches!(combat.phase, Phase::Won | Phase::Lost) {
        return Err("the fight is not over at the end of its actions".to_string());
    }
    if combat.turn != turns {
        return Err(format!(
            "the fight lasted {} turns, the log has {turns}",
            combat.turn
        ));
    }
    run.finish_combat(&combat, kind);
    Ok(())
}

impl Run {
    /// Run `f` and, if the rules accepted it, put `entry` in the log. A call made inside
    /// another (a claim that a relic makes, say) is part of that one and not logged.
    fn recorded<T>(
        &mut self,
        entry: LogEntry,
        f: impl FnOnce(&mut Run) -> Result<T, RunError>,
    ) -> Result<T, RunError> {
        let top = !self.in_call;
        self.in_call = true;
        let result = f(self);
        if top {
            self.in_call = false;
            if result.is_ok() {
                self.log.push(entry);
            }
        }
        result
    }

    /// The deck card at `i`, for the log. A bad index is refused by the rules anyway.
    fn card_at(&self, i: usize) -> CardId {
        self.deck.get(i).map_or(CardId::Cut, |c| c.id)
    }

    /// Whether the log covers the whole run, so it can be replayed. False for a save made
    /// before the log existed, and for a run that did something the log can't hold.
    pub fn replayable(&self) -> bool {
        self.log_complete
    }

    /// The run a log leads to, played from the start. Every entry goes through the same rules
    /// entry points a player's choice does, and the first one that is not legal stops it.
    pub fn replay(
        seed: Seed,
        character: Character,
        mode: RunMode,
        log: &[LogEntry],
    ) -> Result<Run, ReplayError> {
        let mut replayer = Replayer::new(seed, character, mode, log);
        while replayer.step()?.is_some() {}
        Ok(replayer.finish())
    }

    /// Quick Play: take the pool cards at `picks` and close the pool.
    pub fn confirm_pool(&mut self, picks: &[usize]) -> Result<(), RunError> {
        self.recorded(LogEntry::Pool(picks.to_vec()), |r| {
            r.confirm_pool_raw(picks)
        })
    }

    /// Take the ancient's boon at `index`.
    pub fn choose_boon(&mut self, index: usize) -> Result<(), RunError> {
        self.recorded(LogEntry::Boon(index), |r| r.choose_boon_raw(index))
    }

    /// Move on to the next act and its ancient.
    pub fn next_act(&mut self) -> Result<(), RunError> {
        self.recorded(LogEntry::NextAct, |r| r.next_act_raw())
    }

    /// Enter the map node `id`.
    pub fn enter_node(&mut self, id: NodeId) -> Result<NodeKind, RunError> {
        self.recorded(LogEntry::Node(id), |r| r.enter_node_raw(id))
    }

    /// Walk out of a rest site or shop.
    pub fn leave_room(&mut self) -> Result<(), RunError> {
        self.recorded(LogEntry::LeaveRoom, |r| r.leave_room_raw())
    }

    /// Walk back into the rest site or shop just left.
    pub fn return_to_room(&mut self) -> Result<(), RunError> {
        self.recorded(LogEntry::ReturnToRoom, |r| r.return_to_room_raw())
    }

    /// Rest: heal.
    pub fn rest_heal(&mut self) -> Result<i32, RunError> {
        self.recorded(LogEntry::RestHeal, |r| r.rest_heal_raw())
    }

    /// Rest: upgrade the deck card at `deck_index`.
    pub fn rest_upgrade(&mut self, deck_index: usize) -> Result<CardRef, RunError> {
        let entry = LogEntry::RestUpgrade(deck_index, self.card_at(deck_index));
        self.recorded(entry, |r| r.rest_upgrade_raw(deck_index))
    }

    /// Buy the shop's card at `index`.
    pub fn buy_card(&mut self, index: usize) -> Result<(), RunError> {
        self.recorded(LogEntry::BuyCard(index), |r| r.buy_card_raw(index))
    }

    /// Buy the shop's relic at `index`.
    pub fn buy_relic(&mut self, index: usize) -> Result<(), RunError> {
        self.recorded(LogEntry::BuyRelic(index), |r| r.buy_relic_raw(index))
    }

    /// Buy the shop's gray card at `index`.
    pub fn buy_gray(&mut self, index: usize) -> Result<(), RunError> {
        self.recorded(LogEntry::BuyGray(index), |r| r.buy_gray_raw(index))
    }

    /// Buy the shop's incense at `index`.
    pub fn buy_incense(&mut self, index: usize) -> Result<(), RunError> {
        self.recorded(LogEntry::BuyIncense(index), |r| r.buy_incense_raw(index))
    }

    /// Pay to remove the deck card at `deck_index`.
    pub fn buy_removal(&mut self, deck_index: usize) -> Result<CardRef, RunError> {
        let entry = LogEntry::Remove(deck_index, self.card_at(deck_index));
        self.recorded(entry, |r| r.buy_removal_raw(deck_index))
    }

    /// Quick Play's shop: take the free offer at `index`.
    pub fn take_offer(&mut self, index: usize, deck_index: Option<usize>) -> Result<(), RunError> {
        self.recorded(LogEntry::Offer(index, deck_index), |r| {
            r.take_offer_raw(index, deck_index)
        })
    }

    /// Make the deck card at `deck_index` Innate.
    pub fn choose_innate(&mut self, deck_index: usize) -> Result<(), RunError> {
        let entry = LogEntry::Innate(deck_index, self.card_at(deck_index));
        self.recorded(entry, |r| r.choose_innate_raw(deck_index))
    }

    /// Throw away the incense in `slot`, outside a fight.
    pub fn discard_incense(&mut self, slot: usize) -> Result<IncenseId, RunError> {
        self.recorded(LogEntry::DropIncense(slot), |r| r.discard_incense_raw(slot))
    }

    /// Burn the incense in `slot`, outside a fight.
    pub fn use_incense(&mut self, slot: usize) -> Result<IncenseId, RunError> {
        self.recorded(LogEntry::BurnIncense(slot), |r| r.use_incense_raw(slot))
    }

    pub fn claim_gold(&mut self) -> Result<(), RunError> {
        self.recorded(LogEntry::TakeGold, |r| r.claim_gold_raw())
    }

    /// Take the card at `index` from the card choices.
    pub fn claim_card(&mut self, index: usize) -> Result<(), RunError> {
        self.recorded(LogEntry::TakeCard(index), |r| r.claim_card_raw(index))
    }

    pub fn skip_cards(&mut self) -> Result<(), RunError> {
        self.recorded(LogEntry::SkipCards, |r| r.skip_cards_raw())
    }

    /// Take the gold a relic offers instead of a card.
    pub fn claim_gold_instead_of_card(&mut self) -> Result<(), RunError> {
        self.recorded(LogEntry::GoldInsteadOfCard, |r| {
            r.claim_gold_instead_of_card_raw()
        })
    }

    pub fn claim_incense(&mut self) -> Result<(), RunError> {
        self.recorded(LogEntry::TakeIncense, |r| r.claim_incense_raw())
    }

    pub fn claim_relic(&mut self) -> Result<(), RunError> {
        self.recorded(LogEntry::TakeRelic, |r| r.claim_relic_raw())
    }

    /// Give up whatever is left of the rewards. This also happens by itself when the player
    /// enters the next room or starts the next act.
    pub fn leave_rewards(&mut self) {
        if self.rewards.is_some() {
            let _ = self.recorded(LogEntry::LeaveRewards, |r| {
                r.leave_rewards_raw();
                Ok(())
            });
        }
    }

    /// Choose the event option at `option` (one that needs nothing from the deck).
    pub fn event_choose(&mut self, option: usize) -> Result<(), RunError> {
        self.recorded(LogEntry::Event(option), |r| r.event_choose_raw(option))
    }

    /// Choose the event option at `option` that works on the card at `deck_index`.
    pub fn event_pick(&mut self, option: usize, deck_index: usize) -> Result<(), RunError> {
        let entry = LogEntry::EventPick(option, deck_index, self.card_at(deck_index));
        self.recorded(entry, |r| r.event_pick_raw(option, deck_index))
    }

    /// Walk out of an event once it has played out.
    pub fn leave_event(&mut self) -> Result<(), RunError> {
        self.recorded(LogEntry::LeaveEvent, |r| r.leave_event_raw())
    }
}

/// What a log holds, for a screen that shows a run without replaying it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LogSummary {
    pub entries: usize,
    pub fights: u32,
    pub turns: u32,
    pub cards_played: u32,
    /// The cards played most, most first (ties by name of the id), at most `top`.
    pub top_cards: Vec<(CardId, u32)>,
}

/// Count what a log holds; `top` is how many of the most played cards to keep.
pub fn summarize(log: &[LogEntry], top: usize) -> LogSummary {
    let mut s = LogSummary {
        entries: log.len(),
        ..LogSummary::default()
    };
    let mut played: HashMap<CardId, u32> = HashMap::new();
    for entry in log {
        if let LogEntry::Fight { a, t, .. } = entry {
            s.fights += 1;
            s.turns += t;
            for act in a {
                if let Act::Play(_, card, _) = act {
                    s.cards_played += 1;
                    *played.entry(*card).or_default() += 1;
                }
            }
        }
    }
    let mut ranked: Vec<(CardId, u32)> = played.into_iter().collect();
    ranked.sort_by(|a, b| {
        b.1.cmp(&a.1)
            .then_with(|| format!("{:?}", a.0).cmp(&format!("{:?}", b.0)))
    });
    ranked.truncate(top);
    s.top_cards = ranked;
    s
}
