//! The log of what happened in a run: rooms entered, fights, and everything
//! taken or bought along the way. It is data only; the front end decides how
//! to store or show it.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum HistoryKind {
    /// A room entered. `name` is its kind (Fight, Elite, Rest, Shop, Event, Boss).
    Room,
    /// A fight ended. `name` lists the enemies it opened with; `n1` HP going
    /// in, `n2` HP coming out, `n3` turns, `n4` enemies killed; `note` is
    /// "won" or "lost".
    Fight,
    /// A boon taken from an ancient. `name` is the boon, `note` the ancient.
    Boon,
    /// Gold claimed as a reward: `n1` is the amount.
    Gold,
    /// A card taken from a reward: `n1` is 1 if it was upgraded.
    CardTaken,
    /// The card choice was left alone.
    CardSkipped,
    /// A relic taken from a reward.
    RelicTaken,
    /// A card bought: `n1` is the price, `n2` is 1 if it was upgraded.
    CardBought,
    /// A relic bought: `n1` is the price.
    RelicBought,
    /// A card removed: `n1` is the price (0 at a rest site), `note` is where
    /// ("rest" or "shop").
    CardRemoved,
    /// A card upgraded at a rest site.
    CardUpgraded,
    /// Rested: `n1` is the HP healed.
    Rest,
    /// An event room: `name` is the event, `note` what was chosen (with
    /// " (lost)" if a gamble failed).
    Event,
    /// An incense taken from a reward.
    IncenseTaken,
    /// An incense bought: `n1` is the price.
    IncenseBought,
    /// An incense thrown away unused.
    IncenseDiscarded,
}

impl HistoryKind {
    pub fn as_str(self) -> &'static str {
        match self {
            HistoryKind::Room => "room",
            HistoryKind::Fight => "fight",
            HistoryKind::Boon => "boon",
            HistoryKind::Gold => "gold",
            HistoryKind::CardTaken => "card_taken",
            HistoryKind::CardSkipped => "card_skipped",
            HistoryKind::RelicTaken => "relic_taken",
            HistoryKind::CardBought => "card_bought",
            HistoryKind::RelicBought => "relic_bought",
            HistoryKind::CardRemoved => "card_removed",
            HistoryKind::CardUpgraded => "card_upgraded",
            HistoryKind::Rest => "rest",
            HistoryKind::Event => "event",
            HistoryKind::IncenseTaken => "incense_taken",
            HistoryKind::IncenseBought => "incense_bought",
            HistoryKind::IncenseDiscarded => "incense_discarded",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct HistoryEntry {
    pub act: u32,
    /// The floor of the room it happened in (1-based; 0 before the first).
    pub floor: u32,
    pub kind: HistoryKind,
    pub name: String,
    pub n1: i64,
    pub n2: i64,
    pub n3: i64,
    pub n4: i64,
    pub note: String,
}

impl HistoryEntry {
    /// An entry with no numbers; the run fills in the act and floor.
    pub fn new(kind: HistoryKind, name: impl Into<String>) -> HistoryEntry {
        HistoryEntry {
            act: 0,
            floor: 0,
            kind,
            name: name.into(),
            n1: 0,
            n2: 0,
            n3: 0,
            n4: 0,
            note: String::new(),
        }
    }

    pub fn nums(mut self, n1: i64, n2: i64) -> HistoryEntry {
        self.n1 = n1;
        self.n2 = n2;
        self
    }

    pub fn note(mut self, note: impl Into<String>) -> HistoryEntry {
        self.note = note.into();
        self
    }
}
