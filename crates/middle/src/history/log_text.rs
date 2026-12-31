//! A run's log in words, one line per decision: what a log viewer will show. ASCII only.

use crate::save::{LogBrief, RunLog};
use gloam_core::card::{CardId, CardRef};
use gloam_core::rewards::RoomKind;
use gloam_core::run::{Act, LogEntry};

fn card(id: CardId) -> String {
    CardRef::new(id).def().display_name()
}

fn target(t: Option<usize>) -> String {
    t.map_or(String::new(), |e| format!(" at enemy {}", e + 1))
}

fn act_line(a: &Act) -> String {
    match a {
        Act::Play(_, c, t) => format!("play {}{}", card(*c), target(*t)),
        Act::Discard(_, c) => format!("discard {}", card(*c)),
        Act::Burn(_, i, t) => format!("burn {}{}", i.name(), target(*t)),
        Act::DropIncense(_, i) => format!("throw away {}", i.name()),
        Act::Offered(i) => format!("take offered card {}", i + 1),
        Act::PickCard(_, c) => format!("pick {}", card(*c)),
        Act::PickIncense(_, i) => format!("pick {}", i.name()),
        Act::Keep(_, c) => format!("mark {} to keep", card(*c)),
        Act::KeepDone => "keep the marked cards".to_string(),
        Act::EndTurn => "end turn".to_string(),
    }
}

fn kind(k: RoomKind) -> &'static str {
    match k {
        RoomKind::Normal => "fight",
        RoomKind::Elite => "elite",
        RoomKind::Boss => "boss",
    }
}

/// One entry in words. A fight is one line (see [`log_lines`] for its actions).
pub fn entry_line(e: &LogEntry) -> String {
    match e {
        LogEntry::Pool(p) => format!(
            "pool: take cards {}",
            p.iter()
                .map(|i| (i + 1).to_string())
                .collect::<Vec<_>>()
                .join(", ")
        ),
        LogEntry::Boon(i) => format!("ancient: boon {}", i + 1),
        LogEntry::NextAct => "next act".to_string(),
        LogEntry::Node(n) => format!("map: go to node {n}"),
        LogEntry::LeaveRoom => "leave the room".to_string(),
        LogEntry::ReturnToRoom => "go back into the room".to_string(),
        LogEntry::RestHeal => "rest: heal".to_string(),
        LogEntry::RestUpgrade(_, c) => format!("rest: upgrade {}", card(*c)),
        LogEntry::BuyCard(i) => format!("shop: buy card {}", i + 1),
        LogEntry::BuyRelic(i) => format!("shop: buy relic {}", i + 1),
        LogEntry::BuyGray(i) => format!("shop: buy gray card {}", i + 1),
        LogEntry::BuyIncense(i) => format!("shop: buy incense {}", i + 1),
        LogEntry::Remove(_, c) => format!("shop: remove {}", card(*c)),
        LogEntry::Offer(i, _) => format!("quick shop: take offer {}", i + 1),
        LogEntry::Innate(_, c) => format!("make {} innate", card(*c)),
        LogEntry::DropIncense(s) => format!("throw away incense in slot {}", s + 1),
        LogEntry::BurnIncense(s) => format!("burn incense in slot {}", s + 1),
        LogEntry::Event(o) => format!("event: option {}", o + 1),
        LogEntry::EventPick(o, _, c) => format!("event: option {} on {}", o + 1, card(*c)),
        LogEntry::LeaveEvent => "leave the event".to_string(),
        LogEntry::TakeGold => "reward: gold".to_string(),
        LogEntry::TakeCard(i) => format!("reward: card {}", i + 1),
        LogEntry::SkipCards => "reward: skip the cards".to_string(),
        LogEntry::GoldInsteadOfCard => "reward: gold instead of a card".to_string(),
        LogEntry::TakeIncense => "reward: incense".to_string(),
        LogEntry::TakeRelic => "reward: relic".to_string(),
        LogEntry::LeaveRewards => "leave the rewards".to_string(),
        LogEntry::Fight { k, e, a, t } => format!(
            "{} {}: {} actions, {} {}",
            kind(*k),
            e.map_or("?", |e| e.name()),
            a.len(),
            t,
            if *t == 1 { "turn" } else { "turns" }
        ),
    }
}

/// The whole log as lines of text: one per decision, and for a fight its actions below it,
/// each with the turn it was done in.
pub fn log_lines(log: &RunLog) -> Vec<String> {
    let mut lines = Vec::new();
    for (n, e) in log.entries.iter().enumerate() {
        lines.push(format!("{:>4} {}", n + 1, entry_line(e)));
        if let LogEntry::Fight { a, .. } = e {
            let mut turn = 1;
            for act in a {
                lines.push(format!("       t{turn} {}", act_line(act)));
                if *act == Act::EndTurn {
                    turn += 1;
                }
            }
        }
    }
    lines
}

/// The lines of the "Run log" section of a run's detail.
pub fn brief_lines(b: &LogBrief) -> Vec<String> {
    if b.entries == 0 {
        return vec!["No log kept for this run.".to_string()];
    }
    let mut lines = vec![format!(
        "{} fights, {} turns, {} cards played",
        b.fights, b.turns, b.cards_played
    )];
    if !b.top_cards.is_empty() {
        lines.push(format!(
            "Most played: {}",
            b.top_cards
                .iter()
                .map(|(name, n)| format!("{name} x{n}"))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    lines.push(format!(
        "Replayable: {}",
        if b.replayable { "yes" } else { "no" }
    ));
    lines
}
