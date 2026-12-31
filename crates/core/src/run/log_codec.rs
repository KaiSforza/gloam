//! A run's log as a few bytes.
//!
//! JSON, even with short names, is 20 to 30 KB for a whole run, and the log is in every
//! autosave. Two stages make it small:
//!
//! 1. [`encode`] writes the entries as bytes: a tag per entry, numbers as varints, and the
//!    card, incense and encounter ids as indexes into a table of their names at the start of
//!    the log. A name is written once per log, so renaming or adding a variant can never
//!    shift what an old log means (the decoder looks every name up and refuses one it does
//!    not know). The first byte is the codec version.
//! 2. [`pack`] deflates those bytes (`miniz_oxide`, pure Rust, so it builds for the browser)
//!    when that is smaller. The first byte of a packed log tells which it is.
//!
//! [`decode`] and [`unpack`] never panic on bad bytes: they give an [`CodecError`].
//!
//! The text forms ([`to_text`], [`from_text`]) wrap the packed bytes in base64, for JSON.

use super::record::{Act, LogEntry};
use crate::card::CardId;
use crate::encounter::EncounterId;
use crate::incense::IncenseId;
use crate::rewards::RoomKind;
use serde::Deserialize;
use serde::de::IntoDeserializer;
use std::collections::HashMap;

/// The codec's version, the first byte of [`encode`]'s output.
pub const CODEC_VERSION: u8 = 1;
/// First byte of a [`pack`]ed log that is the codec's bytes as they are.
const PACKED_RAW: u8 = 0xA0;
/// First byte of a [`pack`]ed log that is the codec's bytes, deflated.
const PACKED_DEFLATED: u8 = 0xA1;
/// The most a packed log may inflate to: far more than a run's log, and a bound on a bad one.
const MAX_INFLATED: usize = 8 << 20;
/// Deflate effort: the log is small, so a good level is cheap.
const LEVEL: u8 = 6;
/// The most entries the decoder reserves room for before it has read them.
const MAX_UP_FRONT: usize = 1024;
/// The largest target code: an act has five bits for it (0 is none).
const MAX_TARGET: u8 = 31;

/// Why bytes are not a log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodecError(pub String);

impl std::fmt::Display for CodecError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "bad run log: {}", self.0)
    }
}

impl std::error::Error for CodecError {}

fn bad<T>(why: impl Into<String>) -> Result<T, CodecError> {
    Err(CodecError(why.into()))
}

// ---- entry tags: never renumber, only add -----------------------------------------------

const E_POOL: u8 = 0;
const E_BOON: u8 = 1;
const E_NEXT_ACT: u8 = 2;
const E_NODE: u8 = 3;
const E_LEAVE_ROOM: u8 = 4;
const E_RETURN: u8 = 5;
const E_REST_HEAL: u8 = 6;
const E_REST_UPGRADE: u8 = 7;
const E_BUY_CARD: u8 = 8;
const E_BUY_RELIC: u8 = 9;
const E_BUY_GRAY: u8 = 10;
const E_BUY_INCENSE: u8 = 11;
const E_REMOVE: u8 = 12;
const E_OFFER: u8 = 13;
const E_INNATE: u8 = 14;
const E_DROP_INCENSE: u8 = 15;
const E_BURN_INCENSE: u8 = 16;
const E_EVENT: u8 = 17;
const E_EVENT_PICK: u8 = 18;
const E_LEAVE_EVENT: u8 = 19;
const E_TAKE_GOLD: u8 = 20;
const E_TAKE_CARD: u8 = 21;
const E_SKIP: u8 = 22;
const E_GOLD_INSTEAD: u8 = 23;
const E_TAKE_INCENSE: u8 = 24;
const E_TAKE_RELIC: u8 = 25;
const E_LEAVE_REWARDS: u8 = 26;
const E_FIGHT: u8 = 27;

// ---- act tags (the low 3 bits of an act's first byte; the rest is its target) ------------

const A_PLAY: u8 = 0;
const A_DISCARD: u8 = 1;
const A_BURN: u8 = 2;
const A_DROP_INCENSE: u8 = 3;
const A_OFFERED: u8 = 4;
const A_PICK_CARD: u8 = 5;
const A_PICK_INCENSE: u8 = 6;
/// The last tag is the one that has the less common acts under it: the rest of the byte
/// (above the 3 tag bits) says which. 0 is the end of the turn, as it always was.
const A_MORE: u8 = 7;
const M_END_TURN: u8 = 0;
const M_KEEP: u8 = 1;
const M_KEEP_DONE: u8 = 2;

