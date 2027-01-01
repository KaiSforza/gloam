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

/// More of the same guard: `range`, `shuffle` and an indexed stream. Added later than
/// `golden_values`, which stays as it was.
#[test]
fn golden_values_range_shuffle_and_indexed_stream() {
    let seed: Seed = "K7QM-X2PA".parse().unwrap();

    let mut rng = seed.stream(Stream::Combat);
    let got: Vec<i32> = (0..5).map(|_| rng.range(-3, 3)).collect();
    assert_eq!(got, [2, 2, 1, 1, 0], "range: got {got:?}");

    let mut items: Vec<u32> = (0..10).collect();
    seed.stream(Stream::Combat).shuffle(&mut items);
    assert_eq!(
        items,
        [3, 0, 5, 9, 1, 2, 8, 4, 7, 6],
        "shuffle: got {items:?}"
    );

    let got = draw(&mut seed.stream_n(Stream::Rewards, 12), 5);
    assert_eq!(got, [872, 768, 512, 222, 435], "stream_n: got {got:?}");
}

/// One span of indexes a `stream_n` call can reach (see `keys`). `quick` is `Some(true)`
/// for Quick Play only and `Some(false)` for normal runs only.
struct Span {
    stream: Stream,
    name: &'static str,
    lo: u32,
    hi: u32,
    quick: Option<bool>,
}

fn span(stream: Stream, name: &'static str, lo: u32, hi: u32, quick: Option<bool>) -> Span {
    Span {
        stream,
        name,
        lo,
        hi,
        quick,
    }
}

#[test]
fn no_two_key_spans_overlap_within_a_stream() {
    use keys::*;
    // Acts 1..=3, a node id below ACT_STRIDE, and the other counters as in `keys`.
    let acts = crate::ancient::Ancient::ALL.len() as u32;
    let per_act =
        |base: u32, stride: u32, below: u32| (base + stride, base + acts * stride + below - 1);
    let (t_lo, t_hi) = per_act(TREASURE, ACT_STRIDE, ACT_STRIDE);
    let (s_lo, s_hi) = per_act(0, ACT_STRIDE, ACT_STRIDE);
    let (q_lo, q_hi) = per_act(QUICK_SHOP, ACT_STRIDE, ACT_STRIDE);
    let (er_lo, er_hi) = per_act(EVENT_ROLL, ACT_STRIDE, ACT_STRIDE);
    let (eo_lo, eo_hi) = per_act(EVENT_OPTION, EVENT_ACT_STRIDE, 100);
    let spans = [
        span(Stream::Rewards, "bare fight", 0, 9_999, None),
        span(Stream::Rewards, "TREASURE", t_lo, t_hi, None),
        span(
            Stream::Rewards,
            "EXTRA_CARD_CHOICE",
            EXTRA_CARD_CHOICE,
            EXTRA_CARD_CHOICE + 9_999,
            None,
        ),
        span(
            Stream::Rewards,
            "QUICK_POOL",
            QUICK_POOL,
            QUICK_POOL,
            Some(true),
        ),
        span(
            Stream::Rewards,
            "GRAY_CHOICE",
            GRAY_CHOICE,
            GRAY_CHOICE + 9_999,
            None,
        ),
        span(
            Stream::Rewards,
            "UPGRADE_RANDOM",
            UPGRADE_RANDOM,
            UPGRADE_RANDOM + 9_999,
            None,
        ),
        span(Stream::Shop, "shop", s_lo, s_hi, Some(false)),
        span(Stream::Shop, "QUICK_SHOP", q_lo, q_hi, Some(true)),
        span(Stream::Events, "bare act", 1, acts, None),
        span(
            Stream::Events,
            "EVENT_CARD_CHOICE",
            EVENT_CARD_CHOICE + 1,
            EVENT_CARD_CHOICE + acts,
            None,
        ),
        span(Stream::Events, "EVENT_ROLL", er_lo, er_hi, None),
        span(Stream::Events, "EVENT_OPTION", eo_lo, eo_hi, None),
        span(Stream::Encounters, "bare fight", 0, 9_999, None),
        span(
            Stream::Encounters,
            "ROOM_FIGHT",
            ROOM_FIGHT,
            ROOM_FIGHT + 9_999,
            None,
        ),
        span(
            Stream::Encounters,
            "ACT_BOSS",
            ACT_BOSS + 1,
            ACT_BOSS + acts,
            None,
        ),
        span(Stream::Map, "bare act", 1, acts, None),
    ];
    for (i, a) in spans.iter().enumerate() {
        assert!(a.lo <= a.hi, "{} is empty", a.name);
        for b in &spans[i + 1..] {
            let modes_apart = matches!((a.quick, b.quick), (Some(x), Some(y)) if x != y);
            if a.stream != b.stream || modes_apart {
                continue;
            }
            assert!(
                a.hi < b.lo || b.hi < a.lo,
                "{} ({}..={}) overlaps {} ({}..={}) in {:?}",
                a.name,
                a.lo,
                a.hi,
                b.name,
                b.lo,
                b.hi,
                a.stream
            );
        }
    }
}

// The release-only tests exist only in a build without debug assertions (`cargo test
// --release`, which `nix flake check` runs): in a debug build they would pass by doing
// nothing, so they are left out and the panics are tested instead.
#[test]
#[cfg(not(debug_assertions))]
fn below_zero_returns_zero_without_drawing() {
    let mut a = Seed::from_bits(7).stream(Stream::Map);
    let mut b = a.clone();
    assert_eq!(a.below(0), 0);
    assert_eq!(a.below(1000), b.below(1000));
}

#[test]
#[cfg(debug_assertions)]
#[should_panic(expected = "Rng::below(0)")]
fn below_zero_panics_in_debug() {
    Seed::from_bits(7).stream(Stream::Map).below(0);
}

#[test]
#[cfg(debug_assertions)]
#[should_panic(expected = "Rng::range")]
fn reversed_range_panics_in_debug() {
    Seed::from_bits(7).stream(Stream::Map).range(5, 1);
}

#[test]
#[cfg(not(debug_assertions))]
fn reversed_range_swaps_in_release() {
    let mut a = Seed::from_bits(7).stream(Stream::Map);
    let mut b = a.clone();
    assert_eq!(a.range(5, 1), b.range(1, 5));
}
