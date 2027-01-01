//! The compact form of a run's log: it must give back the log it was made from.

use super::replay_tests::bot_with;
use super::*;
use crate::run::log_codec::*;

/// Runs that go all the way, with a head start so that they win: long logs.
fn long_runs() -> Vec<(Seed, Character, RunMode, Run)> {
    let mut out = Vec::new();
    for character in Character::ALL {
        for mode in [RunMode::Normal, RunMode::Quick] {
            for n in 1..=3u64 {
                let seed = Seed::from_bits(n * 104_729);
                let run = bot_with(seed, character, mode, true, 5000);
                out.push((seed, character, mode, run));
            }
        }
    }
    out
}

/// Every kind of entry and act, with small and large numbers.
fn every_kind() -> Vec<LogEntry> {
    let big = 1usize << 40;
    vec![
        LogEntry::Pool(vec![]),
        LogEntry::Pool(vec![0, 2, 4, big]),
        LogEntry::Boon(2),
        LogEntry::NextAct,
        LogEntry::Node(big),
        LogEntry::LeaveRoom,
        LogEntry::ReturnToRoom,
        LogEntry::RestHeal,
        LogEntry::RestUpgrade(7, CardId::Cut),
        LogEntry::BuyCard(1),
        LogEntry::BuyRelic(2),
        LogEntry::BuyGray(3),
        LogEntry::BuyIncense(0),
        LogEntry::Remove(12, CardId::Shroud),
        LogEntry::Offer(3, None),
        LogEntry::Offer(0, Some(0)),
        LogEntry::Offer(1, Some(40)),
        LogEntry::Innate(2, CardId::Cut),
        LogEntry::DropIncense(2),
        LogEntry::BurnIncense(1),
        LogEntry::Event(1),
        LogEntry::EventPick(0, 9, CardId::Cut),
        LogEntry::LeaveEvent,
        LogEntry::TakeGold,
        LogEntry::TakeCard(2),
        LogEntry::SkipCards,
        LogEntry::GoldInsteadOfCard,
        LogEntry::TakeIncense,
        LogEntry::TakeRelic,
        LogEntry::LeaveRewards,
        LogEntry::Fight {
            k: RoomKind::Normal,
            e: None,
            a: vec![],
            t: 0,
        },
        LogEntry::Fight {
            k: RoomKind::Boss,
            e: Some(EncounterId::LeechPair),
            a: vec![
                Act::Play(0, CardId::Cut, None),
                Act::Play(9, CardId::Shroud, Some(0)),
                Act::Play(3, CardId::Cut, Some(3)),
                Act::Play(2, CardId::Cut, Some(30)),
                Act::Discard(1, CardId::Cut),
                Act::Burn(0, IncenseId::Stone, None),
                Act::Burn(2, IncenseId::Stone, Some(2)),
                Act::DropIncense(1, IncenseId::Stone),
                Act::Offered(2),
                Act::PickCard(4, CardId::Shroud),
                Act::PickIncense(1, IncenseId::Stone),
                Act::Keep(0, CardId::Cut),
                Act::Keep(9, CardId::Shroud),
                Act::KeepDone,
                Act::EndTurn,
            ],
            t: u32::MAX,
        },
        LogEntry::Fight {
            k: RoomKind::Elite,
            e: Some(EncounterId::LeechPair),
            a: vec![Act::EndTurn],
            t: 1,
        },
    ]
}

#[test]
fn the_names_in_a_log_are_the_ids_serde_names() {
    assert!(names_are_serde_names());
}

/// A log written before Pin: one fight of two plain end-of-turns (no names, so the table is
/// empty). Its bytes must keep meaning what they meant.
const BEFORE_PIN: [u8; 10] = [CODEC_VERSION, 0, 1, 27, 0, 0, 2, 2, 7, 7];

#[test]
fn a_log_from_before_pin_still_reads_and_is_written_byte_for_byte() {
    let want = vec![LogEntry::Fight {
        k: RoomKind::Normal,
        e: None,
        a: vec![Act::EndTurn, Act::EndTurn],
        t: 2,
    }];
    assert_eq!(decode(&BEFORE_PIN).unwrap(), want);
    assert_eq!(encode(&want), BEFORE_PIN);
    assert_eq!(unpack(&pack(&want)).unwrap(), want);
}