// ---- names -----------------------------------------------------------------------------

/// The name a unit variant is kept under: its name in the code, which is its serde name too
/// (a test checks it for every id).
fn name_of<T: std::fmt::Debug>(id: &T) -> String {
    format!("{id:?}")
}

fn from_name<T: for<'de> Deserialize<'de>>(name: &str) -> Option<T> {
    let d: serde::de::value::StrDeserializer<'_, serde::de::value::Error> =
        name.into_deserializer();
    T::deserialize(d).ok()
}

// ---- writing ---------------------------------------------------------------------------

#[derive(Default)]
struct Writer {
    body: Vec<u8>,
    names: Vec<String>,
    index: HashMap<String, usize>,
}

impl Writer {
    fn byte(&mut self, b: u8) {
        self.body.push(b);
    }

    fn num(&mut self, mut n: u64) {
        while n >= 0x80 {
            self.body.push((n as u8 & 0x7f) | 0x80);
            n >>= 7;
        }
        self.body.push(n as u8);
    }

    fn size(&mut self, n: usize) {
        self.num(n as u64);
    }

    fn name(&mut self, name: String) {
        let next = self.names.len();
        let at = *self.index.entry(name.clone()).or_insert(next);
        if at == next {
            self.names.push(name);
        }
        self.size(at);
    }

    fn card(&mut self, id: CardId) {
        self.name(name_of(&id));
    }

    fn incense(&mut self, id: IncenseId) {
        self.name(name_of(&id));
    }

    /// 0 for none, else one more than the enemy.
    fn target(t: Option<usize>) -> u8 {
        debug_assert!(t.is_none_or(|e| e < MAX_TARGET as usize));
        t.map_or(0, |e| (e as u8).saturating_add(1).min(MAX_TARGET))
    }

    fn act(&mut self, act: &Act) {
        match *act {
            Act::Play(h, c, t) => {
                self.byte(A_PLAY | Self::target(t) << 3);
                self.size(h);
                self.card(c);
            }
            Act::Discard(h, c) => {
                self.byte(A_DISCARD);
                self.size(h);
                self.card(c);
            }
            Act::Burn(s, i, t) => {
                self.byte(A_BURN | Self::target(t) << 3);
                self.size(s);
                self.incense(i);
            }
            Act::DropIncense(s, i) => {
                self.byte(A_DROP_INCENSE);
                self.size(s);
                self.incense(i);
            }
            Act::Offered(i) => {
                self.byte(A_OFFERED);
                self.size(i);
            }
            Act::PickCard(h, c) => {
                self.byte(A_PICK_CARD);
                self.size(h);
                self.card(c);
            }
            Act::PickIncense(s, i) => {
                self.byte(A_PICK_INCENSE);
                self.size(s);
                self.incense(i);
            }
            Act::EndTurn => self.byte(A_MORE | M_END_TURN << 3),
            Act::Keep(h, c) => {
                self.byte(A_MORE | M_KEEP << 3);
                self.size(h);
                self.card(c);
            }
            Act::KeepDone => self.byte(A_MORE | M_KEEP_DONE << 3),
        }
    }

