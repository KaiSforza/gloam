//! What the history says of one run, in words, for a screen to lay out.

use super::format_date;
use crate::save::RunSummary;
use gloam_core::run::RunMode;
use gloam_core::score::format_time;

#[derive(Clone, Debug)]
pub struct RunDetail {
    /// "Victory" or "Died".
    pub result: &'static str,
    pub won: bool,
    /// The label and value of each fact: when it ended, how long, how far, what was killed.
    pub facts: Vec<(&'static str, String)>,
    /// The score's breakdown: label, detail, points.
    pub score: Vec<(String, String, String)>,
    pub total: String,
    pub relics_title: String,
    pub relics: String,
    pub deck_title: String,
    pub deck: String,
    /// The "Run log" section: what the log holds, and whether it can be replayed.
    pub log: Vec<String>,
}

/// "Cut x5, Shroud x4, Sting+": the deck as names with counts.
pub fn deck_text(deck: &[(String, bool)]) -> String {
    let mut counted: Vec<(String, usize)> = Vec::new();
    for (name, up) in deck {
        let label = if *up {
            format!("{name}+")
        } else {
            name.clone()
        };
        match counted.iter_mut().find(|(l, _)| *l == label) {
            Some((_, n)) => *n += 1,
            None => counted.push((label, 1)),
        }
    }
    counted
        .into_iter()
        .map(|(l, n)| if n > 1 { format!("{l} x{n}") } else { l })
        .collect::<Vec<_>>()
        .join(", ")
}

/// The words for a kept run.
pub fn run_detail(run: &RunSummary) -> RunDetail {
    let mut facts = vec![
        ("Finished", format!("{} UTC", format_date(run.finished_at))),
        ("Time", format_time(run.secs)),
        ("Reached", format!("act {}, {} rooms", run.act, run.rooms)),
        (
            "Killed",
            format!(
                "{} enemies, {} elites, {} bosses",
                run.enemies, run.elites, run.bosses
            ),
        ),
        ("HP", format!("{}/{}", run.hp.max(0), run.max_hp)),
    ];
    // Gold is not used in Quick Play; its runs are marked instead.
    if run.mode == RunMode::Quick {
        facts.insert(0, ("Mode", "Quick Play".to_string()));
    } else {
        facts.push(("Gold", run.gold.to_string()));
    }
    RunDetail {
        result: if run.won { "Victory" } else { "Died" },
        won: run.won,
        facts,
        score: run
            .lines
            .iter()
            .map(|(l, d, p)| (l.clone(), d.clone(), p.to_string()))
            .collect(),
        total: run.score.to_string(),
        relics_title: format!("Relics ({})", run.relics.len()),
        relics: if run.relics.is_empty() {
            "none".to_string()
        } else {
            run.relics.join(", ")
        },
        deck_title: format!("Deck ({})", run.deck.len()),
        deck: deck_text(&run.deck),
        log: super::brief_lines(&run.log),
    }
}

/// The cells of one line of the history list.
#[derive(Clone, Debug)]
pub struct RunRow {
    pub date: String,
    /// "Won" or "Died".
    pub result: &'static str,
    pub won: bool,
    pub score: String,
    pub time: String,
    pub act: String,
    pub rooms: String,
    /// The seed, with a mark after it for a Quick Play run.
    pub seed: String,
}

/// The words for one line of the history list.
pub fn run_row(run: &RunSummary) -> RunRow {
    RunRow {
        date: format_date(run.finished_at),
        result: if run.won { "Won" } else { "Died" },
        won: run.won,
        score: run.score.to_string(),
        time: format_time(run.secs),
        act: run.act.to_string(),
        rooms: run.rooms.to_string(),
        seed: format!(
            "{}{}",
            run.seed,
            if run.mode == RunMode::Quick {
                "  Quick"
            } else {
                ""
            }
        ),
    }
}

/// What the history says when it lists nothing, with `kept` runs in the store.
pub fn empty_text(kept: usize) -> &'static str {
    if kept == 0 {
        "No runs yet. A run is kept when it ends."
    } else {
        "No run matches these filters. Press x to clear them."
    }
}

/// "3 of 12   (40 kept in all)": where the cursor is among the `shown` runs.
pub fn position_text(cursor: usize, shown: usize, kept: usize) -> String {
    format!(
        "{} of {shown}   ({kept} kept in all)",
        (cursor + 1).min(shown)
    )
}
