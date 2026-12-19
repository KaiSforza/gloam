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
