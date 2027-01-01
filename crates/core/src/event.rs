//! The combat event log. The engine emits these; the UI animates from them.
//! Logic never depends on rendering, and rendering never mutates state.

use crate::card::Card;
use crate::combat::Mush;
use crate::enemy::{EnemyKind, EnemyMove};
use crate::incense::IncenseId;
use crate::relic::RelicId;
use crate::status::Status;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Combatant {
    Player,
    Enemy(usize),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    TurnStarted {
        turn: u32,
    },
    CardDrawn {
        card: Card,
    },
    /// The discard pile was shuffled into the draw pile.
    Shuffled,
    /// Played from hand. Non-exhaust cards then go to the discard pile.
    CardPlayed {
        card: Card,
        target: Option<usize>,
    },
    CardDiscarded {
        card: Card,
    },
    CardExhausted {
        card: Card,
    },
    /// A card stayed in hand through the end of the turn because it was chosen (Pin).
    CardKept {
        card: Card,
    },
    /// A card was created during the fight (into hand, or the discard pile
    /// if the hand was full).
    CardAdded {
        card: Card,
    },
    /// An incense was burned, or (with a target) thrown at one enemy.
    IncenseUsed {
        id: IncenseId,
        slot: usize,
        target: Option<usize>,
    },
    /// An incense was thrown away unused.
    IncenseDiscarded {
        id: IncenseId,
        slot: usize,
    },
    /// You were healed.
    Healed {
        amount: i32,
    },
    /// The hand is full: a card could not be drawn, or a new one went to the discard
    /// pile.
    HandFull,
    /// A Power did something; the UI can flash it.
    PowerTriggered {
        status: Status,
    },
    EnergyChanged {
        energy: i32,
    },
    MushChanged {
        before: Option<Mush>,
        after: Option<Mush>,
    },
    MushAttacked {
        enemy: usize,
    },
    Damage {
        target: Combatant,
        /// Damage dealt before block.
        amount: i32,
        blocked: i32,
        hp_loss: i32,
        hp_left: i32,
    },
    BlockGained {
        who: Combatant,
        amount: i32,
    },
    StatusChanged {
        who: Combatant,
        status: Status,
        delta: i32,
        total: i32,
    },
    /// An enemy starts performing its move.
    EnemyActed {
        enemy: usize,
        mv: EnemyMove,
    },
    /// An enemy's next move was chosen.
    EnemyIntent {
        enemy: usize,
        mv: EnemyMove,
    },
    EnemyDied {
        enemy: usize,
    },
    /// A minion ran away because the last of the others fell. It counts as
    /// gone, not as a kill.
    EnemyFled {
        enemy: usize,
    },
    /// An enemy took `card` out of the player's draw pile.
    CardStolen {
        enemy: usize,
        card: Card,
    },
    /// A stolen card went to the discard pile because its thief died.
    CardReturned {
        card: Card,
    },
    /// A new enemy appeared in the slot of one that died (a split or a
    /// summon).
    EnemySpawned {
        enemy: usize,
        kind: EnemyKind,
    },
    /// A boss entered its next phase.
    PhaseChanged {
        enemy: usize,
        phase: u8,
    },
    /// A linked enemy went into a rage because its partner died.
    Enraged {
        enemy: usize,
    },
    /// A relic did something; the UI can flash it.
    RelicTriggered {
        relic: RelicId,
    },
    /// An effect ran where it cannot (a bug in a card or move). Debug builds panic instead;
    /// a release build says so here. Never stored: events are not part of a run log.
    Misfire {
        what: &'static str,
    },
    Victory,
    Defeat,
}
