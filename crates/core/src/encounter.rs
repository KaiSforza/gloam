//! Enemy groups. One encounter is one group fought together.

use crate::enemy::EnemyKind;
use crate::seed::Rng;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EncounterId {
    LeechPair,
    WispSwarm,
    HoundAndWisp,
    // Placeholder elites and boss, built from existing enemies until the real
    // ones (Drowned Warden, Twin Bells, Mother Mire) exist.
    HoundPack,
    WildHunt,
    MireCourt,
}

impl EncounterId {
    pub const NORMAL: [EncounterId; 3] = [
        EncounterId::LeechPair,
        EncounterId::WispSwarm,
        EncounterId::HoundAndWisp,
    ];
    pub const ELITE: [EncounterId; 2] = [EncounterId::HoundPack, EncounterId::WildHunt];
    pub const BOSS: EncounterId = EncounterId::MireCourt;

    pub fn name(self) -> &'static str {
        match self {
            EncounterId::LeechPair => "Leech Pair",
            EncounterId::WispSwarm => "Wisp Swarm",
            EncounterId::HoundAndWisp => "Hound and Wisp",
            EncounterId::HoundPack => "Hound Pack",
            EncounterId::WildHunt => "The Wild Hunt",
            EncounterId::MireCourt => "The Mire Court",
        }
    }

    pub fn enemies(self) -> &'static [EnemyKind] {
        match self {
            EncounterId::LeechPair => &[EnemyKind::MireLeech, EnemyKind::MireLeech],
            EncounterId::WispSwarm => &[EnemyKind::BogWisp, EnemyKind::BogWisp, EnemyKind::BogWisp],
            EncounterId::HoundAndWisp => &[EnemyKind::RotHound, EnemyKind::BogWisp],
            EncounterId::HoundPack => &[EnemyKind::RotHound, EnemyKind::RotHound],
            EncounterId::WildHunt => &[
                EnemyKind::RotHound,
                EnemyKind::MireLeech,
                EnemyKind::MireLeech,
            ],
            EncounterId::MireCourt => &[
                EnemyKind::MireLeech,
                EnemyKind::RotHound,
                EnemyKind::RotHound,
            ],
        }
    }

    pub fn roll_normal(rng: &mut Rng) -> EncounterId {
        *rng.pick(&Self::NORMAL).expect("NORMAL is non-empty")
    }

    pub fn roll_elite(rng: &mut Rng) -> EncounterId {
        *rng.pick(&Self::ELITE).expect("ELITE is non-empty")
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
        for e in EncounterId::ELITE {
            assert!(e.enemies().len() >= 2, "{e:?}");
        }
        assert!(EncounterId::BOSS.enemies().len() >= 3);
    }

    #[test]
    fn elite_roll_is_deterministic_and_elite() {
        let seed = Seed::from_bits(5);
        let roll = || {
            let mut r = seed.stream(Stream::Encounters);
            (0..10)
                .map(|_| EncounterId::roll_elite(&mut r))
                .collect::<Vec<_>>()
        };
        assert_eq!(roll(), roll());
        assert!(roll().iter().all(|e| EncounterId::ELITE.contains(e)));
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
