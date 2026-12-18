//! Run seeds and independent RNG streams.
//!
//! A [`Seed`] is 40 bits, shown as two groups of four Crockford base32
//! characters (e.g. `K7QM-X2PA`). Every random decision in a run draws from a
//! [`Rng`] obtained via [`Seed::stream`]. Each [`Stream`] is independent, so a
//! different choice in one place (say, a card reward) never shifts rolls
//! somewhere else (say, the next map).

use rand::{Rng as _, RngCore, SeedableRng};
use rand_chacha::ChaCha8Rng;
use std::fmt;
use std::str::FromStr;

const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
const SEED_BITS: u32 = 40;
const SEED_MASK: u64 = (1 << SEED_BITS) - 1;
const SEED_CHARS: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct Seed(u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeedParseError {
    /// Wrong number of characters (expected 8, ignoring dashes and spaces).
    Length(usize),
    /// A character outside the Crockford base32 alphabet.
    BadChar(char),
}

impl fmt::Display for SeedParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Length(n) => write!(f, "seed must have {SEED_CHARS} characters, got {n}"),
            Self::BadChar(c) => write!(f, "invalid seed character {c:?}"),
        }
    }
}

impl std::error::Error for SeedParseError {}

impl Seed {
    /// Build a seed from raw bits; high bits beyond 40 are discarded.
    pub fn from_bits(bits: u64) -> Self {
        Seed(bits & SEED_MASK)
    }

    pub fn bits(self) -> u64 {
        self.0
    }

    /// A fresh seed from OS entropy.
    pub fn random() -> Self {
        Self::from_bits(rand::rngs::OsRng.next_u64())
    }

    /// The RNG for `stream`, identical every time for the same seed.
    pub fn stream(self, stream: Stream) -> Rng {
        self.stream_n(stream, 0)
    }

    /// Like [`Seed::stream`], with an index so repeated uses (floor 3's
    /// fight vs floor 4's) each get their own sequence.
    pub fn stream_n(self, stream: Stream, index: u32) -> Rng {
        let mut h = splitmix64(self.0 ^ 0x9E37_79B9_7F4A_7C15);
        h = splitmix64(h ^ stream.id());
        h = splitmix64(h ^ u64::from(index));
        Rng(ChaCha8Rng::seed_from_u64(h))
    }
}

impl fmt::Display for Seed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut chars = [0u8; SEED_CHARS];
        for (i, c) in chars.iter_mut().enumerate() {
            let shift = 5 * (SEED_CHARS - 1 - i) as u32;
            *c = ALPHABET[((self.0 >> shift) & 31) as usize];
        }
        // ALPHABET is ASCII.
        let s = std::str::from_utf8(&chars).unwrap();
        write!(f, "{}-{}", &s[..4], &s[4..])
    }
}

impl FromStr for Seed {
    type Err = SeedParseError;

    /// Case-insensitive; dashes and spaces ignored; `O`→`0`, `I`/`L`→`1`.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let cleaned: Vec<char> = s
            .chars()
            .filter(|c| !matches!(c, '-' | ' ' | '_'))
            .collect();
        if cleaned.len() != SEED_CHARS {
            return Err(SeedParseError::Length(cleaned.len()));
        }
        let mut bits = 0u64;
        for c in cleaned {
            let up = match c.to_ascii_uppercase() {
                'O' => '0',
                'I' | 'L' => '1',
                other => other,
            };
            let v = ALPHABET
                .iter()
                .position(|&a| a as char == up)
                .ok_or(SeedParseError::BadChar(c))?;
            bits = (bits << 5) | v as u64;
        }
        Ok(Seed(bits))
    }
}

/// Independent sources of randomness within a run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Stream {
    Map,
    Encounters,
    /// Shuffling and card-generation rolls inside combat.
    Combat,
    /// Enemy move selection.
    EnemyAi,
    Rewards,
    Shop,
    Events,
}

impl Stream {
    fn id(self) -> u64 {
        // Explicit values: never reorder or reuse, or old seeds change meaning.
        match self {
            Stream::Map => 1,
            Stream::Encounters => 2,
            Stream::Combat => 3,
            Stream::EnemyAi => 4,
            Stream::Rewards => 5,
            Stream::Shop => 6,
            Stream::Events => 7,
        }
    }
}

/// Deterministic RNG handed to game logic.
#[derive(Clone, Debug)]
pub struct Rng(ChaCha8Rng);

impl Rng {
    /// Uniform in `0..n`. Panics if `n == 0`.
    pub fn below(&mut self, n: u32) -> u32 {
        self.0.gen_range(0..n)
    }

    /// Uniform in `lo..=hi`.
    pub fn range(&mut self, lo: i32, hi: i32) -> i32 {
        self.0.gen_range(lo..=hi)
    }