/// A log that names a card, an encounter and an incense, as its codec wrote it when this
/// fixture was made. If this fails, a name or a tag changed: bump `CODEC_VERSION` or add an
/// alias; do not regenerate.
fn named_log() -> Vec<LogEntry> {
    vec![
        LogEntry::Fight {
            k: RoomKind::Elite,
            e: Some(EncounterId::LeechPair),
            a: vec![
                Act::Play(0, CardId::Cut, None),
                Act::Burn(1, IncenseId::Stone, None),
                Act::EndTurn,
            ],
            t: 1,
        },
        LogEntry::RestUpgrade(2, CardId::Shroud),
    ]
}

const NAMED_LOG_BYTES: [u8; 46] = [
    1, 4, 9, 76, 101, 101, 99, 104, 80, 97, 105, 114, 3, 67, 117, 116, 5, 83, 116, 111, 110, 101,
    6, 83, 104, 114, 111, 117, 100, 2, 27, 1, 1, 0, 1, 3, 0, 0, 1, 2, 1, 2, 7, 7, 2, 3,
];

#[test]
fn a_log_that_names_things_is_its_frozen_bytes() {
    let log = named_log();
    assert_eq!(encode(&log), NAMED_LOG_BYTES, "{:?}", encode(&log));
    assert_eq!(decode(&NAMED_LOG_BYTES).unwrap(), log);
}

#[test]
fn the_acts_of_pin_are_their_own_bytes_and_unknown_ones_are_refused() {
    let log = vec![LogEntry::Fight {
        k: RoomKind::Normal,
        e: None,
        a: vec![Act::Keep(3, CardId::Cut), Act::KeepDone, Act::EndTurn],
        t: 1,
    }];
    let raw = encode(&log);
    assert_eq!(decode(&raw).unwrap(), log);
    assert!(raw.ends_with(&[7 | 1 << 3, 3, 0, 7 | 2 << 3, 7]), "{raw:?}");
    // The end of a turn is still the byte it always was, and an act nobody knows is refused.
    let mut bad = BEFORE_PIN;
    bad[9] = 7 | 31 << 3;
    assert!(decode(&bad).is_err());
}

#[test]
fn every_kind_of_entry_survives_each_form() {
    let log = every_kind();
    assert_eq!(decode(&encode(&log)).unwrap(), log);
    assert_eq!(unpack(&pack(&log)).unwrap(), log);
    assert_eq!(from_text(&to_text(&log)).unwrap(), log);
    assert_eq!(decode(&encode(&[])).unwrap(), vec![]);
    assert_eq!(unpack(&pack(&[])).unwrap(), vec![]);
}

#[test]
fn the_logs_of_real_runs_survive_each_form_and_replay_to_the_same_run() {
    for (seed, character, mode, run) in long_runs() {
        let who = format!("{character:?} {mode:?} {seed}");
        assert_eq!(decode(&encode(&run.log)).unwrap(), run.log, "{who}");
        assert_eq!(unpack(&pack(&run.log)).unwrap(), run.log, "{who}");
        let back = from_text(&to_text(&run.log)).unwrap();
        assert_eq!(back, run.log, "{who}");
        let mut replayer = Replayer::new(seed, character, mode, &back);
        replayer.run.hp += 5000;
        replayer.run.max_hp += 5000;
        while replayer.step().unwrap().is_some() {}
        assert_eq!(
            serde_json::to_value(&run).unwrap(),
            serde_json::to_value(&replayer.run).unwrap(),
            "{who}"
        );
    }
}

#[test]
fn a_log_takes_a_small_fraction_of_its_json() {
    for (_, character, mode, run) in long_runs() {
        let json = serde_json::to_string(&run.log).unwrap().len();
        let raw = encode(&run.log).len();
        let packed = pack(&run.log).len();
        let text = to_text(&run.log).len();
        let t = std::time::Instant::now();
        for _ in 0..50 {
            std::hint::black_box(pack(&run.log));
        }
        let pack_us = t.elapsed().as_micros() / 50;
        println!(
            "SIZE {mode:?} {character:?} json {json} raw {raw} packed {packed} text {text} pack {pack_us}us"
        );
        assert!(raw * 3 < json, "{raw} of {json}");
        assert!(packed < raw, "{packed} of {raw}");
        assert!(text * 5 < json * 2, "{text} of {json}");
    }
}

