//! The combat event log. The engine emits these; the UI animates from them.
//! Logic never depends on rendering, and rendering never mutates state.

use crate::card::Card;
use crate::enemy::EnemyMove;
use crate::relic::RelicId;
use crate::status::Status;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
    /// A card was created during the fight (into hand, or the discard pile
    /// if the hand was full).
    CardAdded {
        card: Card,
    },
    /// A Power did something; the UI can flash it.
    PowerTriggered {
        status: Status,
    },
    EnergyChanged {
        energy: i32,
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
    /// A relic did something; the UI can flash it.
    RelicTriggered {
        relic: RelicId,
    },
    Victory,
    Defeat,
}