    /// True with probability `percent`/100.
    pub fn chance(&mut self, percent: u32) -> bool {
        self.below(100) < percent
    }

    /// Fisher-Yates shuffle (hand-written so results don't depend on `rand`
    /// internals changing between versions).
    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            let j = self.below(i as u32 + 1) as usize;
            items.swap(i, j);
        }
    }

    /// A random element, or `None` if empty.
    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> Option<&'a T> {
        if items.is_empty() {
            None
        } else {
            Some(&items[self.below(items.len() as u32) as usize])
        }
    }
}

fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draw(rng: &mut Rng, n: usize) -> Vec<u32> {
        (0..n).map(|_| rng.below(1000)).collect()
    }

    #[test]
    fn display_roundtrip() {
        for bits in [0, 1, 0xFF_FFFF_FFFF, 0x12_3456_789A] {
            let seed = Seed::from_bits(bits);
            assert_eq!(seed.to_string().parse::<Seed>(), Ok(seed));
        }
    }

    #[test]
    fn display_format() {
        let s = Seed::from_bits(0).to_string();
        assert_eq!(s, "0000-0000");
        let s = Seed::from_bits(SEED_MASK).to_string();
        assert_eq!(s, "ZZZZ-ZZZZ");
    }

    #[test]
    fn parse_is_forgiving() {
        let a: Seed = "k7qm-x2pa".parse().unwrap();
        let b: Seed = "K7QMX2PA".parse().unwrap();
        let c: Seed = " K7QM X2PA ".parse().unwrap();
        assert_eq!(a, b);
        assert_eq!(a, c);
        // Confusable characters map to digits.
        assert_eq!("OIL0-0000".parse::<Seed>(), "0110-0000".parse::<Seed>());
    }

    #[test]
    fn parse_errors() {
        assert_eq!("ABC".parse::<Seed>(), Err(SeedParseError::Length(3)));
        assert_eq!(
            "ABCD-EFGU".parse::<Seed>(),
            Err(SeedParseError::BadChar('U'))
        );
    }

    #[test]
    fn random_seeds_differ_and_fit() {
        let a = Seed::random();
        let b = Seed::random();
        assert_ne!(a, b);
        assert_eq!(a.bits() & !SEED_MASK, 0);
    }

    #[test]
    fn same_seed_same_stream() {
        let seed: Seed = "K7QM-X2PA".parse().unwrap();
        let a = draw(&mut seed.stream(Stream::Combat), 32);
        let b = draw(&mut seed.stream(Stream::Combat), 32);
        assert_eq!(a, b);
    }

    #[test]
    fn different_seeds_differ() {
        let a = draw(&mut Seed::from_bits(1).stream(Stream::Map), 32);
        let b = draw(&mut Seed::from_bits(2).stream(Stream::Map), 32);
        assert_ne!(a, b);
    }

    #[test]
    fn streams_are_independent() {
        let seed = Seed::from_bits(42);
        let map = draw(&mut seed.stream(Stream::Map), 32);
        let combat = draw(&mut seed.stream(Stream::Combat), 32);
        assert_ne!(map, combat);

        // Consuming one stream must not affect another.
        let mut map_rng = seed.stream(Stream::Map);
        draw(&mut map_rng, 100);
        assert_eq!(draw(&mut seed.stream(Stream::Combat), 32), combat);
    }

    #[test]
    fn indexed_streams_are_independent() {
        let seed = Seed::from_bits(42);
        let a = draw(&mut seed.stream_n(Stream::Combat, 0), 32);
        let b = draw(&mut seed.stream_n(Stream::Combat, 1), 32);
        assert_ne!(a, b);
        assert_eq!(a, draw(&mut seed.stream(Stream::Combat), 32));
    }

    #[test]
    fn shuffle_is_deterministic_permutation() {
        let seed = Seed::from_bits(7);
        let mut a: Vec<u32> = (0..20).collect();
        let mut b = a.clone();
        seed.stream(Stream::Combat).shuffle(&mut a);
        seed.stream(Stream::Combat).shuffle(&mut b);
        assert_eq!(a, b);
        assert_ne!(a, (0..20).collect::<Vec<_>>());
        a.sort();
        assert_eq!(a, (0..20).collect::<Vec<_>>());
    }

    /// Pins the algorithm: if this changes, every existing seed plays
    /// differently. Update deliberately, never by accident.
    #[test]
    fn golden_values() {
        let seed: Seed = "K7QM-X2PA".parse().unwrap();
        let got = draw(&mut seed.stream(Stream::Map), 5);
        assert_eq!(got, GOLDEN_MAP, "got {got:?}");
    }

    const GOLDEN_MAP: [u32; 5] = [479, 207, 774, 232, 513];
}
