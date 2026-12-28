//! How the run is going, or how it ended: the `RESULT` line.

use gloam_middle::session::{Outcome, Session};

/// The `RESULT` line: `Session::summary` as one line of JSON. `commands` is how many commands
/// the game has taken so far.
pub fn result(session: &Session, commands: usize) -> String {
    let s = session.summary();
    let mut json = serde_json::json!({
        "outcome": match s.outcome {
            Outcome::Won => "won",
            Outcome::Lost => "lost",
            Outcome::Ongoing => "ongoing",
        },
        "seed": s.seed.to_string(),
        "character": s.character.name(),
        "act": s.act,
        "hp": s.hp,
        "max_hp": s.max_hp,
        "deck": s.deck,
        "relics": s.relics,
        "rooms": s.rooms,
        "enemies": s.enemies,
        "elites": s.elites,
        "bosses": s.bosses,
        "score": s.score,
        "commands": commands,
    });
    if let (Some(gold), Some(object)) = (s.gold, json.as_object_mut()) {
        object.insert("gold".into(), gold.into());
    }
    format!("RESULT {json}")
}