    fn entry(&mut self, e: &LogEntry) {
        match e {
            LogEntry::Pool(p) => {
                self.byte(E_POOL);
                self.size(p.len());
                p.iter().for_each(|&i| self.size(i));
            }
            LogEntry::Boon(i) => self.one(E_BOON, *i),
            LogEntry::NextAct => self.byte(E_NEXT_ACT),
            LogEntry::Node(n) => self.one(E_NODE, *n),
            LogEntry::LeaveRoom => self.byte(E_LEAVE_ROOM),
            LogEntry::ReturnToRoom => self.byte(E_RETURN),
            LogEntry::RestHeal => self.byte(E_REST_HEAL),
            LogEntry::RestUpgrade(i, c) => self.indexed_card(E_REST_UPGRADE, *i, *c),
            LogEntry::BuyCard(i) => self.one(E_BUY_CARD, *i),
            LogEntry::BuyRelic(i) => self.one(E_BUY_RELIC, *i),
            LogEntry::BuyGray(i) => self.one(E_BUY_GRAY, *i),
            LogEntry::BuyIncense(i) => self.one(E_BUY_INCENSE, *i),
            LogEntry::Remove(i, c) => self.indexed_card(E_REMOVE, *i, *c),
            LogEntry::Offer(i, d) => {
                self.byte(E_OFFER);
                self.size(*i);
                self.size(d.map_or(0, |d| d + 1));
            }
            LogEntry::Innate(i, c) => self.indexed_card(E_INNATE, *i, *c),
            LogEntry::DropIncense(s) => self.one(E_DROP_INCENSE, *s),
            LogEntry::BurnIncense(s) => self.one(E_BURN_INCENSE, *s),
            LogEntry::Event(o) => self.one(E_EVENT, *o),
            LogEntry::EventPick(o, i, c) => {
                self.byte(E_EVENT_PICK);
                self.size(*o);
                self.size(*i);
                self.card(*c);
            }
            LogEntry::LeaveEvent => self.byte(E_LEAVE_EVENT),
            LogEntry::TakeGold => self.byte(E_TAKE_GOLD),
            LogEntry::TakeCard(i) => self.one(E_TAKE_CARD, *i),
            LogEntry::SkipCards => self.byte(E_SKIP),
            LogEntry::GoldInsteadOfCard => self.byte(E_GOLD_INSTEAD),
            LogEntry::TakeIncense => self.byte(E_TAKE_INCENSE),
            LogEntry::TakeRelic => self.byte(E_TAKE_RELIC),
            LogEntry::LeaveRewards => self.byte(E_LEAVE_REWARDS),
            LogEntry::Fight { k, e, a, t } => {
                self.byte(E_FIGHT);
                self.byte(match k {
                    RoomKind::Normal => 0,
                    RoomKind::Elite => 1,
                    RoomKind::Boss => 2,
                });
                match e {
                    None => self.byte(0),
                    Some(e) => {
                        // 1 says there is a group; its name follows.
                        self.byte(1);
                        self.name(name_of(e));
                    }
                }
                self.num(u64::from(*t));
                self.size(a.len());
                a.iter().for_each(|act| self.act(act));
            }
        }
    }

    fn one(&mut self, tag: u8, n: usize) {
        self.byte(tag);
        self.size(n);
    }

    fn indexed_card(&mut self, tag: u8, i: usize, c: CardId) {
        self.byte(tag);
        self.size(i);
        self.card(c);
    }
}

/// The log as bytes: the version, the table of names, then the entries.
pub fn encode(log: &[LogEntry]) -> Vec<u8> {
    let mut w = Writer::default();
    w.size(log.len());
    log.iter().for_each(|e| w.entry(e));
    let mut out = vec![CODEC_VERSION];
    let mut table = Writer::default();
    table.size(w.names.len());
    out.extend(table.body);
    for name in &w.names {
        let mut len = Writer::default();
        len.size(name.len());
        out.extend(len.body);
        out.extend(name.as_bytes());
    }
    out.extend(w.body);
    out
}

// ---- reading ---------------------------------------------------------------------------

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
    names: Vec<String>,
}

