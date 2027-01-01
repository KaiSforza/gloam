//! Frozen fixtures for what is stored: a saved run, the history, and the names of the ids.
//!
//! The files are in `fixtures/`. They were written once, by a scratch test (seed `K7QM-X2PA`,
//! a run one fight in; a history of two lost runs), and must not be regenerated to make a
//! failure go away. Two rules: the frozen text must still decode, and every value in it
//! must still come out of the encoder unchanged. A new field with `#[serde(default)]` is
//! fine (old saves stay readable; the encoder writes one more key, which is ignored here).
//! A failure means a field was renamed, removed or changed: add a serde alias for the old
//! name, or (if old saves cannot be read) bump `SAVE_VERSION` or `HISTORY_VERSION`.
//! Names may be added to `id_names.txt`, never removed.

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
fn the_frozen_save_decodes_and_keeps_every_value_when_encoded() {
    let saved = SavedRun::read(SAVE).expect("the frozen save is still readable");
    assert_eq!(
        saved.version, SAVE_VERSION,
        "a new SAVE_VERSION needs a new fixture"
    );
    let again = serde_json::to_value(&saved).unwrap();
    assert!(
        is_subset(&without_note(SAVE), &again),
        "a stored value changed or went missing: alias the old name, do not regenerate"
    );
}

#[test]
fn the_frozen_history_decodes_and_keeps_every_value_when_encoded() {
    let runs = decode_history(HISTORY).expect("the frozen history is still readable");
    assert_eq!(runs.len(), 2);
    assert_eq!((runs[0].id, runs[1].id), (1, 2));
    // Stamps ride along in the summaries.
    assert!(runs.iter().all(|r| !r.rules.is_empty() && r.rules_rev >= 1));
    let again: Value = serde_json::from_str(&encode_history(&runs).unwrap()).unwrap();
    assert!(is_subset(&without_note(HISTORY), &again));
}

/// Whether everything in `old` is in `new` with the same value: objects may have more keys,
/// arrays and scalars must be equal (objects inside arrays follow the same rule).
fn is_subset(old: &Value, new: &Value) -> bool {
    match (old, new) {
        (Value::Object(o), Value::Object(n)) => o
            .iter()
            .all(|(k, v)| n.get(k).is_some_and(|nv| is_subset(v, nv))),
        (Value::Array(o), Value::Array(n)) => {
            o.len() == n.len() && o.iter().zip(n).all(|(a, b)| is_subset(a, b))
        }
        _ => old == new,
    }
}

#[test]
fn the_subset_rule_allows_new_keys_and_nothing_else() {
    let old: Value = serde_json::from_str(r#"{"a":1,"b":[{"c":2}]}"#).unwrap();
    let with_new_key: Value = serde_json::from_str(r#"{"a":1,"b":[{"c":2,"d":3}],"e":0}"#).unwrap();
    let changed: Value = serde_json::from_str(r#"{"a":1,"b":[{"c":3}]}"#).unwrap();
    let renamed: Value = serde_json::from_str(r#"{"a":1,"b":[{"x":2}]}"#).unwrap();
    assert!(is_subset(&old, &with_new_key));
    assert!(!is_subset(&old, &changed));
    assert!(!is_subset(&old, &renamed));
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
