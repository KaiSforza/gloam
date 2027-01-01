//! Frozen fixtures for what is stored: a saved run, the history, and the names of the ids.
//!
//! The files are in `fixtures/`. They were written once, by a scratch test (seed `K7QM-X2PA`,
//! a run one fight in; a history of two lost runs), and must not be regenerated to make a
//! failure go away: a failure here means a stored format changed. Bump `SAVE_VERSION` (or
//! `HISTORY_VERSION`), or add a serde alias for the old name. Names may be added to
//! `id_names.txt`, never removed.

use gloam_core::card::CardId;
use gloam_core::character::Character;
use gloam_core::encounter::EncounterId;
use gloam_core::event_room::EventId;
use gloam_core::incense::IncenseId;
use gloam_core::relic::RelicId;
use gloam_middle::json_storage::{decode_history, encode_history};
use gloam_middle::save::{SAVE_VERSION, SavedRun};
use serde_json::Value;

const SAVE: &str = include_str!("fixtures/save_v8.json");
const HISTORY: &str = include_str!("fixtures/history_v1.json");
const NAMES: &str = include_str!("fixtures/id_names.txt");

/// The fixture's JSON without its `_note`.
fn without_note(text: &str) -> Value {
    let mut value: Value = serde_json::from_str(text).unwrap();
    assert!(value.as_object_mut().unwrap().remove("_note").is_some());
    value
}

#[test]
fn the_frozen_save_decodes_and_encodes_to_the_same_json() {
    let saved = SavedRun::read(SAVE).expect("the frozen save is still readable");
    assert_eq!(
        saved.version, SAVE_VERSION,
        "a new SAVE_VERSION needs a new fixture"
    );
    assert_eq!(serde_json::to_value(&saved).unwrap(), without_note(SAVE));
}

#[test]
fn the_frozen_history_decodes_and_encodes_to_the_same_json() {
    let runs = decode_history(HISTORY).expect("the frozen history is still readable");
    assert_eq!(runs.len(), 2);
    assert_eq!((runs[0].id, runs[1].id), (1, 2));
    // Stamps ride along in the summaries.
    assert!(runs.iter().all(|r| !r.rules.is_empty() && r.rules_rev >= 1));
    let again: Value = serde_json::from_str(&encode_history(&runs).unwrap()).unwrap();
    assert_eq!(again, without_note(HISTORY));
}

/// Every `<kind> <name>` of the file is still a name of that kind.
fn still_reads<T: serde::de::DeserializeOwned>(kind: &str) -> usize {
    let mut seen = 0;
    for line in NAMES
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let Some((k, name)) = line.split_once(' ') else {
            panic!("bad line {line:?}");
        };
        if k == kind {
            let value = Value::String(name.to_string());
            assert!(
                serde_json::from_value::<T>(value).is_ok(),
                "{kind} {name} is no longer a name: add an alias, do not drop it"
            );
            seen += 1;
        }
    }
    seen
}

#[test]
fn every_frozen_id_name_still_reads() {
    // At least as many as the first time (the counts of when the file was written).
    assert!(still_reads::<CardId>("Card") >= 110);
    assert!(still_reads::<RelicId>("Relic") >= 84);
    assert!(still_reads::<EncounterId>("Encounter") >= 53);
    assert!(still_reads::<IncenseId>("Incense") >= 14);
    assert!(still_reads::<EventId>("Event") >= 13);
    assert!(still_reads::<Character>("Character") >= 3);
    // Nothing in the file is of a kind nobody checks.
    let kinds = [
        "Card",
        "Relic",
        "Encounter",
        "Incense",
        "Event",
        "Character",
    ];
    for line in NAMES
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        assert!(
            kinds.iter().any(|k| line.starts_with(&format!("{k} "))),
            "{line}"
        );
    }
}