impl Reader<'_> {
    fn byte(&mut self) -> Result<u8, CodecError> {
        let b = *self
            .bytes
            .get(self.at)
            .ok_or(CodecError("cut short".into()))?;
        self.at += 1;
        Ok(b)
    }

    fn num(&mut self) -> Result<u64, CodecError> {
        let mut n = 0u64;
        for shift in (0..70).step_by(7) {
            let b = self.byte()?;
            if shift == 63 && b > 1 {
                return bad("a number is too big");
            }
            n |= u64::from(b & 0x7f) << shift;
            if b & 0x80 == 0 {
                return Ok(n);
            }
        }
        bad("a number is too long")
    }

    fn size(&mut self) -> Result<usize, CodecError> {
        usize::try_from(self.num()?).or(bad("a number is too big"))
    }

    /// A count of things that each take at least `each` bytes: it can't be more than what is
    /// left, so a bad count can't ask for a huge allocation.
    fn count(&mut self, each: usize) -> Result<usize, CodecError> {
        let n = self.size()?;
        if n.saturating_mul(each) > self.bytes.len() - self.at {
            return bad("a count is more than there is");
        }
        Ok(n)
    }

    fn name<T: for<'de> Deserialize<'de>>(&mut self) -> Result<T, CodecError> {
        let i = self.size()?;
        let name = self
            .names
            .get(i)
            .ok_or(CodecError(format!("no name {i}")))?;
        from_name(name).ok_or(CodecError(format!("unknown name {name:?}")))
    }

    fn card(&mut self) -> Result<CardId, CodecError> {
        self.name()
    }

    fn incense(&mut self) -> Result<IncenseId, CodecError> {
        self.name()
    }

    fn target(code: u8) -> Option<usize> {
        (code != 0).then(|| usize::from(code) - 1)
    }

    fn act(&mut self) -> Result<Act, CodecError> {
        let first = self.byte()?;
        let target = Self::target(first >> 3);
        Ok(match first & 7 {
            A_PLAY => Act::Play(self.size()?, self.card_after()?, target),
            A_DISCARD => Act::Discard(self.size()?, self.card_after()?),
            A_BURN => Act::Burn(self.size()?, self.incense()?, target),
            A_DROP_INCENSE => Act::DropIncense(self.size()?, self.incense()?),
            A_OFFERED => Act::Offered(self.size()?),
            A_PICK_CARD => Act::PickCard(self.size()?, self.card_after()?),
            A_PICK_INCENSE => Act::PickIncense(self.size()?, self.incense()?),
            _ => match first >> 3 {
                M_END_TURN => Act::EndTurn,
                M_KEEP => Act::Keep(self.size()?, self.card_after()?),
                M_KEEP_DONE => Act::KeepDone,
                other => return bad(format!("unknown act {other}")),
            },
        })
    }

    /// The card, read after a number read in the same expression.
    fn card_after(&mut self) -> Result<CardId, CodecError> {
        self.card()
    }

    fn entry(&mut self) -> Result<LogEntry, CodecError> {
        let tag = self.byte()?;
        Ok(match tag {
            E_POOL => {
                let n = self.count(1)?;
                LogEntry::Pool((0..n).map(|_| self.size()).collect::<Result<_, _>>()?)
            }
            E_BOON => LogEntry::Boon(self.size()?),
            E_NEXT_ACT => LogEntry::NextAct,
            E_NODE => LogEntry::Node(self.size()?),
            E_LEAVE_ROOM => LogEntry::LeaveRoom,
            E_RETURN => LogEntry::ReturnToRoom,
            E_REST_HEAL => LogEntry::RestHeal,
            E_REST_UPGRADE => LogEntry::RestUpgrade(self.size()?, self.card()?),
            E_BUY_CARD => LogEntry::BuyCard(self.size()?),
            E_BUY_RELIC => LogEntry::BuyRelic(self.size()?),
            E_BUY_GRAY => LogEntry::BuyGray(self.size()?),
            E_BUY_INCENSE => LogEntry::BuyIncense(self.size()?),
            E_REMOVE => LogEntry::Remove(self.size()?, self.card()?),
            E_OFFER => {
                let i = self.size()?;
                let d = self.size()?;
                LogEntry::Offer(i, d.checked_sub(1))
            }
            E_INNATE => LogEntry::Innate(self.size()?, self.card()?),
            E_DROP_INCENSE => LogEntry::DropIncense(self.size()?),
            E_BURN_INCENSE => LogEntry::BurnIncense(self.size()?),
            E_EVENT => LogEntry::Event(self.size()?),
            E_EVENT_PICK => LogEntry::EventPick(self.size()?, self.size()?, self.card()?),
            E_LEAVE_EVENT => LogEntry::LeaveEvent,
            E_TAKE_GOLD => LogEntry::TakeGold,
            E_TAKE_CARD => LogEntry::TakeCard(self.size()?),
            E_SKIP => LogEntry::SkipCards,
            E_GOLD_INSTEAD => LogEntry::GoldInsteadOfCard,
            E_TAKE_INCENSE => LogEntry::TakeIncense,
            E_TAKE_RELIC => LogEntry::TakeRelic,
            E_LEAVE_REWARDS => LogEntry::LeaveRewards,
            E_FIGHT => {
                let k = match self.byte()? {
                    0 => RoomKind::Normal,
                    1 => RoomKind::Elite,
                    2 => RoomKind::Boss,
                    n => return bad(format!("no room kind {n}")),
                };
                let e: Option<EncounterId> = match self.byte()? {
                    0 => None,
                    1 => Some(self.name()?),
                    n => return bad(format!("bad group flag {n}")),
                };
                let t = u32::try_from(self.num()?).or(bad("too many turns"))?;
                let n = self.count(1)?;
                let a = (0..n).map(|_| self.act()).collect::<Result<_, _>>()?;
                LogEntry::Fight { k, e, a, t }
            }
            n => return bad(format!("no entry tag {n}")),
        })
    }
}