#[test]
fn a_huge_count_with_a_short_body_is_refused_quickly() {
    // No names, then an entry count of 2^49 with nothing after it.
    let mut bytes = vec![CODEC_VERSION, 0];
    bytes.extend([0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x01]);
    assert!(decode(&bytes).is_err());
}

#[test]
fn room_reserved_for_a_log_is_capped_whatever_the_count() {
    // A count passes the check against the bytes left, but each entry is far bigger than
    // its byte: what is reserved up front must stay small.
    assert_eq!(up_front(0), 0);
    assert_eq!(up_front(10), 10);
    assert_eq!(up_front(1 << 23), 1024);
    assert_eq!(up_front(usize::MAX), 1024);
}

#[test]
fn bytes_that_are_not_a_log_are_refused_without_a_panic() {
    let log = every_kind();
    let raw = encode(&log);
    // Every cut of the codec's bytes is refused.
    for n in 0..raw.len() {
        assert!(decode(&raw[..n]).is_err(), "raw cut at {n}");
    }
    // Every cut and every flipped bit of the packed form is refused or reads as something
    // else, and none of them panics.
    let packed = pack(&log);
    for n in 0..packed.len() {
        assert!(unpack(&packed[..n]).is_err(), "packed cut at {n}");
    }
    for at in 0..packed.len() {
        for bit in 0..8 {
            let mut bad = packed.clone();
            bad[at] ^= 1 << bit;
            let _ = unpack(&bad);
            let mut bad = raw.get(at).map(|_| raw.clone()).unwrap_or_default();
            if let Some(b) = bad.get_mut(at) {
                *b ^= 1 << bit;
            }
            let _ = decode(&bad);
        }
    }
    // Rubbish, a wrong version, an unknown tag, and counts that promise more than there is.
    for bytes in [
        &[][..],
        &[0xff],
        &[CODEC_VERSION],
        &[CODEC_VERSION, 0, 1, 99],
        &[
            CODEC_VERSION,
            0,
            0xff,
            0xff,
            0xff,
            0xff,
            0xff,
            0xff,
            0xff,
            0xff,
            0xff,
            0x7f,
        ],
        &[CODEC_VERSION, 1, 3, b'C', b'u', b't', 1, E_BOON_FOR_TEST],
        &[CODEC_VERSION, 1, 200, 1],
        &[0xA1, 1, 2, 3],
        &[0xA0],
        &[0x77, 1, 2],
    ] {
        assert!(decode(bytes).is_err() || unpack(bytes).is_err());
        let _ = unpack(bytes);
    }
    // A name the game does not know is refused, not guessed.
    let mut unknown = vec![CODEC_VERSION, 1, 4];
    unknown.extend(b"Nope");
    unknown.extend([1, 8 + 19, 0, 0]);
    assert!(decode(&unknown).is_err());
    // A made-up pack that inflates to more than a log may.
    let huge = miniz_oxide::deflate::compress_to_vec(&vec![0u8; 20 << 20], 1);
    let mut bomb = vec![0xA1];
    bomb.extend(huge);
    assert!(unpack(&bomb).is_err());
    assert!(from_text("not base64!").is_err());
}

const E_BOON_FOR_TEST: u8 = 1;

#[test]
fn base64_round_trips_every_length() {
    for len in 0..40usize {
        let bytes: Vec<u8> = (0..len).map(|i| (i * 37 + 11) as u8).collect();
        let text = to_base64(&bytes);
        assert!(text.is_ascii() && !text.contains('='));
        assert_eq!(from_base64(&text).unwrap(), bytes, "{len}");
    }
    assert_eq!(to_base64(b"Man"), "TWFu");
    assert_eq!(from_base64("TWE=").unwrap(), b"Ma");
}
