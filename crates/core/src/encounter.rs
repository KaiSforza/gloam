//! Enemy groups. One encounter is one group fought together.

use crate::enemy::EnemyKind;
use crate::seed::Rng;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EncounterId {
    LeechPair,
    WispSwarm,
    HoundAndWisp,
}

impl EncounterId {
    pub const NORMAL: [EncounterId; 3] = [
        EncounterId::LeechPair,
        EncounterId::WispSwarm,
        EncounterId::HoundAndWisp,
    ];

    pub fn name(self) -> &'static str {
        match self {
            EncounterId::LeechPair => "Leech Pair",
            EncounterId::WispSwarm => "Wisp Swarm",
            EncounterId::HoundAndWisp => "Hound and Wisp",
        }
    }

    pub fn enemies(self) -> &'static [EnemyKind] {
        match self {
            EncounterId::LeechPair => &[EnemyKind::MireLeech, EnemyKind::MireLeech],
            EncounterId::WispSwarm => &[EnemyKind::BogWisp, EnemyKind::BogWisp, EnemyKind::BogWisp],
            EncounterId::HoundAndWisp => &[EnemyKind::RotHound, EnemyKind::BogWisp],
        }
    }

    pub fn roll_normal(rng: &mut Rng) -> EncounterId {
        *rng.pick(&Self::NORMAL).expect("NORMAL is non-empty")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seed::{Seed, Stream};

    #[test]
    fn encounters_are_grouped() {
        for e in EncounterId::NORMAL {
            assert!(e.enemies().len() >= 2, "{e:?}");
        }
    }

    #[test]
    fn roll_is_deterministic() {
        let seed = Seed::from_bits(5);
        let a: Vec<_> = {
            let mut r = seed.stream(Stream::Encounters);
            (0..10).map(|_| EncounterId::roll_normal(&mut r)).collect()
        };
        let b: Vec<_> = {
            let mut r = seed.stream(Stream::Encounters);
            (0..10).map(|_| EncounterId::roll_normal(&mut r)).collect()
        };
        assert_eq!(a, b);
    }
}