/// How many entries to reserve room for before reading them: a count is only checked
/// against the bytes left, and an entry takes more memory than its byte, so the reserve
/// is capped (the vector grows if the log really is longer).
pub(super) fn up_front(count: usize) -> usize {
    count.min(MAX_UP_FRONT)
}

/// The log in `bytes`, as [`encode`] made them.
pub fn decode(bytes: &[u8]) -> Result<Vec<LogEntry>, CodecError> {
    let (&version, rest) = bytes.split_first().ok_or(CodecError("empty".into()))?;
    if version != CODEC_VERSION {
        return bad(format!("codec version {version}"));
    }
    let mut r = Reader {
        bytes: rest,
        at: 0,
        names: Vec::new(),
    };
    let names = r.count(1)?;
    for _ in 0..names {
        let len = r.count(1)?;
        let text = &rest[r.at..r.at + len];
        r.at += len;
        r.names.push(
            std::str::from_utf8(text)
                .or(bad("a name is not text"))?
                .to_string(),
        );
    }
    let n = r.count(1)?;
    let mut log = Vec::with_capacity(up_front(n));
    for _ in 0..n {
        log.push(r.entry()?);
    }
    if r.at != rest.len() {
        return bad("bytes left over");
    }
    Ok(log)
}

// ---- deflate ---------------------------------------------------------------------------

/// The log as the fewest bytes: [`encode`]d, then deflated if that is smaller.
pub fn pack(log: &[LogEntry]) -> Vec<u8> {
    let raw = encode(log);
    let deflated = miniz_oxide::deflate::compress_to_vec(&raw, LEVEL);
    let (tag, body) = if deflated.len() < raw.len() {
        (PACKED_DEFLATED, deflated)
    } else {
        (PACKED_RAW, raw)
    };
    let mut out = Vec::with_capacity(body.len() + 1);
    out.push(tag);
    out.extend(body);
    out
}

/// The log in `bytes`, as [`pack`] made them.
pub fn unpack(bytes: &[u8]) -> Result<Vec<LogEntry>, CodecError> {
    match bytes.split_first() {
        Some((&PACKED_RAW, raw)) => decode(raw),
        Some((&PACKED_DEFLATED, deflated)) => {
            let raw = miniz_oxide::inflate::decompress_to_vec_with_limit(deflated, MAX_INFLATED)
                .map_err(|e| CodecError(format!("deflate: {e:?}")))?;
            decode(&raw)
        }
        Some((n, _)) => bad(format!("packed format {n}")),
        None => bad("empty"),
    }
}

// ---- text ------------------------------------------------------------------------------

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Base64 (standard alphabet, no padding).
pub fn to_base64(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = chunk
            .iter()
            .enumerate()
            .fold(0u32, |n, (i, &b)| n | u32::from(b) << (16 - 8 * i));
        for i in 0..=chunk.len() {
            out.push(ALPHABET[(n >> (18 - 6 * i) & 63) as usize] as char);
        }
    }
    out
}

/// The bytes of base64 text made by [`to_base64`] (padding is accepted and ignored).
pub fn from_base64(text: &str) -> Result<Vec<u8>, CodecError> {
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    let (mut acc, mut bits) = (0u32, 0);
    for c in text.trim_end_matches('=').bytes() {
        let v = ALPHABET
            .iter()
            .position(|&a| a == c)
            .ok_or(CodecError("not base64".into()))? as u32;
        acc = acc << 6 | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    Ok(out)
}

/// The log as text for JSON: [`pack`]ed, in base64.
pub fn to_text(log: &[LogEntry]) -> String {
    to_base64(&pack(log))
}

/// The log in text made by [`to_text`].
pub fn from_text(text: &str) -> Result<Vec<LogEntry>, CodecError> {
    unpack(&from_base64(text)?)
}

/// The names ids are kept under are those of the ids, for every id the log can hold.
#[cfg(test)]
pub(super) fn names_are_serde_names() -> bool {
    CardId::ALL
        .iter()
        .all(|&c| from_name::<CardId>(&name_of(&c)) == Some(c))
        && IncenseId::ALL
            .iter()
            .all(|&i| from_name::<IncenseId>(&name_of(&i)) == Some(i))
        && EncounterId::ALL
            .iter()
            .all(|&e| from_name::<EncounterId>(&name_of(&e)) == Some(e))
}
